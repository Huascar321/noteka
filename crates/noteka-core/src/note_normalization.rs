use crate::{
    contracts::{Block, BlockKind, Document, EntityKind, NoteFields, TextKind},
    entities::{expect, get, record_entity_revision, validate_document},
    error::{CoreError, Result},
    mutations::MutationContext,
    workspace::Workspace,
};
use rusqlite::{TransactionBehavior, params};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::HashSet, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    workspace_id: String,
    notes: Vec<NotePlan>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NotePlan {
    id: String,
    expected_revision: u32,
    prefix: Vec<Value>,
    url: Option<String>,
}

fn inline(block: &Block) -> String {
    block
        .content
        .iter()
        .map(|text| match text.r#type {
            TextKind::Text => text.text.as_str(),
            TextKind::HardBreak => "\n",
        })
        .collect()
}

fn prefix_shape(prefix: &[Value]) -> Result<()> {
    let blocks: Vec<Block> = serde_json::from_value(Value::Array(prefix.to_vec()))?;
    let property_paragraph = |block: &Block| {
        matches!(block.r#type, BlockKind::Paragraph)
            && inline(block)
                .lines()
                .filter(|line| !line.trim().is_empty())
                .all(|line| {
                    line.split_once(':')
                        .is_some_and(|(name, _)| !name.trim().is_empty())
                })
    };
    let metadata_heading = |block: &Block| {
        matches!(block.r#type, BlockKind::Heading)
            && block
                .attrs
                .as_ref()
                .and_then(|attrs| attrs.get("level"))
                .and_then(Value::as_u64)
                == Some(3)
            && matches!(
                inline(block).as_str(),
                "Notion properties" | "Propiedades de Notion"
            )
    };
    let property_list = |block: &Block| {
        matches!(block.r#type, BlockKind::BulletList)
            && !block.children.is_empty()
            && block.children.iter().all(|item| {
                matches!(item.r#type, BlockKind::ListItem)
                    && matches!(item.children.as_slice(), [paragraph] if property_paragraph(paragraph))
            })
    };
    let valid = match blocks.as_slice() {
        [paragraph] => property_paragraph(paragraph) && inline(paragraph).lines().count() >= 3,
        [heading, list] => metadata_heading(heading) && property_list(list),
        [heading, list, paragraph] => {
            metadata_heading(heading) && property_list(list) && property_paragraph(paragraph)
        }
        _ => false,
    };
    if !valid
        || Value::Array(prefix.to_vec())
            .to_string()
            .contains("noteka://")
    {
        return Err(CoreError::validation(
            "The plan includes an unsupported Notion metadata prefix.",
        ));
    }
    Ok(())
}

pub(crate) fn apply(path: &Path, value: Value, request: &str) -> Result<Value> {
    let plan: Plan = serde_json::from_value(value)?;
    let mut workspace = Workspace::open(path)?;
    let tx = workspace
        .conn
        .transaction_with_behavior(TransactionBehavior::Immediate)?;
    let workspace_id: String =
        tx.query_row("SELECT id FROM workspace_meta", [], |row| row.get(0))?;
    if workspace_id != plan.workspace_id {
        return Err(CoreError::validation(
            "The normalization plan belongs to a different workspace.",
        ));
    }
    let mut context = MutationContext::individual("cli", request);
    let mut ids = HashSet::new();
    let mut urls_copied = 0;
    for note in &plan.notes {
        if !ids.insert(&note.id) {
            return Err(CoreError::validation(
                "The normalization plan repeats a note.",
            ));
        }
        prefix_shape(&note.prefix)?;
        let entity = get(&tx, &note.id)?;
        expect(&entity, note.expected_revision)?;
        let mut fields: NoteFields = serde_json::from_value(entity.payload.clone())?;
        if entity.kind != EntityKind::Note
            || fields.goal.is_some()
            || fields.milestone.is_some()
            || fields
                .source
                .as_ref()
                .is_none_or(|source| source.provider != "notion" || source.collection != "Notes")
            || !entity.document_editable
        {
            return Err(CoreError::validation(
                "The plan includes a note outside the imported Notes collection.",
            ));
        }
        let mut document = entity
            .document
            .clone()
            .ok_or_else(|| CoreError::validation("Missing note document."))?;
        let blocks = document
            .get_mut("blocks")
            .and_then(Value::as_array_mut)
            .ok_or_else(|| CoreError::validation("Missing note blocks."))?;
        if !blocks.starts_with(&note.prefix) {
            return Err(CoreError::validation(
                "The note's original metadata differs from the reviewed plan.",
            ));
        }
        blocks.drain(..note.prefix.len());
        let typed: Document = serde_json::from_value(document.clone())?;
        validate_document(&typed)?;
        crate::documents::validate_references(&tx, &workspace.path, &document)?;

        if let Some(url) = &note.url {
            if fields.url.is_some() || url.is_empty() {
                return Err(CoreError::validation(
                    "The plan would replace an existing URL or write an empty URL.",
                ));
            }
            fields.url = Some(url.clone());
            crate::productivity::validate_note_fields(&fields)?;
            let mut payload = entity.payload.clone();
            payload["url"] = json!(url);
            tx.execute(
                "UPDATE entities SET payload=?2 WHERE id=?1",
                params![note.id, payload.to_string()],
            )?;
            urls_copied += 1;
        }
        tx.execute(
            "UPDATE documents SET json=?2 WHERE entity_id=?1",
            params![note.id, document.to_string()],
        )?;
        record_entity_revision(
            &tx,
            &entity,
            "note.normalize_notion",
            &entity.updated_at,
            &mut context,
        )?;
    }
    tx.commit()?;
    Ok(json!({ "notes": plan.notes.len(), "urls_copied": urls_copied }))
}
