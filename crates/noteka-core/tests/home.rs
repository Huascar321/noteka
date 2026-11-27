use noteka_core::execute_json;
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const VIEWS: [&str; 15] = [
    "tasks_today",
    "tasks_inbox",
    "tasks_all",
    "tasks_done",
    "notes_all",
    "notes_inbox",
    "projects_active",
    "projects_planned",
    "projects_board",
    "tags_recent",
    "tags_alphabetical",
    "tags_types",
    "people_contacts",
    "people_new",
    "people_updated",
];
struct F {
    temp: tempfile::TempDir,
    path: std::path::PathBuf,
}
impl F {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("w");
        let f = Self { temp, path };
        f.ok("workspace.create", json!({"timezone":"Pacific/Kiritimati"}));
        f
    }
    fn call(&self, op: &str, input: Value) -> noteka_core::contracts::Response {
        execute_json(
            json!({"workspace":self.path,"command":{"operation":op,"input":input}}),
            "test",
        )
    }
    fn ok(&self, op: &str, input: Value) -> Value {
        let r = self.call(op, input);
        assert!(r.ok, "{:?}", r.error);
        r.data.unwrap()
    }
    fn create(&self, kind: &str, title: &str, payload: Value) -> Value {
        self.ok(
            "entity.create",
            json!({"kind":kind,"title":title,"payload":payload}),
        )
    }
    fn query(&self, v: &str) -> Value {
        self.ok("home.query", json!({"view":v,"as_of":"2026-10-12"}))
    }
    fn db(&self) -> Connection {
        Connection::open(self.path.join("noteka.sqlite")).unwrap()
    }
    fn link(&self, source: &Value, target: &Value, kind: &str) {
        let s = self.ok("entity.get", json!({"id":source["id"]}));
        self.ok("relation.add",json!({"source_id":s["id"],"target_id":target["id"],"kind":kind,"expected_revision":s["revision"]}));
    }
    fn raw(&self, e: &Value, p: Value) {
        self.db()
            .execute(
                "UPDATE entities SET payload=?2 WHERE id=?1",
                params![e["id"].as_str().unwrap(), p.to_string()],
            )
            .unwrap();
    }
    fn seed(&self, kind: &str, n: usize, p: Value) -> Vec<String> {
        let mut db = self.db();
        let tx = db.transaction().unwrap();
        let mut ids = vec![];
        for i in 0..n {
            let id = uuid::Uuid::new_v4().to_string();
            tx.execute("INSERT INTO entities VALUES (?1,?2,?3,1,NULL,'2026-10-11T12:00:00.000000Z','2026-10-11T12:00:00.000000Z',?4)",params![id,kind,format!("Same {:03}",i%10),p.to_string()]).unwrap();
            ids.push(id);
        }
        tx.commit().unwrap();
        ids
    }
}
fn ids(page: &Value) -> BTreeSet<String> {
    page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["entity"]["id"].as_str().unwrap().into())
        .collect()
}
fn invalid(f: &F, input: Value) {
    let r = f.call("home.query", input);
    assert!(!r.ok);
    assert_eq!(
        serde_json::to_value(r.error.unwrap()).unwrap()["code"],
        "validation_error"
    );
}
fn item<'a>(page: &'a Value, e: &Value) -> &'a Value {
    page["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["entity"]["id"] == e["id"])
        .unwrap()
}

#[test]
fn subtasks_are_paginated_local_tasks_and_reject_invalid_parents() {
    let f = F::new();
    let document = json!({"schema_version":2,"blocks":[{"id":"subtasks","type":"subtasks","content":[]}]});
    let parent = f.ok(
        "entity.create",
        json!({"kind":"task","title":"Parent","document":document}),
    );
    assert_eq!(parent["document"], document);
    assert!(parent["document_editable"].as_bool().unwrap());
    let first = f.create("task", "First", json!({"parent_task_id":parent["id"]}));
    let second = f.create("task", "Second", json!({"parent_task_id":parent["id"],"state":"doing"}));
    let nested = f.create("task", "Nested", json!({"parent_task_id":first["id"]}));
    let other = f.create("note", "Not a task", json!({}));
    let unknown = uuid::Uuid::new_v4().to_string();

    let page = f.ok("entity.list", json!({"parent_task_id":parent["id"],"limit":1}));
    assert_eq!(page["items"][0]["id"], first["id"]);
    let page = f.ok("entity.list", json!({"parent_task_id":parent["id"],"limit":1,"cursor":page["next_cursor"]}));
    assert_eq!(page["items"][0]["id"], second["id"]);
    assert!(page["next_cursor"].is_null());
    assert_eq!(
        f.ok("entity.list", json!({"parent_task_id":first["id"]}))["items"][0]["id"],
        nested["id"]
    );

    for invalid in [&parent["id"], &nested["id"], &other["id"], &json!(unknown)] {
        assert!(!f.call("entity.update", json!({"id":parent["id"],"expected_revision":1,"payload":{"parent_task_id":invalid}})).ok);
    }
    let parent_without_block = f.ok(
        "entity.update",
        json!({"id":parent["id"],"expected_revision":1,"document":{"schema_version":2,"blocks":[]}}),
    );
    assert_eq!(
        f.ok("entity.list", json!({"parent_task_id":parent["id"]}))["items"].as_array().unwrap().len(),
        2
    );
    f.ok("entity.archive", json!({"id":parent["id"],"expected_revision":parent_without_block["revision"]}));
    assert!(!f.call("entity.create", json!({"kind":"task","title":"New child","payload":{"parent_task_id":parent["id"]}})).ok);
    let updated = f.ok("entity.update", json!({"id":first["id"],"expected_revision":1,"payload":{"state":"done","board_order":0}}));
    assert_eq!(updated["payload"]["parent_task_id"], parent["id"]);
    assert_eq!(updated["payload"]["board_order"], 0);
}

