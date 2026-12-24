//! Dispatch the check recipe without starting another build.

#![cfg(unix)]

use std::process::Command;

#[test]
fn check_runs_project_checks_or_validates_the_supplied_collection()
-> Result<(), Box<dyn std::error::Error>> {
    let justfile = include_str!("../../../Justfile");
    let (_, tail) = justfile
        .split_once("\ncheck *FILES:\n")
        .ok_or("missing collection check recipe")?;
    let (recipe, _) = tail.split_once("\n\n").ok_or("missing recipe end")?;
    let script = format!(
        r#"just() {{ printf 'just <%s>\n' "$@"; }}
cargo() {{ printf 'cargo <%s>\n' "$@"; return 7; }}
{recipe}"#
    );
    let run = |args: &[&str]| {
        Command::new("sh")
            .args(["-cu", &script, "check"])
            .args(args)
            .output()
    };
    let checks = run(&[])?;
    assert!(checks.status.success());
    assert_eq!(checks.stdout, b"just <lint>\njust <test>\n");

    let collection = run(&["maps and outlines/", "index.md"])?;
    assert_eq!(collection.status.code(), Some(7));
    let output = String::from_utf8(collection.stdout)?;
    assert!(output.ends_with("cargo <check>\ncargo <maps and outlines/>\ncargo <index.md>\n"));
    Ok(())
}
