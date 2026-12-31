//! End-to-end tests: each test copies the committed fixture project
//! to a temp dir, runs the real `neurocode` binary on the copy, and
//! asserts on the generated graph / exports.

use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn copy_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let to = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &to)?;
        } else {
            fs::copy(entry.path(), &to)?;
        }
    }
    Ok(())
}

fn prepare(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir()
        .join(format!("neurocode-it-{tag}-{}-{nanos}", std::process::id()));
    let root = base.join("sample");
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample");
    copy_dir(&src, &root).unwrap();
    root
}

fn scan(root: &Path, args: &[&str]) -> (Value, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_neurocode"))
        .arg("scan")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "scan failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let graph: Value = serde_json::from_str(
        &fs::read_to_string(root.join(".neurocode/graph.json")).unwrap(),
    )
    .unwrap();
    (graph, stdout)
}

fn cleanup(root: &Path) {
    if let Some(parent) = root.parent() {
        let _ = fs::remove_dir_all(parent);
    }
}

fn node_ids(g: &Value) -> HashSet<String> {
    g["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["id"].as_str().unwrap().to_string())
        .collect()
}

fn file_count(g: &Value) -> usize {
    g["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|n| n["kind"] == "file")
        .count()
}

fn has_edge(g: &Value, src: &str, tgt: &str, kind: &str) -> bool {
    g["edges"].as_array().unwrap().iter().any(|e| {
        e["source"] == src && e["target"] == tgt && e["kind"] == kind
    })
}

#[test]
fn relative_imports_resolve() {
    let root = prepare("rel");
    let (g, _) = scan(&root, &["--force"]);
    // `from ..services import user_service`
    assert!(has_edge(&g, "pyrel/app/api/views.py", "pyrel/app/services.py", "imports"));
    // `from . import helpers` and `from .helpers import helper_fn`
    assert!(has_edge(
        &g,
        "pyrel/app/api/views.py",
        "pyrel/app/api/helpers.py",
        "imports"
    ));
    assert!(has_edge(
        &g,
        "pyrel/app/api/views.py::view_users",
        "pyrel/app/services.py::user_service",
        "calls"
    ));
    assert!(has_edge(
        &g,
        "pyrel/app/api/views.py::view_users",
        "pyrel/app/api/helpers.py::greet_helper",
        "calls"
    ));
    assert!(has_edge(
        &g,
        "pyrel/app/api/views.py::view_users",
        "pyrel/app/api/helpers.py::helper_fn",
        "calls"
    ));
    // `from ..utils import util_fn`
    assert!(has_edge(&g, "pyrel/app/api/deep.py", "pyrel/app/utils.py", "imports"));
    assert!(has_edge(
        &g,
        "pyrel/app/api/deep.py::deep_call",
        "pyrel/app/utils.py::util_fn",
        "calls"
    ));
    cleanup(&root);
}

#[test]
fn ambiguous_same_prefix_not_guessed() {
    let root = prepare("amb");
    let (g, stdout) = scan(&root, &["--force"]);
    // Two imported `Svc.dup` definitions match the caller prefix:
    // neither may be picked.
    assert!(!has_edge(&g, "amb/uses.py::Svc.go", "amb/mod_a.py::Svc.dup", "calls"));
    assert!(!has_edge(&g, "amb/uses.py::Svc.go", "amb/mod_b.py::Svc.dup", "calls"));
    // Positive control: the unique same-prefix candidate resolves.
    assert!(has_edge(
        &g,
        "amb/uses.py::Svc.go_audit",
        "amb/mod_a.py::Svc.audit_unique",
        "calls"
    ));
    assert!(stdout.contains("ambiguous: 1"), "stdout: {stdout}");
    cleanup(&root);
}

#[test]
fn generated_and_scaffold_files_excluded() {
    let root = prepare("junk");
    let (g, _) = scan(&root, &["--force"]);
    let ids = node_ids(&g);
    for ghost in ["ghost_dep", "ghost_settings", "ghost_wsgi", "ghost_migration"] {
        assert!(
            !ids.iter().any(|i| i.contains(ghost)),
            "ghost present: {ghost}"
        );
    }
    assert!(ids.contains("junk/dj/api/views2.py::real_dj_view"));
    cleanup(&root);
}

#[test]
fn cross_language_calls_and_cache() {
    let root = prepare("xlang");
    let (g, _) = scan(&root, &["--force"]);
    assert!(has_edge(&g, "web/app.ts", "web/util.ts", "imports"));
    assert!(has_edge(&g, "web/app.ts::start_web", "web/util.ts::fetch_title", "calls"));
    assert!(has_edge(
        &g,
        "web/util.ts::fetch_title",
        "web/util.ts::title_helper",
        "calls"
    ));
    assert!(has_edge(&g, "rs/src/main.rs", "rs/src/util.rs", "imports"));
    assert!(has_edge(
        &g,
        "rs/src/main.rs::main",
        "rs/src/util.rs::rs_helper",
        "calls"
    ));
    assert!(has_edge(
        &g,
        "rs/src/util.rs::rs_helper",
        "rs/src/util.rs::rs_other",
        "calls"
    ));
    // Second scan without --force must be all cache hits.
    let files = file_count(&g);
    let (_, stdout2) = scan(&root, &[]);
    assert!(
        stdout2.contains(&format!("{files} hit(s)")),
        "second scan stdout: {stdout2}"
    );
    cleanup(&root);
}

#[test]
fn llm_export_includes_signatures_docstrings_snippets() {
    let root = prepare("llm");
    let _ = scan(&root, &["--force"]);
    let graph_path = root.join(".neurocode/graph.json");

    let run_export = |args: &[&str]| -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_neurocode"))
            .arg("export-llm")
            .arg(&graph_path)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "export failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).to_string()
    };

    let full = run_export(&[]);
    assert!(full.contains("## Files"));
    assert!(full.contains("def user_service():"), "signature missing:\n{full}");
    assert!(
        full.contains("Fetch the current user service."),
        "docstring missing:\n{full}"
    );
    assert!(
        !full.contains("## Focused source"),
        "full export should not embed snippets"
    );

    let focused = run_export(&["--focus", "pyrel/app/api/views.py"]);
    assert!(
        focused.contains("## Focused source"),
        "focused export missing source section:\n{focused}"
    );
    assert!(
        focused.contains("user_service"),
        "focused export missing neighbour:\n{focused}"
    );
    assert!(
        focused.contains("```python"),
        "focused export missing fenced snippet:\n{focused}"
    );
    assert!(focused.contains("audit()"), "snippet body missing:\n{focused}");
    cleanup(&root);
}

#[test]
fn doctor_reports_resolution_breakdown() {
    let root = prepare("doctor");
    let out = Command::new(env!("CARGO_BIN_EXE_neurocode"))
        .arg("doctor")
        .arg(&root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "doctor failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(stdout.contains("NeuroCode doctor:"), "stdout: {stdout}");
    assert!(stdout.contains("ambiguous"), "stdout: {stdout}");
    assert!(stdout.contains("external/unknown"), "stdout: {stdout}");
    assert!(stdout.contains("python import edges:"), "stdout: {stdout}");
    cleanup(&root);
}

#[test]
fn resolution_precision_recall_on_fixture() {
    let root = prepare("pr");
    let (g, _) = scan(&root, &["--force"]);
    // Hand-labelled internal call edges for the fixture: every call
    // edge in the graph must be one of these (precision), and every
    // one of these must be present (recall).
    let expected: HashSet<(String, String)> = [
        ("pyrel/app/api/views.py::view_users", "pyrel/app/services.py::user_service"),
        ("pyrel/app/api/views.py::view_users", "pyrel/app/api/helpers.py::greet_helper"),
        ("pyrel/app/api/views.py::view_users", "pyrel/app/api/helpers.py::helper_fn"),
        ("pyrel/app/api/deep.py::deep_call", "pyrel/app/utils.py::util_fn"),
        ("pyrel/app/services.py::user_service", "pyrel/app/services.py::audit"),
        ("amb/uses.py::Svc.go_audit", "amb/mod_a.py::Svc.audit_unique"),
        ("web/app.ts::start_web", "web/util.ts::fetch_title"),
        ("web/util.ts::fetch_title", "web/util.ts::title_helper"),
        ("rs/src/main.rs::main", "rs/src/util.rs::rs_helper"),
        ("rs/src/util.rs::rs_helper", "rs/src/util.rs::rs_other"),
        ("rs/src/main.rs::local_entry", "rs/src/main.rs::main"),
    ]
    .into_iter()
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .collect();
    let actual: HashSet<(String, String)> = g["edges"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "calls")
        .map(|e| {
            (
                e["source"].as_str().unwrap().to_string(),
                e["target"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    let tp = expected.intersection(&actual).count();
    let fp: Vec<_> = actual.difference(&expected).collect();
    let missing: Vec<_> = expected.difference(&actual).collect();
    let precision = tp as f64 / actual.len() as f64;
    let recall = tp as f64 / expected.len() as f64;
    assert_eq!(precision, 1.0, "false positives: {fp:?}");
    assert_eq!(recall, 1.0, "false negatives: {missing:?}");
    cleanup(&root);
}