#[test]
fn today_project_groups_order_by_planned_before_pagination() {
    let f = F::new();
    let project = f.create("project", "Active", json!({"state":"doing"}));
    let inactive = f.create("project", "Planned project", json!({"state":"planned"}));
    let later = f.create(
        "task",
        "Later",
        json!({"state":"doing","planned_date":"2026-10-16","due_date":"2026-10-10","priority":"high"}),
    );
    let early = f.create(
        "task",
        "Early",
        json!({"planned_date":"2026-10-12","due_date":"2026-10-19"}),
    );
    let early_newer = f.create("task", "Early newer", json!({"planned_date":"2026-10-12"}));
    let early_high = f.create(
        "task",
        "Early high",
        json!({"planned_date":"2026-10-12","priority":"high"}),
    );
    let early_low = f.create(
        "task",
        "Early low",
        json!({"planned_date":"2026-10-12","priority":"low"}),
    );
    let unplanned = f.create("task", "Unplanned", json!({"due_date":"2026-10-08"}));
    let unplanned_high = f.create("task", "Unplanned high", json!({"priority":"high"}));
    let done = f.create(
        "task",
        "Done",
        json!({"planned_date":"2026-10-01","state":"done"}),
    );
    let inactive_task = f.create("task", "Inactive", json!({"planned_date":"2026-10-01"}));
    f.create("task", "Unlinked", json!({"planned_date":"2026-10-01"}));
    for task in [
        &later,
        &early,
        &early_newer,
        &early_high,
        &early_low,
        &unplanned,
        &unplanned_high,
        &done,
    ] {
        f.link(task, &project, "project");
    }
    f.link(&inactive_task, &inactive, "project");

    let first = f.ok(
        "home.query",
        json!({"view":"tasks_projects_in_progress","limit":3,"as_of":"2026-10-12"}),
    );
    assert_eq!(first["matching_count"], 7);
    assert_eq!(first["groups"][0]["project_id"], project["id"]);
    assert_eq!(
        first["groups"][0]["entity_ids"],
        json!([early_high["id"], early_newer["id"], early["id"]])
    );
    assert_eq!(first["items"][2]["metadata"]["planned_date"], "2026-10-12");
    assert_eq!(first["items"][2]["metadata"]["due_date"], "2026-10-19");

    let second = f.ok(
        "home.query",
        json!({"view":"tasks_projects_in_progress","limit":3,"cursor":first["next_cursor"]}),
    );
    assert_eq!(
        second["groups"][0]["entity_ids"],
        json!([early_low["id"], later["id"], unplanned_high["id"]])
    );
    let third = f.ok(
        "home.query",
        json!({"view":"tasks_projects_in_progress","limit":3,"cursor":second["next_cursor"]}),
    );
    assert_eq!(third["groups"][0]["entity_ids"], json!([unplanned["id"]]));
    assert!(third["next_cursor"].is_null());

    let titles = |view| {
        f.query(view)["items"].as_array().unwrap().iter()
            .map(|item| item["entity"]["title"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
    };
    assert_eq!(titles("tasks_scheduled"), ["Early", "Later", "Unplanned"]);
    assert_eq!(titles("tasks_no_due"), ["Unlinked", "Inactive", "Early high", "Early newer", "Early low", "Unplanned high"]);
    assert_eq!(titles("tasks_active_projects"), ["Inactive", "Early high", "Early newer", "Early", "Early low", "Later", "Unplanned high", "Unplanned"]);

    f.create("task", "Inbox later", json!({"planned_date":"2026-10-13","priority":"high"}));
    f.create("task", "Inbox unplanned", json!({"priority":"high"}));
    f.create("task", "Inbox first by priority", json!({"planned_date":"2026-10-01","priority":"high"}));
    assert_eq!(titles("tasks_inbox"), ["Inbox first by priority", "Unlinked", "Inbox later", "Inbox unplanned"]);
}

#[test]
fn today_workflow_differences_civil_defaults_and_strict_cursors() {
    let f = F::new();
    let late = f.create("task", "Late", json!({"due_date":"2026-10-11"}));
    let today = f.create(
        "task",
        "Today",
        json!({"due_date":"2026-10-12","inbox":false}),
    );
    f.create("task", "Future", json!({"due_date":"2026-10-13"}));
    f.create(
        "task",
        "Done",
        json!({"due_date":"2026-10-11","state":"done"}),
    );
    let planned = f.create("task", "Planned only", json!({"planned_date":"2026-10-12"}));
    assert_eq!(
        ids(&f.query("tasks_today")),
        BTreeSet::from([
            late["id"].as_str().unwrap().into(),
            today["id"].as_str().unwrap().into()
        ])
    );
    let my = f.ok(
        "workflow.query",
        json!({"view":"my_day","as_of":"2026-10-12"}),
    );
    assert_eq!(my["items"][0]["id"], planned["id"]);
    assert_eq!(
        f.ok(
            "workflow.query",
            json!({"view":"overdue","as_of":"2026-10-12"})
        )["items"][0]["id"],
        late["id"]
    );
    let now = chrono::Utc::now()
        .with_timezone(&chrono_tz::Pacific::Kiritimati)
        .date_naive()
        .to_string();
    assert_eq!(
        f.ok("home.query", json!({"view":"tasks_today"}))["date"],
        now
    );
    for input in [
        json!({"view":"future"}),
        json!({"view":"tasks_today","as_of":"2026-02-30"}),
        json!({"view":"tasks_all","limit":0}),
        json!({"view":"tasks_all","limit":101}),
        json!({"view":"tasks_all","cursor":"[]"}),
        json!({"view":"tasks_all","extra":1}),
    ] {
        invalid(&f, input);
    }
    let first = f.ok(
        "home.query",
        json!({"view":"tasks_all","as_of":"2026-10-12","limit":1}),
    );
    let cursor = first["next_cursor"].clone();
    let second = f.ok(
        "home.query",
        json!({"view":"tasks_all","limit":1,"cursor":cursor}),
    );
    assert_eq!(second["date"], "2026-10-12");
    for input in [
        json!({"view":"tasks_done","limit":1,"cursor":cursor}),
        json!({"view":"tasks_all","as_of":"2026-10-13","limit":1,"cursor":cursor}),
        json!({"view":"tasks_all","cursor":cursor}),
    ] {
        invalid(&f, input);
    }
    let foreign = F::new();
    invalid(
        &foreign,
        json!({"view":"tasks_all","limit":1,"cursor":cursor}),
    );
    let mut raw: Value = serde_json::from_str(cursor.as_str().unwrap()).unwrap();
    raw["version"] = json!(99);
    invalid(
        &f,
        json!({"view":"tasks_all","limit":1,"cursor":raw.to_string()}),
    );
    let base: Value = serde_json::from_str(cursor.as_str().unwrap()).unwrap();
    for (key, value) in [
        ("offset", json!(0)),
        ("offset", json!(10001)),
        ("offset", json!(-1)),
        ("unexpected", json!(true)),
        ("limit", json!(99)),
    ] {
        let mut c = base.clone();
        c[key] = value;
        invalid(
            &f,
            json!({"view":"tasks_all","limit":1,"cursor":c.to_string()}),
        );
    }
    invalid(&f, json!({"view":"tasks_all","cursor":"x".repeat(2049)}));
    for day in ["0000-01-01", "10000-01-01", "2026-1-02", "2026-13-01"] {
        invalid(&f, json!({"view":"tasks_all","as_of":day}));
    }
    for limit in [1, 100] {
        assert_eq!(
            f.ok("home.query", json!({"view":"tasks_all","limit":limit}))["view"],
            "tasks_all"
        );
    }
}

#[test]
fn every_view_orders_and_paginates_unique_originals_and_declared_groups() {
    let f = F::new();
    for (kind, p) in [
        (
            "task",
            json!({"state":"todo","due_date":"2026-10-12","inbox":true}),
        ),
        ("note", json!({})),
        ("project", json!({"state":"doing"})),
        ("tag", json!({"classification":"topic"})),
        ("person", json!({})),
    ] {
        f.seed(kind, 51, p);
    }
    f.seed("task", 51, json!({"state":"done"}));
    f.seed("project", 51, json!({"state":"planned"}));
    for view in VIEWS {
        let mut cursor = Value::Null;
        let mut seen = BTreeSet::new();
        let mut expected = 0;
        loop {
            let page = f.ok(
                "home.query",
                json!({"view":view,"as_of":"2026-10-12","cursor":cursor}),
            );
            if expected == 0 {
                expected = page["matching_count"].as_u64().unwrap();
            }
            let local = ids(&page);
            assert!(local.len() <= 50);
            for id in &local {
                assert!(seen.insert(id.clone()), "{view}");
            }
            for g in page["groups"].as_array().unwrap() {
                for id in g["entity_ids"].as_array().unwrap() {
                    assert!(local.contains(id.as_str().unwrap()));
                }
            }
            cursor = page["next_cursor"].clone();
            if cursor.is_null() {
                break;
            }
        }
        assert_eq!(seen.len() as u64, expected, "{view}");
        assert!(expected >= 51);
    }
    assert_eq!(
        f.query("projects_board")["groups"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    let tag_groups = f.query("tags_types")["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|group| group["key"].as_str().unwrap().to_owned())
        .collect::<Vec<_>>();
    // Entity was added later without folding existing Topic tags into it.
    assert_eq!(tag_groups, ["area", "resource", "entity", "topic"]);
    let old = f.ok(
        "workflow.query",
        json!({"view":"active_projects","limit":200}),
    );
    assert_eq!(old["items"].as_array().unwrap().len(), 102);
    assert_eq!(f.query("projects_active")["matching_count"], 51);
    let people = f.query("people_contacts");
    let titles = people["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["entity"]["title"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert!(titles.windows(2).all(|a| a[0] <= a[1]));
}

#[test]
fn doing_tasks_are_pending_for_views_workflows_and_project_progress() {
    let f = F::new();
    let project = f.create("project", "Active", json!({"state":"doing"}));
    let task = f.create(
        "task",
        "Doing task",
        json!({"state":"doing","due_date":"2026-10-12","planned_date":"2026-10-12","inbox":true}),
    );
    let overdue = f.create(
        "task",
        "Doing overdue",
        json!({"state":"doing","due_date":"2026-10-05","inbox":true}),
    );
    f.link(&task, &project, "project");
    f.link(&overdue, &project, "project");
    let id = task["id"].as_str().unwrap();
    let overdue_id = overdue["id"].as_str().unwrap();
    for view in [
        "tasks_today",
        "tasks_week",
        "tasks_scheduled",
        "tasks_active_projects",
        "tasks_projects_in_progress",
        "tasks_all",
    ] {
        assert!(
            ids(&f.query(view)).iter().any(|row| row.as_str() == id),
            "{view}"
        );
    }
    let free = f.create("task", "Doing sin proyecto", json!({"state":"doing"}));
    assert!(ids(&f.query("tasks_inbox")).contains(free["id"].as_str().unwrap()));
    assert!(!ids(&f.query("tasks_inbox")).iter().any(|row| row.as_str() == id));
    assert!(
        !ids(&f.query("tasks_done"))
            .iter()
            .any(|row| row.as_str() == id)
    );
    for view in ["my_day", "pending"] {
        let page = f.ok(
            "workflow.query",
            json!({"view":view,"limit":50,"as_of":"2026-10-12"}),
        );
        assert!(
            page["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item["id"] == id),
            "{view}"
        );
    }
    let inbox_page = f.ok(
        "workflow.query",
        json!({"view":"inbox","limit":50,"as_of":"2026-10-12"}),
    );
    let inbox_ids = inbox_page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert!(inbox_ids.contains(&free["id"].as_str().unwrap()));
    assert!(!inbox_ids.contains(&id));
    let overdue_page = f.ok(
        "workflow.query",
        json!({"view":"overdue","limit":50,"as_of":"2026-10-12"}),
    );
    assert!(
        overdue_page["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["id"] == overdue_id)
    );
    let summary = &f.query("projects_active")["items"][0]["summary"];
    assert_eq!(summary["pending"], 2);
    assert_eq!(summary["done"], 0);
    assert_eq!(summary["total"], 2);
}

#[test]
fn summaries_context_duplicates_archive_and_unknown_fields_are_conservative() {
    let f = F::new();
    let a = f.create("project", "A", json!({"state":"doing"}));
    let b = f.create("project", "B", json!({}));
    let empty = f.create("project", "Empty", json!({}));
    let tag = f.create("tag", "Tag", json!({"classification":"area"}));
    let person = f.create("person", "Contact", json!({}));
    let t = f.create("task", "Shared", json!({"due_date":"2026-10-11"}));
    f.link(&t, &a, "project");
    f.link(&t, &b, "project");
    for i in 0..51 {
        let n = f.create(
            "task",
            &format!("T{i}"),
            json!({"state":if i%2==0{"done"}else{"todo"}}),
        );
        f.link(&n, &a, "project");
    }
    let note = f.create("note", "Original", json!({}));
    f.link(&note, &tag, "tag");
    f.link(&note, &b, "project");
    f.link(&note, &person, "person");
    let notes = f.seed("note", 51, json!({}));
    let db = f.db();
    for id in notes {
        db.execute(
            "INSERT INTO relations VALUES (?1,?2,?3,'tag')",
            params![
                uuid::Uuid::new_v4().to_string(),
                id,
                tag["id"].as_str().unwrap()
            ],
        )
        .unwrap();
    }
    let page = f.query("projects_board");
    let s = &item(&page, &a)["summary"];
    assert_eq!(s["total"], 52);
    assert_eq!(s["done"], 26);
    assert_eq!(s["pending"], 26);
    assert_eq!(s["overdue"], 1);
    assert_eq!(s["progress_percent"], 50);
    assert!(item(&page, &empty)["summary"]["progress_percent"].is_null());
    assert_eq!(
        item(&f.query("tags_recent"), &tag)["summary"]["note_count"],
        52
    );
    let grouped = f.query("tasks_all");
    let occurrences = grouped["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|g| g["entity_ids"].as_array().unwrap())
        .filter(|id| **id == t["id"])
        .count();
    assert_eq!(occurrences, 2);
    let revision = f.ok("entity.get", json!({"id":b["id"]}))["revision"].clone();
    f.ok(
        "entity.archive",
        json!({"id":b["id"],"expected_revision":revision}),
    );
    assert!(
        item(&f.query("notes_all"), &note)["context"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == b["id"] && !c["archived_at"].is_null())
    );
    f.raw(
        &t,
        json!({"state":"future","due_date":"2026-10-11","future":{"keep":true}}),
    );
    assert!(
        !item(&f.query("projects_board"), &a)["summary"]["available"]
            .as_bool()
            .unwrap()
    );
    assert_eq!(f.query("tasks_today")["unavailable_count"], 1);
    f.raw(&note, json!({"future":{"keep":true}}));
    assert_eq!(
        item(&f.query("notes_all"), &note)["metadata"]["inbox"],
        true
    );
    f.raw(&t, json!({"state":null}));
    assert!(item(&f.query("tasks_all"), &t)["metadata"]["state"].is_null());
    f.raw(&note, json!([]));
    assert!(
        item(&f.query("notes_all"), &note)["metadata"]["issues"]
            .as_array()
            .unwrap()
            .contains(&json!("payload"))
    );
}

#[test]
fn preservation_backup_future_documents_and_scope_are_real() {
    let f = F::new();
    for version in [1, 2, 3] {
        f.ok("entity.create",json!({"kind":"note","title":format!("v{version}"),"document":{"schema_version":version,"blocks":[]}}));
    }
    let n = f.create("note", "Future", json!({}));
    f.db()
        .execute(
            "UPDATE documents SET json=?2,schema_version=99 WHERE entity_id=?1",
            params![
                n["id"].as_str().unwrap(),
                "{\"schema_version\":99,\"future\":true}"
            ],
        )
        .unwrap();
    let snapshot = || {
        let db = f.db();
        [
            "SELECT json_array(id,title,revision,payload,created_at,updated_at,archived_at) FROM entities ORDER BY id",
            "SELECT json FROM documents ORDER BY entity_id",
            "SELECT json_array(id,source_id,target_id,kind) FROM relations ORDER BY id",
            "SELECT json_array(id,request_id,entity_id,operation,origin,previous_revision,new_revision,created_at) FROM changes ORDER BY id",
            "SELECT text FROM search_fts ORDER BY entity_id,block_id",
        ]
        .iter()
        .map(|sql| {
            db.prepare(sql)
                .unwrap()
                .query_map([], |r| r.get::<_, String>(0))
                .unwrap()
                .collect::<std::result::Result<Vec<_>, _>>()
                .unwrap()
        })
        .collect::<Vec<_>>()
    };
    let before = snapshot();
    for v in VIEWS {
        f.query(v);
    }
    assert_eq!(before, snapshot());
    let backup = f.temp.path().join("backup");
    let restored = f.temp.path().join("restored");
    f.ok("workspace.backup", json!({"destination":backup}));
    f.ok(
        "workspace.restore",
        json!({"backup":backup,"destination":restored}),
    );
    for view in VIEWS {
        let r = execute_json(
            json!({"workspace":restored,"command":{"operation":"home.query","input":{"view":view,"as_of":"2026-10-12"}}}),
            "test",
        );
        assert!(r.ok);
        assert_eq!(r.data.unwrap(), f.query(view));
    }
    let p = f.ok("home.query", json!({"view":"notes_all","limit":1}));
    let r = execute_json(
        json!({"workspace":restored,"command":{"operation":"home.query","input":{"view":"notes_all","limit":1,"cursor":p["next_cursor"]}}}),
        "test",
    );
    assert!(!r.ok);
    let body = f.ok("entity.get", json!({"id":n["id"]}));
    assert_eq!(body["document"]["future"], true);
    assert!(!f.query("notes_all").to_string().contains("schema_version"));
}

#[test]
fn view_membership_orders_and_partial_metadata_are_explicit() {
    let f = F::new();
    let ordered = |view: &str| {
        f.query(view)["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["entity"]["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let note_in = f.create("note", "Inbox", json!({}));
    let note_out = f.create("note", "Organizada", json!({"inbox":false}));
    assert_eq!(
        ids(&f.query("notes_all")),
        BTreeSet::from([
            note_in["id"].as_str().unwrap().into(),
            note_out["id"].as_str().unwrap().into()
        ])
    );
    // Inbox deriva de relaciones: la bandera manual no decide pertenencia.
    assert_eq!(
        ids(&f.query("notes_inbox")),
        BTreeSet::from([
            note_in["id"].as_str().unwrap().into(),
            note_out["id"].as_str().unwrap().into()
        ])
    );
    let todo = f.create(
        "task",
        "Pendiente",
        json!({"inbox":false,"due_date":"2026-10-11"}),
    );
    let done = f.create("task", "Completa", json!({"state":"done","inbox":true}));
    let no_due = f.create("task", "No date", json!({"due_date":null}));
    assert_eq!(
        ordered("tasks_inbox"),
        vec![
            no_due["id"].as_str().unwrap(),
            todo["id"].as_str().unwrap()
        ]
    );
    assert_eq!(ordered("tasks_done"), vec![done["id"].as_str().unwrap()]);
    assert_eq!(ordered("tasks_today"), vec![todo["id"].as_str().unwrap()]);
    let mut projects = vec![];
    for state in ["planned", "doing", "ongoing", "done", "on_hold"] {
        projects.push(f.create("project", state, json!({"state":state})));
    }
    assert_eq!(
        ordered("projects_active"),
        projects[1..3]
            .iter()
            .map(|p| p["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ordered("projects_planned"),
        vec![projects[0]["id"].as_str().unwrap()]
    );
    assert_eq!(
        ordered("projects_board"),
        projects
            .iter()
            .map(|p| p["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    );
    for task in [&todo, &done, &no_due] {
        f.link(task, &projects[0], "project");
    }
    assert!(ids(&f.query("tasks_inbox")).is_empty());
    let summary = f.query("projects_planned")["items"][0]["summary"].clone();
    assert_eq!(summary["total"], 3);
    assert_eq!(summary["done"], 1);
    assert_eq!(summary["pending"], 2);
    assert_eq!(summary["overdue"], 1);
    assert_eq!(summary["progress_percent"], 33);
    let area = f.create("tag", "z", json!({"classification":"area"}));
    let resource = f.create("tag", "B", json!({"classification":"resource"}));
    let topic = f.create("tag", "a", json!({"classification":"topic"}));
    let db = f.db();
    for tag in [&area, &resource, &topic] {
        db.execute(
            "UPDATE entities SET updated_at='2026-10-11T12:00:00.000000Z' WHERE id=?1",
            params![tag["id"].as_str().unwrap()],
        )
        .unwrap();
    }
    let mut tied = vec![
        area["id"].as_str().unwrap().to_owned(),
        resource["id"].as_str().unwrap().to_owned(),
        topic["id"].as_str().unwrap().to_owned(),
    ];
    tied.sort();
    assert_eq!(ordered("tags_recent"), tied);
    db.execute(
        "UPDATE entities SET updated_at='2026-10-12T12:00:00.000000Z' WHERE id=?1",
        params![area["id"].as_str().unwrap()],
    )
    .unwrap();
    assert_eq!(ordered("tags_recent")[0], area["id"].as_str().unwrap());
    assert_eq!(
        ordered("tags_alphabetical"),
        vec![
            topic["id"].as_str().unwrap(),
            resource["id"].as_str().unwrap(),
            area["id"].as_str().unwrap()
        ]
    );
    assert_eq!(
        ordered("tags_types"),
        vec![
            area["id"].as_str().unwrap(),
            resource["id"].as_str().unwrap(),
            topic["id"].as_str().unwrap()
        ]
    );
    // La bandera inbox es dato heredado: no afecta pertenencia ni disponibilidad.
    f.raw(
        &todo,
        json!({"state":"todo","due_date":"2026-10-11","priority":"future","inbox":null}),
    );
    assert_eq!(ordered("tasks_today"), vec![todo["id"].as_str().unwrap()]);
    let raw_inbox = f.create("task", "Inbox heredado", json!({}));
    f.raw(
        &raw_inbox,
        json!({"state":"todo","due_date":null,"inbox":null}),
    );
    assert!(ids(&f.query("tasks_inbox")).contains(raw_inbox["id"].as_str().unwrap()));
    assert_eq!(f.query("tasks_inbox")["unavailable_count"], 0);
    assert_eq!(
        item(&f.query("projects_planned"), &projects[0])["summary"]["progress_percent"],
        33
    );
    f.raw(&todo, json!({"due_date":"invalid"}));
    assert_eq!(f.query("tasks_today")["unavailable_count"], 1);
    assert_eq!(
        item(&f.query("projects_planned"), &projects[0])["summary"]["available"],
        false
    );
    f.raw(&note_in, Value::Null);
    assert_eq!(f.query("notes_all")["matching_count"], 2);
    assert_eq!(f.query("notes_inbox")["unavailable_count"], 0);
    assert!(ids(&f.query("notes_inbox")).contains(note_in["id"].as_str().unwrap()));
    f.raw(&topic, json!({"classification":null}));
    let tags = f.query("tags_types");
    assert_eq!(tags["unavailable_count"], 1);
    assert!(!ids(&tags).contains(topic["id"].as_str().unwrap()));
    assert_eq!(
        f.ok("entity.get", json!({"id":topic["id"]}))["payload"],
        json!({"classification": null})
    );
}

#[test]
fn candidate_source_group_limits_and_context_truncation_do_not_fake_success() {
    let f = F::new();
    let projects = f.seed("project", 201, json!({}));
    let task = f.create("task", "Many contexts", json!({}));
    let db = f.db();
    for id in &projects {
        db.execute(
            "INSERT INTO relations VALUES (?1,?2,?3,'project')",
            params![
                uuid::Uuid::new_v4().to_string(),
                task["id"].as_str().unwrap(),
                id
            ],
        )
        .unwrap();
    }
    invalid(&f, json!({"view":"tasks_all"}));
    db.execute(
        "DELETE FROM relations WHERE target_id IN (?1,?2)",
        params![projects[0], projects[1]],
    )
    .unwrap();
    let p = f.query("tasks_all");
    assert_eq!(p["items"][0]["context_total"], 199);
    assert_eq!(p["items"][0]["context"].as_array().unwrap().len(), 50);
    assert_eq!(p["groups"].as_array().unwrap().len(), 200);
    let g = F::new();
    g.seed("person", 10000, json!({}));
    assert_eq!(g.query("people_contacts")["matching_count"], 10000);
    g.seed("person", 1, json!({}));
    invalid(&g, json!({"view":"people_contacts"}));
    let h = F::new();
    let tag = h.create("tag", "Tag", json!({"classification":"topic"}));
    let notes = h.seed("note", 10000, json!({}));
    let mut db = h.db();
    let tx = db.transaction().unwrap();
    for id in notes {
        tx.execute(
            "INSERT INTO relations VALUES (?1,?2,?3,'tag')",
            params![
                uuid::Uuid::new_v4().to_string(),
                id,
                tag["id"].as_str().unwrap()
            ],
        )
        .unwrap();
    }
    tx.commit().unwrap();
    assert_eq!(
        h.query("tags_types")["items"][0]["summary"]["note_count"],
        10000
    );
    let extra = h.seed("note", 1, json!({}));
    db.execute(
        "INSERT INTO relations VALUES (?1,?2,?3,'tag')",
        params![
            uuid::Uuid::new_v4().to_string(),
            extra[0],
            tag["id"].as_str().unwrap()
        ],
    )
    .unwrap();
    invalid(&h, json!({"view":"tags_types"}));
}

#[test]
fn incompatible_links_full_link_cap_and_summary_archive_ties() {
    let f = F::new();
    let tag = f.create("tag", "Tag", json!({"classification":"topic"}));
    let notes = f.seed("note", 2, json!({}));
    let db = f.db();
    for id in &notes {
        db.execute(
            "INSERT INTO relations VALUES (?1,?2,?3,'tag')",
            params![
                uuid::Uuid::new_v4().to_string(),
                id,
                tag["id"].as_str().unwrap()
            ],
        )
        .unwrap();
    }
    let last = notes.iter().min().unwrap();
    assert_eq!(
        f.query("tags_types")["items"][0]["summary"]["last_note"]["id"],
        *last
    );
    f.ok("entity.archive", json!({"id":last,"expected_revision":1}));
    assert_eq!(
        f.query("tags_types")["items"][0]["summary"]["note_count"],
        1
    );
    f.ok("entity.restore", json!({"id":last,"expected_revision":2}));
    assert_eq!(
        f.query("tags_types")["items"][0]["summary"]["note_count"],
        2
    );
    let person = f.create("person", "Person", json!({}));
    db.execute(
        "INSERT INTO relations VALUES (?1,?2,?3,'project')",
        params![
            uuid::Uuid::new_v4().to_string(),
            notes[0],
            person["id"].as_str().unwrap()
        ],
    )
    .unwrap();
    let r = f.call("home.query", json!({"view":"notes_all"}));
    assert!(!r.ok);
    assert_eq!(
        serde_json::to_value(r.error.unwrap()).unwrap()["code"],
        "storage_error"
    );
    let h = F::new();
    let people = h.seed("person", 5001, json!({}));
    let tags = h.seed("tag", 10, json!({"classification":"area"}));
    let mut db = h.db();
    let tx = db.transaction().unwrap();
    for p in &people[..5000] {
        for t in &tags {
            tx.execute(
                "INSERT INTO relations VALUES (?1,?2,?3,'tag')",
                params![uuid::Uuid::new_v4().to_string(), p, t],
            )
            .unwrap();
        }
    }
    tx.commit().unwrap();
    assert_eq!(
        h.query("tags_recent")["items"].as_array().unwrap().len(),
        10
    );
    db.execute(
        "INSERT INTO relations VALUES (?1,?2,?3,'tag')",
        params![uuid::Uuid::new_v4().to_string(), people[5000], tags[0]],
    )
    .unwrap();
    invalid(&h, json!({"view":"tags_recent"}));
}

#[test]
fn timestamp_and_id_orders_civil_age_and_archived_today() {
    let f = F::new();
    let mut people = f.seed("person", 4, json!({}));
    people.sort();
    let db = f.db();
    for (i, id) in people.iter().enumerate() {
        db.execute(
            "UPDATE entities SET title=?2,created_at=?3,updated_at=?4 WHERE id=?1",
            params![
                id,
                if i < 2 { "á" } else { "A" },
                format!("2026-10-{:02}T12:00:00.000000Z", 10 + i),
                format!("2026-10-{:02}T12:00:00.000000Z", 13 - i)
            ],
        )
        .unwrap();
    }
    let ordered = |v: &str| {
        f.query(v)["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["entity"]["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        ordered("people_contacts"),
        vec![
            people[2].clone(),
            people[3].clone(),
            people[0].clone(),
            people[1].clone()
        ]
    );
    // New and Updated filter by civil period, then share Contacts' gallery
    // order with title/ID fallback (match-home-people-reference design).
    let title_order = vec![
        people[2].clone(),
        people[3].clone(),
        people[0].clone(),
        people[1].clone(),
    ];
    assert_eq!(ordered("people_new"), title_order);
    assert_eq!(ordered("people_updated"), title_order);
    db.execute(
        "UPDATE entities SET payload=json_set(payload,'$.gallery_order',0) WHERE id=?1",
        params![people[1]],
    )
    .unwrap();
    let gallery_order = vec![
        people[1].clone(),
        people[2].clone(),
        people[3].clone(),
        people[0].clone(),
    ];
    for view in ["people_contacts", "people_new", "people_updated"] {
        assert_eq!(ordered(view), gallery_order, "{view}");
    }
    let n = f.create("note", "Civil age", json!({}));
    db.execute(
        "UPDATE entities SET updated_at='2026-10-11T12:00:00Z' WHERE id=?1",
        params![n["id"].as_str().unwrap()],
    )
    .unwrap();
    assert_eq!(
        item(&f.query("notes_all"), &n)["metadata"]["updated_days_ago"],
        0
    );
    db.execute(
        "UPDATE entities SET updated_at='2026-10-13T12:00:00Z' WHERE id=?1",
        params![n["id"].as_str().unwrap()],
    )
    .unwrap();
    assert_eq!(
        item(&f.query("notes_all"), &n)["metadata"]["updated_days_ago"],
        -2
    );
    let t = f.create("task", "Archived", json!({"due_date":"2026-10-12"}));
    f.ok(
        "entity.archive",
        json!({"id":t["id"],"expected_revision":1}),
    );
    assert_eq!(f.query("tasks_today")["matching_count"], 0);
}

#[test]
fn pending_tasks_filter_before_pagination_preserves_all_and_moves_on_completion() {
    let f = F::new();
    let project = f.create("project", "Project", json!({"state":"doing"}));
    let todo = f.create("task", "Pending", json!({"state":"todo"}));
    let doing = f.create("task", "In progress", json!({"state":"doing"}));
    let done = f.create("task", "Completed", json!({"state":"done"}));
    let unknown = f.create("task", "Future state", json!({"state":"todo"}));
    f.raw(&unknown, json!({"state":"future_state"}));
    f.link(&todo, &project, "project");

    let first = f.ok(
        "home.query",
        json!({"view":"tasks_pending","as_of":"2026-10-12","limit":1}),
    );
    assert_eq!(first["matching_count"], 2);
    assert_eq!(first["unavailable_count"], 1);
    let next = f.ok("home.query", json!({"view":"tasks_pending","as_of":"2026-10-12","limit":1,"cursor":first["next_cursor"]}));
    assert_eq!(next["matching_count"], 2);
    assert!(next["next_cursor"].is_null());
    let actual = ids(&first)
        .union(&ids(&next))
        .cloned()
        .collect::<BTreeSet<_>>();
    assert_eq!(
        actual,
        BTreeSet::from([
            todo["id"].as_str().unwrap().into(),
            doing["id"].as_str().unwrap().into()
        ])
    );
    let all = f.query("tasks_all");
    assert_eq!(ids(&all).len(), 4);
    assert!(ids(&all).contains(done["id"].as_str().unwrap()));
    let pending = f.query("tasks_pending");
    assert!(
        pending["groups"]
            .as_array()
            .unwrap()
            .iter()
            .any(|g| g["project_id"] == project["id"]
                && g["entity_ids"].as_array().unwrap().contains(&todo["id"]))
    );
    invalid(
        &f,
        json!({"view":"tasks_all","as_of":"2026-10-12","limit":1,"cursor":first["next_cursor"]}),
    );

    let fresh = f.ok("entity.get", json!({"id":todo["id"]}));
    f.ok(
        "entity.update",
        json!({"id":todo["id"],"expected_revision":fresh["revision"],"payload":{"state":"done"}}),
    );
    assert!(!ids(&f.query("tasks_pending")).contains(todo["id"].as_str().unwrap()));
    assert!(ids(&f.query("tasks_done")).contains(todo["id"].as_str().unwrap()));
    assert_eq!(ids(&f.query("tasks_all")).len(), 4);
}

#[test]
fn projects_calendar_keeps_done_and_undated_without_changing_deadlines_query() {
    let f = F::new();
    let active = f.create(
        "project",
        "Active",
        json!({"state":"doing","end_date":"2026-11-10"}),
    );
    let completed = f.create(
        "project",
        "Completed",
        json!({"state":"done","end_date":"2026-11-11"}),
    );
    let undated = f.create("project", "Undated", json!({"state":"planned"}));
    let invalid_date = f.create("project", "Unknown date", json!({"state":"ongoing"}));
    f.raw(
        &invalid_date,
        json!({"state":"ongoing","end_date":"2026-02-30"}),
    );
    let archived = f.create("project", "Archived", json!({"state":"doing"}));
    f.ok(
        "entity.archive",
        json!({"id":archived["id"],"expected_revision":archived["revision"]}),
    );
    let source_archived = f.create("project", "Archived source", json!({"state":"doing","source":{"provider":"notion","collection":"Projects","archived":true}}));
    let all = f.query("projects_calendar");
    assert_eq!(ids(&all).len(), 4);
    for e in [&active, &completed, &undated, &invalid_date] {
        assert!(ids(&all).contains(e["id"].as_str().unwrap()));
    }
    for e in [&archived, &source_archived] {
        assert!(!ids(&all).contains(e["id"].as_str().unwrap()));
    }
    assert!(
        item(&all, &invalid_date)["metadata"]["issues"]
            .as_array()
            .unwrap()
            .contains(&json!("end_date"))
    );
    assert_eq!(
        ids(&f.query("projects_deadlines")),
        BTreeSet::from([active["id"].as_str().unwrap().into()])
    );
    let first = f.ok(
        "home.query",
        json!({"view":"projects_calendar","as_of":"2026-10-12","limit":1}),
    );
    assert_eq!(first["matching_count"], 4);
    assert_eq!(first["items"][0]["entity"]["id"], active["id"]);
    invalid(
        &f,
        json!({"view":"projects_deadlines","as_of":"2026-10-12","limit":1,"cursor":first["next_cursor"]}),
    );
}

#[test]
fn task_calendars_filter_selected_civil_period_before_pagination() {
    let f = F::new();
    let due = f.create(
        "task",
        "December",
        json!({"state":"todo","due_date":"2026-12-31"}),
    );
    let done = f.create(
        "task",
        "January done",
        json!({"state":"done","due_date":"2027-01-01"}),
    );
    let outside = f.create(
        "task",
        "Outside week",
        json!({"state":"doing","due_date":"2027-01-05"}),
    );
    let none = f.create("task", "No date", json!({"state":"todo"}));
    let invalid_date = f.create("task", "Unknown date", json!({"state":"todo"}));
    f.raw(
        &invalid_date,
        json!({"state":"todo","due_date":"2026-02-30"}),
    );
    let week = f.ok(
        "home.query",
        json!({"view":"tasks_calendar_week","as_of":"2026-12-31"}),
    );
    assert_eq!(
        ids(&week),
        BTreeSet::from([
            due["id"].as_str().unwrap().into(),
            done["id"].as_str().unwrap().into(),
            none["id"].as_str().unwrap().into(),
            invalid_date["id"].as_str().unwrap().into()
        ])
    );
    assert!(!ids(&week).contains(outside["id"].as_str().unwrap()));
    assert!(
        item(&week, &invalid_date)["metadata"]["issues"]
            .as_array()
            .unwrap()
            .contains(&json!("due_date"))
    );
    let month = f.ok(
        "home.query",
        json!({"view":"tasks_calendar_month","as_of":"2026-12-31"}),
    );
    assert_eq!(
        ids(&month),
        BTreeSet::from([
            due["id"].as_str().unwrap().into(),
            none["id"].as_str().unwrap().into(),
            invalid_date["id"].as_str().unwrap().into()
        ])
    );
    let old_week = f.ok(
        "home.query",
        json!({"view":"tasks_week","as_of":"2026-12-31"}),
    );
    assert_eq!(
        ids(&old_week),
        BTreeSet::from([due["id"].as_str().unwrap().into()])
    );
    let first = f.ok(
        "home.query",
        json!({"view":"tasks_calendar_week","as_of":"2026-12-31","limit":1}),
    );
    assert_eq!(first["matching_count"], 4);
    assert!(first["next_cursor"].is_string());
    invalid(
        &f,
        json!({"view":"tasks_calendar_week","as_of":"2027-01-05","limit":1,"cursor":first["next_cursor"]}),
    );
    invalid(
        &f,
        json!({"view":"tasks_week","as_of":"2026-12-31","limit":1,"cursor":first["next_cursor"]}),
    );
}

#[test]
fn notes_general_includes_voice_without_changing_the_existing_library_query() {
    let f = F::new();
    let reference = f.create("note", "General", json!({"note_type":"reference"}));
    let voice = f.create("note", "Voice", json!({"note_type":"voice"}));
    let clip = f.create("note", "Clip", json!({"note_type":"web_clip"}));
    let journal = f.create("note", "Journal", json!({"note_type":"journal"}));
    let goal = f.create("note", "Goal", json!({"goal":{"state":"active"}}));
    let archived = f.create("note", "Archived", json!({"note_type":"voice","source":{"provider":"notion","collection":"Notes","archived":true}}));
    let general = f.query("notes_general");
    assert_eq!(
        ids(&general),
        BTreeSet::from([
            reference["id"].as_str().unwrap().into(),
            voice["id"].as_str().unwrap().into()
        ])
    );
    for item in [&clip, &journal, &goal, &archived] {
        assert!(!ids(&general).contains(item["id"].as_str().unwrap()));
    }
    assert!(!ids(&f.query("notes_library")).contains(voice["id"].as_str().unwrap()));
    assert!(ids(&f.query("notes_voice")).contains(voice["id"].as_str().unwrap()));
    assert!(ids(&f.query("notes_all")).contains(goal["id"].as_str().unwrap()));
    let first = f.ok(
        "home.query",
        json!({"view":"notes_general","as_of":"2026-10-12","limit":1}),
    );
    assert_eq!(first["matching_count"], 2);
    assert!(first["next_cursor"].is_string());
    invalid(
        &f,
        json!({"view":"notes_library","as_of":"2026-10-12","limit":1,"cursor":first["next_cursor"]}),
    );
}

#[test]
fn note_rows_expose_original_dates_without_replacing_local_timestamps() {
    let f = F::new();
    let note = f.create(
        "note",
        "Imported note with a creation date",
        json!({"source":{
            "provider":"notion",
            "collection":"Notes",
            "created_at":"2026-08-09T01:45:00Z"
        }}),
    );
    let page = f.query("notes_general");
    let row = &page["items"][0];
    assert_eq!(row["entity"]["created_at"], note["created_at"]);
    assert_eq!(row["entity"]["updated_at"], note["updated_at"]);
    assert_eq!(row["metadata"]["source_created_at"], "2026-08-09T01:45:00Z");
    assert!(row["metadata"]["source_updated_at"].is_null());
}

#[test]
fn daily_and_journal_are_distinct_and_diary_filters_before_pagination() {
    let f = F::new();
    let daily = f.create("note", "Daily", json!({"note_type":"daily"}));
    let journal = f.create("note", "Journal", json!({"note_type":"journal"}));
    let mut others = Vec::new();
    for kind in ["book", "recipe", "outlier_content", "creator_tips", "tools"] {
        others.push(f.create("note", kind, json!({"note_type":kind})));
    }
    let archived = f.create("note", "Archived Daily", json!({"note_type":"daily","source":{"provider":"notion","collection":"Notes","archived":true}}));
    let diary = f.query("notes_diary");
    assert_eq!(
        ids(&diary),
        BTreeSet::from([
            daily["id"].as_str().unwrap().into(),
            journal["id"].as_str().unwrap().into()
        ])
    );
    let general = ids(&f.query("notes_general"));
    for item in [&daily, &journal, &archived] {
        assert!(!general.contains(item["id"].as_str().unwrap()));
    }
    for item in &others {
        assert!(general.contains(item["id"].as_str().unwrap()));
    }
    assert_eq!(
        ids(&f.query("notes_journal")),
        BTreeSet::from([journal["id"].as_str().unwrap().into()])
    );
    assert_eq!(
        f.ok("entity.get", json!({"id":daily["id"]}))["payload"]["note_type"],
        "daily"
    );
    let first = f.ok(
        "home.query",
        json!({"view":"notes_diary","as_of":"2026-10-12","limit":1}),
    );
    assert_eq!(first["matching_count"], 2);
    assert!(first["next_cursor"].is_string());
    invalid(
        &f,
        json!({"view":"notes_journal","as_of":"2026-10-12","limit":1,"cursor":first["next_cursor"]}),
    );
}

#[test]
fn derived_inbox_and_unclassified_follow_saved_project_relations() {
    let f = F::new();
    let task = f.create("task", "Tarea suelta", json!({"inbox":false}));
    let done = f.create("task", "Completa", json!({"state":"done","inbox":true}));
    let note = f.create("note", "Nota suelta", json!({"inbox":false}));
    let note2 = f.create("note", "Otra nota", json!({"inbox":true}));
    let project = f.create("project", "Proyecto", json!({}));
    let tag = f.create("tag", "Tag", json!({"classification":"topic"}));
    let person = f.create("person", "Persona", json!({}));
    // La bandera heredada no decide pertenencia: sólo estado y relaciones.
    assert!(ids(&f.query("tasks_inbox")).contains(task["id"].as_str().unwrap()));
    assert!(!ids(&f.query("tasks_inbox")).contains(done["id"].as_str().unwrap()));
    assert!(ids(&f.query("tasks_unclassified")).contains(task["id"].as_str().unwrap()));
    assert!(ids(&f.query("notes_inbox")).contains(note["id"].as_str().unwrap()));
    assert!(ids(&f.query("notes_inbox")).contains(note2["id"].as_str().unwrap()));
    assert!(ids(&f.query("notes_unclassified")).contains(note["id"].as_str().unwrap()));
    let first = f.ok(
        "home.query",
        json!({"view":"notes_unclassified","as_of":"2026-10-12","limit":1}),
    );
    assert_eq!(first["matching_count"], 2);
    assert!(first["next_cursor"].is_string());
    invalid(
        &f,
        json!({"view":"notes_inbox","as_of":"2026-10-12","limit":1,"cursor":first["next_cursor"]}),
    );
    // Tag o People sacan de Unclassified de notas, no de Inbox.
    f.link(&note, &tag, "tag");
    f.link(&note2, &person, "person");
    assert!(!ids(&f.query("notes_unclassified")).contains(note["id"].as_str().unwrap()));
    assert!(!ids(&f.query("notes_unclassified")).contains(note2["id"].as_str().unwrap()));
    assert!(ids(&f.query("notes_inbox")).contains(note["id"].as_str().unwrap()));
    assert!(ids(&f.query("notes_inbox")).contains(note2["id"].as_str().unwrap()));
    // Project saca de Inbox de tareas y notas, con o sin bandera.
    f.link(&task, &project, "project");
    f.link(&note, &project, "project");
    assert!(!ids(&f.query("tasks_inbox")).contains(task["id"].as_str().unwrap()));
    assert!(!ids(&f.query("tasks_unclassified")).contains(task["id"].as_str().unwrap()));
    assert!(!ids(&f.query("notes_inbox")).contains(note["id"].as_str().unwrap()));
    // Un proyecto archivado sigue contando como vínculo existente.
    f.ok(
        "entity.archive",
        json!({"id":project["id"],"expected_revision":1}),
    );
    assert!(!ids(&f.query("tasks_inbox")).contains(task["id"].as_str().unwrap()));
    // Quitar la relación devuelve la tarea a Inbox sin tocar la bandera.
    let relation = f.ok("relation.list", json!({"entity_id":task["id"]}));
    let current = f.ok("entity.get", json!({"id":task["id"]}));
    f.ok(
        "relation.remove",
        json!({"id":relation["items"][0]["id"],"expected_revision":current["revision"]}),
    );
    assert!(ids(&f.query("tasks_inbox")).contains(task["id"].as_str().unwrap()));
    assert_eq!(
        f.ok("entity.get", json!({"id":task["id"]}))["payload"]["inbox"],
        false
    );
    // Un vínculo project con destino incompatible sigue siendo error de almacenamiento.
    f.db()
        .execute(
            "INSERT INTO relations (id,source_id,target_id,kind) VALUES (?1,?2,?3,'project')",
            params![
                uuid::Uuid::new_v4().to_string(),
                task["id"].as_str().unwrap(),
                tag["id"].as_str().unwrap()
            ],
        )
        .unwrap();
    assert!(!f.call("home.query", json!({"view":"tasks_inbox"})).ok);
}
