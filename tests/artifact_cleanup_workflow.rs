use std::{fs, path::Path};

#[test]
fn artifact_cleanup_respects_consumer_lifecycle() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let release = fs::read_to_string(root.join(".github/workflows/release.yml")).unwrap();
    assert_eq!(
        release.matches("actions/upload-artifact@").count(),
        release.matches("retention-days: 1").count(),
    );

    let cleanup = fs::read_to_string(root.join(".github/workflows/artifact-cleanup.yml")).unwrap();
    for contract in [
        "workflows: [Release, CD]",
        "types: [completed]",
        "workflow_run.conclusion == 'success'",
        "/actions/runs/${RUN_ID}/artifacts?per_page=100",
        "--jq '.artifacts[].id' >\"${ids_file}\"",
    ] {
        assert!(cleanup.contains(contract), "missing {contract}");
    }
    assert_eq!(cleanup.matches("ids_file=\"$(mktemp)\"").count(), 2);
    assert_eq!(
        cleanup.matches("trap 'rm -f \"${ids_file}\"' EXIT").count(),
        2
    );

    let stale = cleanup.split("  delete-stale-artifacts:").nth(1).unwrap();
    assert!(stale.contains("1 day ago"));
    assert!(stale.contains(".expired == false and .created_at < $cutoff"));
    assert!(stale.contains(".id' >\"${ids_file}\""));
    assert!(!stale.contains(".workflow_run.id"));
    assert!(!stale.contains("/actions/runs/${run_id}"));
}
