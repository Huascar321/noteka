use crate::{
    contracts::*,
    entities::{MAX_BLOCKS, cursor, get, limit, page},
    error::*,
    workspace::{Workspace, publish},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use std::{collections::HashSet, fs, path::Path};

pub(crate) fn validate(d: &Document) -> Result<()> {
    if ![1, 2, 3].contains(&d.schema_version) {
        return Err(CoreError::validation(
            "Unsupported editable document version.",
        ));
    }
    let mut ids = HashSet::new();
    fn walk(
        b: &Block,
        v: u32,
        ids: &mut HashSet<String>,
        parent: Option<&BlockKind>,
    ) -> Result<()> {
        if b.id.trim().is_empty() || !ids.insert(b.id.clone()) || ids.len() > MAX_BLOCKS {
            return Err(CoreError::validation(
                "Block IDs are empty or duplicated, or the document exceeds 10,000 blocks.",
            ));
        }
        let attrs = b.attrs.as_ref().and_then(Value::as_object);
        if b.attrs.is_some() && attrs.is_none() {
            return Err(CoreError::validation("attrs must be an object."));
        }
        if v == 1
            && (!matches!(b.r#type, BlockKind::Paragraph)
                || b.attrs.is_some()
                || !b.children.is_empty()
                || b.content
                    .iter()
                    .any(|t| !t.marks.is_empty() || !matches!(t.r#type, TextKind::Text)))
        {
            return Err(CoreError::validation(
                "Version 1 supports only text paragraphs.",
            ));
        }
        let allowed: &[&str] = match b.r#type {
            BlockKind::Heading => &["level"],
            BlockKind::OrderedList => &["start"],
            BlockKind::TaskItem => &["checked"],
            BlockKind::CodeBlock => &["language"],
            BlockKind::Image => &["attachment_id", "alt"],
            BlockKind::File => &["attachment_id", "name"],
            BlockKind::CollectionView => &["collection_id", "view_id"],
            _ => &[],
        };
        if attrs.is_some_and(|a| a.keys().any(|k| !allowed.contains(&k.as_str()))) {
            return Err(CoreError::validation("Unsupported block attribute."));
        }
        let a = b.attrs.clone().unwrap_or(json!({}));
        if matches!(b.r#type, BlockKind::CollectionView)
            && (v != 3
                || ["collection_id", "view_id"].iter().any(|k| {
                    !a[k]
                        .as_str()
                        .is_some_and(|s| uuid::Uuid::parse_str(s).is_ok())
                }))
        {
            return Err(CoreError::validation(
                "An embedded view requires a version 3 document and valid local IDs.",
            ));
        }
        match b.r#type {
            BlockKind::Heading if !a["level"].as_u64().is_some_and(|n| (1..=3).contains(&n)) => {
                return Err(CoreError::validation(
                    "A heading requires a level from 1 to 3.",
                ));
            }
            BlockKind::OrderedList
                if !a["start"]
                    .as_u64()
                    .is_some_and(|n| (1..=1_000_000).contains(&n)) =>
            {
                return Err(CoreError::validation(
                    "The list requires a positive start value.",
                ));
            }
            BlockKind::TaskItem if !a["checked"].is_boolean() => {
                return Err(CoreError::validation(
                    "A checklist requires a boolean checked value.",
                ));
            }
            BlockKind::Image | BlockKind::File
                if !a["attachment_id"]
                    .as_str()
                    .is_some_and(|s| uuid::Uuid::parse_str(s).is_ok()) =>
            {
                return Err(CoreError::validation("The attachment requires a valid ID."));
            }
            _ => {}
        }
        for k in ["language", "alt", "name"] {
            if let Some(x) = a.get(k)
                && !x.is_null()
                && !x.is_string()
            {
                return Err(CoreError::validation("Invalid text attribute."));
            }
        }
        let container = matches!(
            b.r#type,
            BlockKind::BulletList
                | BlockKind::OrderedList
                | BlockKind::TaskList
                | BlockKind::ListItem
                | BlockKind::TaskItem
                | BlockKind::Blockquote
        );
        if container && (!b.content.is_empty() || b.children.is_empty()) {
            return Err(CoreError::validation(
                "A container requires children and cannot contain inline text.",
            ));
        }
        if !container && !b.children.is_empty() {
            return Err(CoreError::validation("A leaf block cannot have children."));
        }
        if matches!(
            b.r#type,
            BlockKind::HorizontalRule
                | BlockKind::Image
                | BlockKind::File
                | BlockKind::CollectionView
                | BlockKind::Subtasks
        ) && !b.content.is_empty()
        {
            return Err(CoreError::validation(
                "An atomic block cannot contain inline text.",
            ));
        }
        if matches!(b.r#type, BlockKind::Subtasks) && parent.is_some() {
            return Err(CoreError::validation(
                "A subtasks block must be at the top level.",
            ));
        }
        if matches!(b.r#type, BlockKind::ListItem)
            && !matches!(parent, Some(BlockKind::BulletList | BlockKind::OrderedList))
        {
            return Err(CoreError::validation("list_item outside of a list."));
        }
        if matches!(b.r#type, BlockKind::TaskItem) && !matches!(parent, Some(BlockKind::TaskList)) {
            return Err(CoreError::validation("task_item outside of a checklist."));
        }
        if matches!(b.r#type, BlockKind::ListItem | BlockKind::TaskItem)
            && !b
                .children
                .first()
                .is_some_and(|c| matches!(c.r#type, BlockKind::Paragraph))
        {
            return Err(CoreError::validation(
                "A list item must start with a paragraph.",
            ));
        }
        for t in &b.content {
            if matches!(t.r#type, TextKind::HardBreak)
                && (!t.text.is_empty() || !t.marks.is_empty())
            {
                return Err(CoreError::validation("Invalid line break."));
            }
            let mut marks = HashSet::new();
            for m in &t.marks {
                if !marks.insert(&m.r#type) {
                    return Err(CoreError::validation("Duplicate mark."));
                }
                match m.r#type {
                    MarkKind::Link if !m.href.as_ref().is_some_and(|s| safe_link(s)) => {
                        return Err(CoreError::validation("Unsafe link."));
                    }
                    MarkKind::Link => {}
                    _ if m.href.is_some() => {
                        return Err(CoreError::validation("href applies only to links."));
                    }
                    _ => {}
                }
            }
            if matches!(b.r#type, BlockKind::CodeBlock)
                && (!t.marks.is_empty() || !matches!(t.r#type, TextKind::Text))
            {
                return Err(CoreError::validation(
                    "Code blocks accept only unformatted text.",
                ));
            }
            if t.marks.iter().any(|m| matches!(m.r#type, MarkKind::Code)) && t.marks.len() > 1 {
                return Err(CoreError::validation(
                    "The code mark cannot be combined with other marks.",
                ));
            }
        }
        for child in &b.children {
            if matches!(b.r#type, BlockKind::BulletList | BlockKind::OrderedList)
                && !matches!(child.r#type, BlockKind::ListItem)
                || matches!(b.r#type, BlockKind::TaskList)
                    && !matches!(child.r#type, BlockKind::TaskItem)
            {
                return Err(CoreError::validation(
                    "This child is incompatible with the list.",
                ));
            }
            walk(child, v, ids, Some(&b.r#type))?;
        }
        Ok(())
    }
    for b in &d.blocks {
        walk(b, d.schema_version, &mut ids, None)?;
    }
    Ok(())
}
pub(crate) fn safe_link(s: &str) -> bool {
    !s.chars().any(char::is_control)
        && (["https://", "http://", "mailto:"]
            .iter()
            .any(|p| s.starts_with(p))
            || s.strip_prefix("noteka://note/")
                .or_else(|| s.strip_prefix("noteka://task/"))
                .is_some_and(|target| {
                    uuid::Uuid::parse_str(target)
                        .is_ok_and(|id| id.hyphenated().to_string() == target)
                }))
}

fn contains_page_link(blocks: &Value, href: &str) -> bool {
    fn entries(value: &Value) -> &[Value] {
        value.as_array().map_or(&[], Vec::as_slice)
    }
    entries(blocks).iter().any(|block| {
        entries(&block["content"]).iter().any(|text| {
            text["type"] == "text"
                && entries(&text["marks"])
                    .iter()
                    .any(|mark| mark["type"] == "link" && mark["href"].as_str() == Some(href))
        }) || contains_page_link(&block["children"], href)
    })
}

impl Workspace {
    pub fn document_backlinks(&self, input: ListBacklinks) -> Result<BacklinkPage> {
        let size = limit(input.limit)?;
        let (after_title, after_id) = cursor(input.cursor.as_deref())?;
        let kind: String = self
            .conn
            .query_row(
                "SELECT kind FROM entities WHERE id=?1 AND kind IN ('note','task')",
                [&input.entity_id],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| CoreError::new(ErrorCode::NotFound, "Page not found."))?;
        let href = format!("noteka://{kind}/{}", input.entity_id);
        // Documents are serialized as JSON by the core. The URI check limits
        // decoding to candidates; the block walk distinguishes links from text.
        let mut statement = self.conn.prepare(
            "SELECT e.id, e.kind, e.title, json_extract(e.payload,'$.icon'),
                    json_extract(e.payload,'$.icon_color'), d.json
             FROM documents d JOIN entities e ON e.id=d.entity_id
             WHERE e.kind IN ('note','task') AND e.archived_at IS NULL AND e.id<>?1
                   AND instr(d.json, ?2)>0
             ORDER BY e.title COLLATE BINARY, e.id",
        )?;
        let mut rows = statement.query(params![input.entity_id, href])?;
        let mut total = 0;
        let mut items = Vec::new();
        while let Some(row) = rows.next()? {
            let raw: String = row.get(5)?;
            let document: Value = serde_json::from_str(&raw)?;
            if !contains_page_link(&document["blocks"], &href) {
                continue;
            }
            total += 1;
            let id: String = row.get(0)?;
            let title: String = row.get(2)?;
            if items.len() <= size as usize
                && (title.as_str(), id.as_str()) > (after_title.as_str(), after_id.as_str())
            {
                let kind: String = row.get(1)?;
                items.push(BacklinkSource {
                    id,
                    title,
                    kind: if kind == "task" {
                        EntityKind::Task
                    } else {
                        EntityKind::Note
                    },
                    icon: row.get(3)?,
                    icon_color: row.get(4)?,
                });
            }
        }
        let Page { items, next_cursor } = page(items, size, |entry| {
            json!([entry.title, entry.id]).to_string()
        });
        Ok(BacklinkPage {
            total,
            items,
            next_cursor,
        })
    }
}
pub(crate) fn attachment_ids(value: &Value) -> HashSet<String> {
    fn walk(v: &Value, out: &mut HashSet<String>) {
        match v {
            Value::Object(o) => {
                if let Some(s) = o.get("attachment_id").and_then(Value::as_str) {
                    out.insert(s.into());
                }
                for x in o.values() {
                    walk(x, out);
                }
            }
            Value::Array(a) => {
                for x in a {
                    walk(x, out);
                }
            }
            _ => {}
        }
    }
    let mut out = HashSet::new();
    walk(value, &mut out);
    out
}
pub(crate) fn validate_references(conn: &Connection, root: &Path, d: &Value) -> Result<()> {
    for id in attachment_ids(d) {
        let a = crate::attachments::metadata(conn, &id)?;
        crate::attachments::verify(root, &a)?;
    }
    fn walk(v: &Value, conn: &Connection) -> Result<()> {
        if v["type"] == "collection_view" {
            let c = v["attrs"]["collection_id"].as_str().unwrap_or("");
            let view = v["attrs"]["view_id"].as_str().unwrap_or("");
            crate::database::collection(conn, c)?;
            let owner: String =
                conn.query_row("SELECT collection_id FROM views WHERE id=?1", [view], |r| {
                    r.get(0)
                })?;
            if owner != c {
                return Err(CoreError::validation(
                    "The embedded view belongs to another collection.",
                ));
            }
        }
        if v["type"] == "image" {
            let id = v["attrs"]["attachment_id"].as_str().unwrap_or("");
            let a = crate::attachments::metadata(conn, id)?;
            if !["image/png", "image/jpeg", "image/gif", "image/webp"].contains(&a.mime.as_str()) {
                return Err(CoreError::validation(
                    "An image block requires a supported original image.",
                ));
            }
        }
        if let Some(o) = v.as_object() {
            for child in o.values() {
                walk(child, conn)?;
            }
        }
        if let Some(a) = v.as_array() {
            for child in a {
                walk(child, conn)?;
            }
        }
        Ok(())
    }
    walk(d, conn)
}
fn markdown(b: &Block) -> String {
    let inline = b
        .content
        .iter()
        .map(|t| {
            let mut s = t
                .text
                .replace('\\', "\\\\")
                .replace('*', "\\*")
                .replace('_', "\\_");
            for m in &t.marks {
                s = match m.r#type {
                    MarkKind::Bold => format!("**{s}**"),
                    MarkKind::Italic => format!("*{s}*"),
                    MarkKind::Strike => format!("~~{s}~~"),
                    MarkKind::Code => format!("`{s}`"),
                    MarkKind::Link => format!("[{s}]({})", m.href.as_deref().unwrap_or("")),
                };
            }
            if matches!(t.r#type, TextKind::HardBreak) {
                "  \n".into()
            } else {
                s
            }
        })
        .collect::<String>();
    let children = b.children.iter().map(markdown).collect::<Vec<_>>();
    let a = b.attrs.clone().unwrap_or(json!({}));
    match b.r#type {
        BlockKind::Heading => format!(
            "{} {inline}",
            "#".repeat(a["level"].as_u64().unwrap_or(1) as usize)
        ),
        BlockKind::BulletList => children
            .iter()
            .map(|s| format!("- {}", s.replace('\n', "\n  ")))
            .collect::<Vec<_>>()
            .join("\n"),
        BlockKind::OrderedList => children
            .iter()
            .enumerate()
            .map(|(i, s)| {
                format!(
                    "{}. {}",
                    a["start"].as_u64().unwrap_or(1) + i as u64,
                    s.replace('\n', "\n   ")
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
        BlockKind::TaskList => children.join("\n"),
        BlockKind::TaskItem => format!(
            "- [{}] {}",
            if a["checked"] == true { "x" } else { " " },
            children.join("\n")
        ),
        BlockKind::ListItem => children.join("\n"),
        BlockKind::Blockquote => children
            .join("\n")
            .lines()
            .map(|s| format!("> {s}"))
            .collect::<Vec<_>>()
            .join("\n"),
        BlockKind::HorizontalRule => "---".into(),
        BlockKind::CodeBlock => {
            let raw = b
                .content
                .iter()
                .map(|t| t.text.as_str())
                .collect::<String>();
            let fence = "`".repeat(
                raw.split(|c| c != '`')
                    .map(str::len)
                    .max()
                    .unwrap_or(0)
                    .max(2)
                    + 1,
            );
            format!(
                "{fence}{}\n{raw}\n{fence}",
                a["language"].as_str().unwrap_or("")
            )
        }
        BlockKind::Image => format!(
            "![{}](attachments/{})",
            a["alt"].as_str().unwrap_or(""),
            a["attachment_id"].as_str().unwrap_or("")
        ),
        BlockKind::File => format!(
            "[{}](attachments/{})",
            a["name"].as_str().unwrap_or("file"),
            a["attachment_id"].as_str().unwrap_or("")
        ),
        BlockKind::CollectionView => format!(
            "[Local view: collection {} · view {} — records omitted. Use a workspace backup to include them.]",
            a["collection_id"].as_str().unwrap_or(""),
            a["view_id"].as_str().unwrap_or("")
        ),
        BlockKind::Subtasks => "[Sub-Tasks]".into(),
        _ => inline,
    }
}
impl Workspace {
    pub fn document_export(&self, input: ExportDocument) -> Result<ExportResult> {
        let tx = self.conn.unchecked_transaction()?;
        let entity = get(&tx, &input.id)?;
        let d = entity
            .document
            .as_ref()
            .ok_or_else(|| CoreError::validation("The entity has no document."))?;
        let mut stmt=tx.prepare("SELECT id,source_id,target_id,kind FROM relations WHERE source_id=?1 OR target_id=?1 ORDER BY id")?;
        let relations=stmt.query_map([&input.id],|r|Ok(json!({"id":r.get::<_,String>(0)?,"source_id":r.get::<_,String>(1)?,"target_id":r.get::<_,String>(2)?,"kind":r.get::<_,String>(3)?})))?.collect::<std::result::Result<Vec<_>,_>>()?;
        let mut warnings = vec![];
        fn has_view(v: &Value) -> bool {
            v["type"] == "collection_view"
                || v.as_object().is_some_and(|o| o.values().any(has_view))
                || v.as_array().is_some_and(|a| a.iter().any(has_view))
        }
        if has_view(d) {
            warnings.push("View references are preserved. Referenced collections, schemas and records are not included transitively. Use a full workspace backup to transfer them.".into());
        }
        let body = match input.format {
            ExportFormat::Json => serde_json::to_string_pretty(d)?,
            ExportFormat::Markdown => {
                if !entity.document_editable {
                    return Err(CoreError::new(
                        ErrorCode::UnsupportedDocumentFormat,
                        "Export JSON to recover this format.",
                    ));
                }
                warnings.push("Markdown omits IDs, some marks and metadata, and relation references. Use JSON for a complete export.".into());
                let doc: Document = serde_json::from_value(d.clone())?;
                format!(
                    "# {}\n\n{}\n",
                    entity.title,
                    doc.blocks
                        .iter()
                        .map(markdown)
                        .collect::<Vec<_>>()
                        .join("\n\n")
                )
            }
        };
        let destination = Path::new(&input.destination);
        publish(destination, |stage| {
            fs::write(
                stage.join(match input.format {
                    ExportFormat::Json => "document.json",
                    ExportFormat::Markdown => "document.md",
                }),
                &body,
            )?;
            fs::write(
                stage.join("entity.json"),
                serde_json::to_vec_pretty(&entity)?,
            )?;
            fs::write(
                stage.join("relations.json"),
                serde_json::to_vec_pretty(&relations)?,
            )?;
            let mut originals = vec![];
            let mut ids = attachment_ids(d).into_iter().collect::<Vec<_>>();
            ids.sort();
            for id in ids {
                let a = crate::attachments::metadata(&tx, &id)?;
                crate::attachments::copy_original(&self.path, stage, &a)?;
                originals.push(a);
            }
            fs::write(
                stage.join("manifest.json"),
                serde_json::to_vec_pretty(
                    &json!({"format_version":1,"entity_id":entity.id,"attachments":originals,"warnings":warnings}),
                )?,
            )?;
            Ok(())
        })?;
        Ok(ExportResult {
            path: fs::canonicalize(destination)?.to_string_lossy().into(),
            warnings,
        })
    }
}
