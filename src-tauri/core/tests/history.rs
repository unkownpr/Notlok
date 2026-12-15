use notlok_core::history::{History, Record};
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

/// A fresh directory per test, removed when the test ends.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("notlok-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn file(&self) -> PathBuf {
        self.0.join("history.json")
    }

    fn history(&self) -> History {
        History::new(self.file())
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn record(id: &str, created_ms: u64, transcript: &str) -> Record {
    Record {
        id: id.into(),
        created_ms,
        seconds: 12,
        model: "base".into(),
        language: "tr".into(),
        transcript: transcript.into(),
        report: String::new(),
    }
}

fn ids(history: &History) -> Vec<String> {
    history
        .list()
        .unwrap()
        .into_iter()
        .map(|record| record.id)
        .collect()
}

#[test]
fn a_missing_file_is_an_empty_history() {
    let dir = Dir::new("missing");
    assert_eq!(dir.history().list().unwrap(), []);
}

#[test]
fn records_survive_a_restart_newest_first() {
    let dir = Dir::new("restart");
    let mut history = dir.history();
    history.put(record("a", 1, "first")).unwrap();
    history.put(record("b", 2, "second")).unwrap();

    let reopened = dir.history();
    assert_eq!(ids(&reopened), ["b", "a"]);
    assert_eq!(reopened.get("a").unwrap(), Some(record("a", 1, "first")));
    assert_eq!(reopened.get("zzz").unwrap(), None);
}

#[test]
fn putting_an_existing_id_replaces_that_record_only() {
    let dir = Dir::new("replace");
    let mut history = dir.history();
    history.put(record("a", 1, "first")).unwrap();
    history.put(record("b", 2, "second")).unwrap();
    history.put(record("a", 1, "first, longer")).unwrap();

    assert_eq!(ids(&history), ["b", "a"]);
    assert_eq!(
        history.get("a").unwrap().unwrap().transcript,
        "first, longer"
    );
    assert_eq!(history.get("b").unwrap().unwrap().transcript, "second");
}

#[test]
fn a_report_is_stored_on_its_record() {
    let dir = Dir::new("report");
    let mut history = dir.history();
    history.put(record("a", 1, "first")).unwrap();
    history.put(record("b", 2, "second")).unwrap();
    history.set_report("a", "Summary").unwrap();

    assert_eq!(history.get("a").unwrap().unwrap().report, "Summary");
    assert_eq!(history.get("b").unwrap().unwrap().report, "");
    assert_eq!(
        history.set_report("zzz", "x").unwrap_err().kind(),
        ErrorKind::NotFound
    );
}

#[test]
fn removing_deletes_one_record_and_clearing_deletes_all() {
    let dir = Dir::new("remove");
    let mut history = dir.history();
    for (id, created) in [("a", 1), ("b", 2), ("c", 3)] {
        history.put(record(id, created, id)).unwrap();
    }
    history.remove("b").unwrap();
    assert_eq!(ids(&history), ["c", "a"]);
    history.remove("zzz").unwrap();
    assert_eq!(ids(&history), ["c", "a"]);
    history.clear().unwrap();
    assert_eq!(ids(&history), [] as [&str; 0]);
}

#[test]
fn an_unreadable_file_is_kept_aside_and_never_overwritten() {
    let dir = Dir::new("corrupt");
    fs::write(dir.file(), "[{\"id\": \"a\", \"transcript\": \"precious").unwrap();
    let mut history = dir.history();

    assert_eq!(history.list().unwrap(), []);
    history.put(record("b", 2, "new")).unwrap();

    assert_eq!(
        fs::read_to_string(dir.0.join("history.corrupt.json")).unwrap(),
        "[{\"id\": \"a\", \"transcript\": \"precious"
    );
    assert_eq!(ids(&history), ["b"]);
}

#[test]
fn importing_adds_only_unknown_ids_and_can_be_repeated() {
    let dir = Dir::new("import");
    let mut history = dir.history();
    history.put(record("b", 20, "kept as stored")).unwrap();
    let old = vec![
        record("a", 10, "old a"),
        record("b", 20, "old b"),
        record("c", 30, "old c"),
    ];

    assert_eq!(history.import(old.clone()).unwrap(), 2);
    assert_eq!(history.import(old).unwrap(), 0);
    assert_eq!(ids(&history), ["c", "b", "a"]);
    assert_eq!(
        history.get("b").unwrap().unwrap().transcript,
        "kept as stored"
    );
}

#[test]
fn imported_records_from_the_same_moment_keep_their_order() {
    let dir = Dir::new("same-moment");
    let mut history = dir.history();
    history.put(record("stored", 5, "already here")).unwrap();

    let old = vec![record("first", 5, "one"), record("second", 5, "two")];
    assert_eq!(history.import(old).unwrap(), 2);
    assert_eq!(ids(&history), ["stored", "first", "second"]);
}

#[test]
fn saving_leaves_one_complete_file() {
    let dir = Dir::new("atomic");
    let mut history = dir.history();
    history.put(record("a", 1, "first")).unwrap();

    let files: Vec<String> = fs::read_dir(&dir.0)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(files, ["history.json"]);
    assert_eq!(
        fs::read_to_string(dir.file()).unwrap(),
        r#"[{"id":"a","created_ms":1,"seconds":12,"model":"base","language":"tr","transcript":"first","report":""}]"#
    );
}

#[test]
fn a_record_without_a_report_field_still_loads() {
    let dir = Dir::new("noreport");
    fs::write(
        dir.file(),
        r#"[{"id":"a","created_ms":1,"seconds":12,"model":"base","language":"tr","transcript":"first"}]"#,
    )
    .unwrap();
    assert_eq!(dir.history().list().unwrap(), [record("a", 1, "first")]);
}
