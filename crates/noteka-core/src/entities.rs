use crate::{
    contracts::*,
    error::*,
    mutations::{MutationContext, ObjectKind},
    workspace::{Workspace, id, now},
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde_json::{Value, json};
use std::{collections::HashSet, path::Path};

pub const MAX_DOCUMENT_BYTES: usize = 1_048_576;
pub const MAX_BLOCKS: usize = 10_000;
pub const MAX_DEPTH: usize = 32;

pub(crate) fn validate_document(document: &Document) -> Result<Value> {
    let value = serde_json::to_value(document)?;
    validate_json_limits(&value)?;
    crate::documents::validate(document)?;
    Ok(value)
}
fn validate_entity_document(kind: &EntityKind, document: &Document) -> Result<Value> {
    if *kind != EntityKind::Task
        && document.blocks.iter().any(|block| matches!(block.r#type, BlockKind::Subtasks))
    {
        return Err(CoreError::validation("Only tasks can contain subtasks blocks."));
    }
    validate_document(document)
}
pub(crate) fn validate_json_limits(value: &Value) -> Result<()> {
    validate_limits(value, MAX_DOCUMENT_BYTES)
}
pub(crate) fn validate_request_limits(value: &Value) -> Result<()> {
    validate_limits(value, 2 * MAX_DOCUMENT_BYTES)
}
fn validate_limits(value: &Value, max_bytes: usize) -> Result<()> {
    fn depth(v: &Value, d: usize) -> bool {
        if d > MAX_DEPTH {
            return false;
        }
        match v {
            Value::Array(a) => a.iter().all(|x| depth(x, d + 1)),
            Value::Object(o) => o.values().all(|x| depth(x, d + 1)),
            _ => true,
        }
    }
    if !depth(value, 1) || serde_json::to_vec(value)?.len() > max_bytes {
        return Err(CoreError::validation(
            "The JSON exceeds the byte limit or the maximum depth of 32.",
        ));
    }
    Ok(())
}
pub fn document_editable(value: &Value) -> bool {
    serde_json::from_value::<Document>(value.clone())
        .ok()
        .and_then(|d| validate_document(&d).ok())
        .is_some()
}
pub(crate) fn title(input: &str) -> Result<String> {
    let t = input.trim();
    if t.is_empty() || t.len() > 4096 {
        return Err(CoreError::validation(
            "The title must be between 1 and 4,096 bytes.",
        ));
    }
    Ok(t.into())
}
fn payload(kind: &EntityKind, value: Value) -> Result<Value> {
    crate::productivity::payload(kind, value)
}
fn validate_task_parent(
    conn: &Connection,
    task_id: Option<&str>,
    payload: &Value,
    previous: Option<&Value>,
    context: &mut MutationContext<'_>,
) -> Result<()> {
    let direct_parent = payload.get("parent_task_id").and_then(Value::as_str);
    let previous_parent = previous
        .and_then(|value| value.get("parent_task_id"))
        .and_then(Value::as_str);
    if direct_parent == previous_parent {
        return Ok(());
    }
    let mut next = direct_parent.map(str::to_owned);
    let mut visited = std::collections::HashSet::new();
    while let Some(id) = next {
        if task_id == Some(id.as_str()) || !visited.insert(id.clone()) {
            return Err(CoreError::validation("Subtasks cannot form a cycle."));
        }
        let target: Option<(String, Option<String>, Option<String>)> = conn
            .query_row(
                "SELECT kind,archived_at,json_extract(payload,'$.parent_task_id') FROM entities WHERE id=?1",
                [&id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        let Some((kind, archived_at, parent)) = target else {
            return Err(CoreError::validation(
                "The parent task does not exist in this workspace.",
            ));
        };
        if kind != "task" || (direct_parent == Some(id.as_str()) && archived_at.is_some()) {
            return Err(CoreError::validation(
                "A subtask needs an active task as its parent.",
            ));
        }
        context.observe(conn, ObjectKind::Entity, &[&id])?;
        next = parent;
    }
    Ok(())
}
fn enum_string<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_value(v).unwrap().as_str().unwrap().into()
}
pub(crate) fn get(conn: &Connection, entity_id: &str) -> Result<Entity> {
    let raw: (String,String,u32,Option<String>,String,String,String,Option<String>) = conn.query_row(
        "SELECT e.kind,e.title,e.revision,e.archived_at,e.created_at,e.updated_at,e.payload,d.json FROM entities e LEFT JOIN documents d ON d.entity_id=e.id WHERE e.id=?1",[entity_id],
        |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?)))?;
    let document = raw
        .7
        .map(|s| serde_json::from_str::<Value>(&s))
        .transpose()
        .map_err(|_| CoreError::new(ErrorCode::StorageError, "Invalid stored document."))?;
    let kind: EntityKind = serde_json::from_value(json!(raw.0))?;
    // Existing tasks may have no document yet. Starting one is an explicit
    // normal update, while an unknown stored document remains protected.
    let editable = document
        .as_ref()
        .map(document_editable)
        .unwrap_or(kind == EntityKind::Task);
    Ok(Entity {
        id: entity_id.into(),
        kind,
        title: raw.1,
        revision: raw.2,
        archived_at: raw.3,
        created_at: raw.4,
        updated_at: raw.5,
        payload: serde_json::from_str(&raw.6)?,
        document_editable: editable,
        document,
    })
}
pub(crate) fn expect(entity: &Entity, revision: u32) -> Result<()> {
    if revision == 0 {
        return Err(CoreError::validation(
            "expected_revision must be greater than zero.",
        ));
    }
    if revision != entity.revision {
        let mut e = CoreError::new(
            ErrorCode::RevisionConflict,
            "The entity changed. Your draft was preserved.",
        );
        e.details = json!({"entity_id":entity.id,"expected_revision":revision,"current_revision":entity.revision});
        return Err(e);
    }
    Ok(())
}
fn change(
    conn: &Connection,
    entity_id: &str,
    operation: &str,
    previous: u32,
    next: u32,
    context: &mut MutationContext<'_>,
) -> Result<()> {
    conn.execute(
        "INSERT INTO changes VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            context.new_id(conn, "change", ObjectKind::Change)?,
            context.request,
            entity_id,
            operation,
            context.origin,
            previous,
            next,
            context.now()
        ],
    )?;
    context.record_history(entity_id, operation, previous, next);
    Ok(())
}
pub(crate) fn bump(
    conn: &Connection,
    entity: &Entity,
    operation: &str,
    origin: &str,
    request: &str,
) -> Result<()> {
    bump_in_transaction(
        conn,
        entity,
        operation,
        &mut MutationContext::individual(origin, request),
    )
}
pub(crate) fn bump_in_transaction(
    conn: &Connection,
    entity: &Entity,
    operation: &str,
    context: &mut MutationContext<'_>,
) -> Result<()> {
    record_entity_revision(conn, entity, operation, &context.now(), context)
}

pub(crate) fn record_entity_revision(
    conn: &Connection,
    entity: &Entity,
    operation: &str,
    updated_at: &str,
    context: &mut MutationContext<'_>,
) -> Result<()> {
    if entity.revision == u32::MAX {
        return Err(CoreError::validation("The revision limit was reached."));
    }
    conn.execute(
        "UPDATE entities SET revision=revision+1,updated_at=?2 WHERE id=?1",
        params![entity.id, updated_at],
    )?;
    change(
        conn,
        &entity.id,
        operation,
        entity.revision,
        entity.revision + 1,
        context,
    )?;
    crate::search::reindex(conn, &get(conn, &entity.id)?)?;
    Ok(())
}
pub(crate) fn limit(value: Option<u32>) -> Result<u32> {
    let n = value.unwrap_or(50);
    if !(1..=200).contains(&n) {
        return Err(CoreError::validation("limit must be between 1 and 200."));
    }
    Ok(n)
}
pub(crate) fn cursor(value: Option<&str>) -> Result<(String, String)> {
    value
        .map(|s| serde_json::from_str(s).map_err(CoreError::from))
        .unwrap_or_else(|| Ok((String::new(), String::new())))
}
pub(crate) fn page<T>(mut items: Vec<T>, n: u32, cursor_of: impl FnOnce(&T) -> String) -> Page<T> {
    let next_cursor = if items.len() > n as usize {
        items.pop();
        items.last().map(cursor_of)
    } else {
        None
    };
    Page { items, next_cursor }
}

// El llamador es dueño del commit; también se usa al instanciar una plantilla.
pub(crate) fn create_in_transaction(
    conn: &Connection,
    root: &Path,
    input: CreateEntity,
    context: &mut MutationContext<'_>,
) -> Result<(Entity, Option<RecordData>)> {
    let title = title(&input.title)?;
    let payload = payload(&input.kind, input.payload)?;
    if input.kind == EntityKind::Note {
        crate::goals::validate_note_links(conn, None, &payload, None, context)?;
    } else if input.kind == EntityKind::Task {
        validate_task_parent(conn, None, &payload, None, context)?;
    }
    if !matches!(input.kind, EntityKind::Note | EntityKind::Task) && input.document.is_some() {
        return Err(CoreError::validation(
            "Only notes and tasks support documents.",
        ));
    }
    let document = if input.kind == EntityKind::Note {
        Some(validate_entity_document(&input.kind, &input.document.unwrap_or_default())?)
    } else {
        input.document.map(|d| validate_entity_document(&input.kind, &d)).transpose()?
    };
    let entity_id = context.new_id(conn, "entity", ObjectKind::Entity)?;
    let timestamp = context.now();
    context.observe(conn, ObjectKind::Entity, &[&entity_id])?;
    conn.execute(
        "INSERT INTO entities VALUES (?1,?2,?3,1,NULL,?4,?4,?5)",
        params![
            entity_id,
            enum_string(&input.kind),
            title,
            timestamp,
            payload.to_string()
        ],
    )?;
    if let Some(d) = document {
        context.observe(conn, ObjectKind::Document, &[&entity_id])?;
        conn.execute(
            "INSERT INTO documents VALUES (?1,?2,?3)",
            params![
                entity_id,
                d["schema_version"].as_u64().unwrap() as u32,
                d.to_string()
            ],
        )?;
        crate::documents::validate_references(conn, root, &d)?;
    }
    let mut links = input.context.into_iter().chain(input.contexts).peekable();
    if links.peek().is_some() {
        let source = get(conn, &entity_id)?;
        let mut seen = HashSet::new();
        for link in links {
            let kind = enum_string(&link.kind);
            if !seen.insert((link.target_id.clone(), kind.clone())) {
                continue;
            }
            context.observe(conn, ObjectKind::Entity, &[&link.target_id])?;
            let target = get(conn, &link.target_id)?;
            validate_relation(conn, &source, &target, &link.kind)?;
            let relation_id = context.new_id(conn, "relation", ObjectKind::Relation)?;
            context.observe(conn, ObjectKind::Relation, &[&relation_id])?;
            conn.execute(
                "INSERT INTO relations VALUES (?1,?2,?3,?4)",
                params![relation_id, entity_id, target.id, kind],
            )?;
        }
    }
    let record_collection = input.record.as_ref().map(|r| r.collection_id.clone());
    if let Some(seed) = input.record {
        crate::database::observe_record(conn, &entity_id, &seed, context)?;
        crate::database::attach(conn, root, &entity_id, &seed)?;
    }
    change(conn, &entity_id, "entity.create", 0, 1, context)?;
    let entity = get(conn, &entity_id)?;
    crate::search::reindex(conn, &entity)?;
    let record = record_collection
        .as_ref()
        .map(|c| crate::database::record(conn, c, &entity_id))
        .transpose()?;
    Ok((entity, record))
}

impl Workspace {
    pub fn entity_get(&self, input: &IdInput) -> Result<Entity> {
        get(&self.conn, &input.id)
    }
    pub fn entity_create(
        &mut self,
        input: CreateEntity,
        origin: &str,
        request: &str,
    ) -> Result<Entity> {
        Ok(self.entity_create_confirmed(input, origin, request)?.0)
    }
    pub(crate) fn entity_create_confirmed(
        &mut self,
        input: CreateEntity,
        origin: &str,
        request: &str,
    ) -> Result<(Entity, Option<RecordData>)> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let result = create_in_transaction(
            &tx,
            &self.path,
            input,
            &mut MutationContext::individual(origin, request),
        )?;
        tx.commit()?;
        Ok(result)
    }
    pub fn entity_update(
        &mut self,
        input: UpdateEntity,
        origin: &str,
        request: &str,
    ) -> Result<Entity> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let entity = update_in_transaction(
            &tx,
            &self.path,
            input,
            &mut MutationContext::individual(origin, request),
        )?;
        tx.commit()?;
        Ok(entity)
    }
}
pub(crate) fn update_in_transaction(
    conn: &Connection,
    root: &Path,
    input: UpdateEntity,
    context: &mut MutationContext<'_>,
) -> Result<Entity> {
    let current = get(conn, &input.id)?;
    expect(&current, input.expected_revision)?;
    context.observe(conn, ObjectKind::Entity, &[&input.id])?;
    let title = input
        .title
        .map(|t| title(&t))
        .transpose()?
        .unwrap_or(current.title.clone());
    let changes_payload = input.payload.is_some();
    let payload = input
        .payload
        .map(|v| {
            // Completar una tarea no elimina fechas; un payload futuro no se
            // reemplaza por uno menor. La validación se hace sobre la fusión.
            let mut merged = current.payload.as_object().cloned().ok_or_else(|| {
                CoreError::validation(
                    "Unrecognized original payload. Recover it before replacing it.",
                )
            })?;
            let patch = v.as_object().ok_or_else(|| {
                CoreError::validation("payload must be an object with explicit fields.")
            })?;
            merged.extend(patch.clone());
            payload(&current.kind, Value::Object(merged))
        })
        .transpose()?
        .unwrap_or(current.payload.clone());
    if changes_payload && current.kind == EntityKind::Note {
        crate::goals::validate_note_links(
            conn,
            Some(&current.id),
            &payload,
            Some(&current.payload),
            context,
        )?;
    } else if changes_payload && current.kind == EntityKind::Task {
        validate_task_parent(
            conn,
            Some(&current.id),
            &payload,
            Some(&current.payload),
            context,
        )?;
    }
    if let Some(d) = input.document {
        if !matches!(current.kind, EntityKind::Note | EntityKind::Task) {
            return Err(CoreError::validation(
                "Only notes and tasks support documents.",
            ));
        }
        if !current.document_editable {
            return Err(CoreError::new(
                ErrorCode::UnsupportedDocumentFormat,
                "The original document cannot be edited. Recover its JSON.",
            ));
        }
        let d = validate_entity_document(&current.kind, &d)?;
        crate::documents::validate_references(conn, root, &d)?;
        context.observe(conn, ObjectKind::Document, &[&input.id])?;
        conn.execute(
            "INSERT INTO documents (entity_id,schema_version,json) VALUES (?1,?3,?2) ON CONFLICT(entity_id) DO UPDATE SET schema_version=excluded.schema_version,json=excluded.json",
            params![
                input.id,
                d.to_string(),
                d["schema_version"].as_u64().unwrap() as u32
            ],
        )?;
    }
    if changes_payload {
        conn.execute(
            "UPDATE entities SET title=?2,payload=?3 WHERE id=?1",
            params![input.id, title, payload.to_string()],
        )?;
    } else {
        // Un cambio de título/documento no reserializa datos omitidos, incluidos
        // campos futuros y su representación original en SQLite.
        conn.execute(
            "UPDATE entities SET title=?2 WHERE id=?1",
            params![input.id, title],
        )?;
    }
    bump_in_transaction(conn, &current, "entity.update", context)?;
    get(conn, &input.id)
}
impl Workspace {
    pub fn entity_archive(
        &mut self,
        input: RevisionInput,
        archive: bool,
        origin: &str,
        request: &str,
    ) -> Result<Entity> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current = get(&tx, &input.id)?;
        expect(&current, input.expected_revision)?;
        if archive != current.archived_at.is_some() {
            tx.execute(
                "UPDATE entities SET archived_at=?2 WHERE id=?1",
                params![input.id, archive.then(now)],
            )?;
            bump(
                &tx,
                &current,
                if archive {
                    "entity.archive"
                } else {
                    "entity.restore"
                },
                origin,
                request,
            )?;
        }
        let entity = get(&tx, &input.id)?;
        tx.commit()?;
        Ok(entity)
    }
    pub fn entity_list(&self, input: ListEntities) -> Result<Page<Entity>> {
        let n = limit(input.limit)?;
        let (time, key) = cursor(input.cursor.as_deref())?;
        if let Some(ref classification) = input.classification
            && !["area", "resource", "entity", "topic"].contains(&classification.as_str())
        {
            return Err(CoreError::validation("Invalid classification."));
        }
        if let Some(ref state) = input.state
            && !["todo", "done", "planned", "doing", "ongoing", "on_hold"].contains(&state.as_str())
        {
            return Err(CoreError::validation("Invalid state."));
        }
        if input
            .parent_task_id
            .as_ref()
            .is_some_and(|id| uuid::Uuid::parse_str(id).is_err())
        {
            return Err(CoreError::validation("Invalid parent task ID."));
        }
        let kind = input.kind.as_ref().map(enum_string);
        let mut stmt=self.conn.prepare("SELECT id FROM entities WHERE (archived_at IS NOT NULL)=?1 AND (?2 IS NULL OR kind=?2) AND (?3 IS NULL OR json_extract(payload,'$.state')=?3) AND (?4 IS NULL OR json_extract(payload,'$.classification')=?4) AND (?5 IS NULL OR (kind='task' AND json_extract(payload,'$.parent_task_id')=?5)) AND (created_at,id)>(?6,?7) ORDER BY created_at,id LIMIT ?8")?;
        let ids = stmt
            .query_map(
                params![
                    input.archived,
                    kind,
                    input.state,
                    input.classification,
                    input.parent_task_id,
                    time,
                    key,
                    n + 1
                ],
                |r| r.get::<_, String>(0),
            )?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let items = ids
            .iter()
            .map(|i| get(&self.conn, i))
            .collect::<Result<Vec<_>>>()?;
        Ok(page(items, n, |e| json!([e.created_at, e.id]).to_string()))
    }
    pub fn relation_add(
        &mut self,
        input: AddRelation,
        origin: &str,
        request: &str,
    ) -> Result<RelationResult> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let source = get(&tx, &input.source_id)?;
        expect(&source, input.expected_revision)?;
        let target = get(&tx, &input.target_id)?;
        validate_relation(&tx, &source, &target, &input.kind)?;
        let existing: Option<String> = tx
            .query_row(
                "SELECT id FROM relations WHERE source_id=?1 AND target_id=?2 AND kind=?3",
                params![source.id, target.id, enum_string(&input.kind)],
                |r| r.get(0),
            )
            .optional()?;
        let changed = existing.is_none();
        let relation_id = existing.unwrap_or_else(id);
        if changed {
            tx.execute(
                "INSERT INTO relations VALUES (?1,?2,?3,?4)",
                params![relation_id, source.id, target.id, enum_string(&input.kind)],
            )?;
            bump(&tx, &source, "relation.add", origin, request)?;
        }
        let entity = get(&tx, &source.id)?;
        let relation = Relation {
            id: relation_id,
            source_id: source.id,
            target_id: target.id,
            kind: input.kind,
        };
        tx.commit()?;
        Ok(RelationResult {
            relation,
            entity,
            changed,
        })
    }
    pub fn relation_remove(
        &mut self,
        input: RemoveRelation,
        origin: &str,
        request: &str,
    ) -> Result<RelationResult> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let relation = tx.query_row(
            "SELECT id,source_id,target_id,kind FROM relations WHERE id=?1",
            [&input.id],
            relation_row,
        )?;
        let source = get(&tx, &relation.source_id)?;
        expect(&source, input.expected_revision)?;
        tx.execute("DELETE FROM relations WHERE id=?1", [&input.id])?;
        bump(&tx, &source, "relation.remove", origin, request)?;
        let entity = get(&tx, &source.id)?;
        tx.commit()?;
        Ok(RelationResult {
            relation,
            entity,
            changed: true,
        })
    }
    pub fn relation_list(&self, input: ListRelations) -> Result<Page<Relation>> {
        get(&self.conn, &input.entity_id)?;
        let n = limit(input.limit)?;
        let key = input
            .cursor
            .map(|s| serde_json::from_str::<String>(&s))
            .transpose()?
            .unwrap_or_default();
        let mut stmt=self.conn.prepare("SELECT id,source_id,target_id,kind FROM relations WHERE (source_id=?1 OR target_id=?1) AND id>?2 ORDER BY id LIMIT ?3")?;
        let items = stmt
            .query_map(params![input.entity_id, key, n + 1], relation_row)?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(page(items, n, |r| json!(r.id).to_string()))
    }
    pub fn changes_list(&self, input: ListChanges) -> Result<Page<Change>> {
        let n = limit(input.limit)?;
        let (time, key) = cursor(input.cursor.as_deref())?;
        let mut stmt=self.conn.prepare("SELECT id,request_id,entity_id,operation,origin,previous_revision,new_revision,created_at FROM changes WHERE (?1 IS NULL OR entity_id=?1) AND (created_at,id)>(?2,?3) ORDER BY created_at,id LIMIT ?4")?;
        let items = stmt
            .query_map(params![input.entity_id, time, key, n + 1], |r| {
                Ok(Change {
                    id: r.get(0)?,
                    request_id: r.get(1)?,
                    entity_id: r.get(2)?,
                    operation: r.get(3)?,
                    origin: r.get(4)?,
                    previous_revision: r.get(5)?,
                    new_revision: r.get(6)?,
                    created_at: r.get(7)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(page(items, n, |c| json!([c.created_at, c.id]).to_string()))
    }
}
fn validate_relation(
    conn: &Connection,
    source: &Entity,
    target: &Entity,
    kind: &RelationKind,
) -> Result<()> {
    let compatible = source.id != target.id
        && match kind {
            RelationKind::Project => {
                matches!(source.kind, EntityKind::Note | EntityKind::Task)
                    && target.kind == EntityKind::Project
            }
            RelationKind::Tag => source.kind != EntityKind::Tag && target.kind == EntityKind::Tag,
            RelationKind::Person => {
                source.kind != EntityKind::Person && target.kind == EntityKind::Person
            }
        };
    if !compatible {
        return Err(CoreError::validation(
            "Incompatible endpoints for this relation.",
        ));
    }
    crate::goals::validate_tag_link(conn, source, target, kind)?;
    Ok(())
}
fn relation_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Relation> {
    let kind: String = r.get(3)?;
    let kind = match kind.as_str() {
        "project" => RelationKind::Project,
        "tag" => RelationKind::Tag,
        "person" => RelationKind::Person,
        _ => return Err(rusqlite::Error::InvalidQuery),
    };
    Ok(Relation {
        id: r.get(0)?,
        source_id: r.get(1)?,
        target_id: r.get(2)?,
        kind,
    })
}
