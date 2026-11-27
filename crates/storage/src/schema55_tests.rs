//! Migration 55: a workspace's own default branch. A project of schema 54 has none after
//! the upgrade (main, else master, as before), and the column refuses an empty name.

use crate::{Store, company};
use aurelius_domain::ProjectId;
use rusqlite::Connection;

const ALPHA: &str = "00000000-0000-7000-8000-000000000551";

/// A schema 54 store with the project Alpha.
fn schema_54_database(dir: &std::path::Path) {
    drop(Store::open_until(dir, 54).unwrap());
    let conn = Connection::open(dir.join("data/aurelius.sqlite")).unwrap();
    assert!(conn.prepare("SELECT default_branch FROM projects").is_err(), "new in 55");
    let global: String = conn.query_row("SELECT id FROM scopes WHERE kind = 'global'", [], |r| r.get(0)).unwrap();
    conn.execute_batch(&format!(
        "INSERT INTO scopes(id, kind, parent_id, owner_id) VALUES ('pa', 'project', '{global}', '{ALPHA}');
         INSERT INTO projects(id, scope_id, name, status, version, created_at_ms, updated_at_ms) VALUES ('{ALPHA}', 'pa', 'Alpha', 'active', 1, 1, 1);"
    ))
    .unwrap();
}

fn alpha() -> ProjectId {
    ProjectId::parse(ALPHA).unwrap()
}

#[test]
fn a_schema_54_project_has_no_default_branch_and_gets_one_when_set() {
    let dir = tempfile::tempdir().unwrap();
    schema_54_database(dir.path());
    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.read(|c| company::project_default_branch(c, alpha())).unwrap(), None);
    let version = store.write(|tx| company::update_project(tx, alpha(), None, None, Some(Some("develop")))).unwrap();
    assert_eq!(version, 2);
    assert_eq!(store.read(|c| company::project_default_branch(c, alpha())).unwrap().as_deref(), Some("develop"));
    store.write(|tx| company::update_project(tx, alpha(), None, None, Some(None))).unwrap();
    assert_eq!(store.read(|c| company::project_default_branch(c, alpha())).unwrap(), None, "cleared: main again");
}

#[test]
fn the_column_refuses_an_empty_or_too_long_name() {
    let dir = tempfile::tempdir().unwrap();
    schema_54_database(dir.path());
    let store = Store::open(dir.path()).unwrap();
    for bad in [String::new(), "b".repeat(201)] {
        let refused = store.write(move |tx| Ok(tx.execute("UPDATE projects SET default_branch = ?2 WHERE id = ?1", rusqlite::params![ALPHA, bad])?));
        assert!(refused.is_err());
    }
}
