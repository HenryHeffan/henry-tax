//! Runs the program itself, from the top of the repository as people do.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn run(args: &[&str]) -> (Option<i32>, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_henry-tax-cli"))
        .args(args)
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .output()
        .unwrap();
    let text = [output.stdout, output.stderr].concat();
    (output.status.code(), String::from_utf8(text).unwrap())
}

fn case(id: &str, extra: &str) -> String {
    format!(
        r#"{{"format": 1, "id": "{id}", "year": 2025, "evidence": "official", "source": "S", {extra}
        "household": {{"returns": [], "people": []}},
        "expect": [{{"fact": "us.not_yet", "value": "1"}}]}}"#
    )
}

/// A folder of its own for each test, holding these files.
fn folder(name: &str, files: &[(&str, String)]) -> String {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("inner")).unwrap();
    for (file, text) in files {
        fs::write(folder.join(file), text).unwrap();
    }
    folder.to_str().unwrap().to_owned()
}

#[test]
fn a_failing_case_fails_and_a_pending_one_does_not() {
    let pending = case("a", r#""pending": true,"#);
    let waiting = folder(
        "waiting",
        &[
            ("inner/a.json", pending.clone()),
            ("notes.txt", String::new()),
        ],
    );
    let (code, text) = run(&["cases", &waiting]);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("there is no fact `us.not_yet`"), "{text}");
    assert!(text.ends_with("0 passed, 1 pending, 0 failed\n"), "{text}");

    let failing = folder("failing", &[("a.json", pending), ("b.json", case("b", ""))]);
    let (code, text) = run(&["cases", &failing]);
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("b.json: FAILED"), "{text}");
    assert!(text.ends_with("0 passed, 1 pending, 1 failed\n"), "{text}");
}

#[test]
fn a_case_that_cannot_run_is_never_a_pass() {
    let misnamed = folder("misnamed", &[("b.json", case("a", r#""pending": true,"#))]);
    let (code, text) = run(&["cases", &misnamed]);
    assert_eq!(code, Some(1));
    assert!(
        text.contains("the file name must be the case's `id`"),
        "{text}"
    );
    assert_eq!(run(&["cases", &folder("empty", &[])]).0, Some(1));
    assert_eq!(run(&["cases", "no/such/folder"]).0, Some(1));
}

#[test]
fn the_other_commands() {
    let (code, text) = run(&["schema", "2025"]);
    assert_eq!(code, Some(0));
    assert!(text.contains("A henry-tax return for 2025"));
    assert_eq!(run(&["schema", "1999"]).0, Some(1));
    assert_eq!(run(&["schema", "soon"]).0, Some(1));

    let files = folder("compare", &[("a.json", case("a", ""))]);
    let file = format!("{files}/a.json");
    assert_eq!(
        run(&["compare", "2024", &file]),
        (Some(0), "nothing differs\n".into())
    );
    assert_eq!(run(&["compare", "1999", &file]).0, Some(1));
    assert_eq!(run(&["compare", "2024", "no-such-file"]).0, Some(1));

    let (code, text) = run(&["lint"]);
    assert_eq!(code, Some(0));
    assert!(text.contains("Not checked until F10") && text.contains("No problems found."));
    assert_eq!(run(&[]).0, Some(2));
    assert_eq!(run(&["typo"]).0, Some(2));
}
