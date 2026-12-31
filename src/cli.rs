//! Command-line interface: argument parsing plus the `scan` and
//! `export-llm` commands. All real work lives in `scanner`, `graph`,
//! `languages` and `llm`; this module only wires them together.

use crate::graph::{build_graph, Graph};
use crate::languages::Lang;
use crate::llm::llm_markdown;
use crate::scanner::{self, WorkItem};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

const HELP: &str = "NeuroCode - offline code graph analyzer (Rust)

USAGE:
  neurocode scan <PATH> [--out FILE] [--output-dir DIR] [--html [FILE]] [--llm-md [FILE]] [--focus NODE] [--exclude-dir DIR]... [--force]
  neurocode render <graph.json> [--out FILE] [--focus NODE]
  neurocode export-llm <graph.json> [--out FILE] [--focus NODE]
  neurocode doctor <PATH> [--exclude-dir DIR]... [--force]

scan PATH scans a file or directory (respecting .gitignore), parses
Python / JavaScript / TypeScript / Rust, and writes graph.json plus
the parse cache into <PATH>/.neurocode/. The CLI exports --html
[FILE] and --llm-md [FILE] go to ./output/ in the current directory
instead (--output-dir to change; a bare FILE or ./FILE also lands there,
a path with directories is used as given): graph.html is a standalone offline
HTML graph (Obsidian-style; open it in any browser, no server
needed), llm.md is a Markdown summary you can paste into any LLM.
--focus NODE limits exports to one node (exact id or unique
substring) plus its direct neighbours.
--exclude-dir NAME skips extra folders by name (repeatable).
Generated folders (node_modules, .next, dist/build, migrations,
staticfiles, venvs, minified bundles) and Django's startproject
scaffold package (settings.py + wsgi/asgi) are always skipped.
";

struct Opts {
    positional: Vec<String>,
    out: Option<String>,
    output_dir: Option<String>,
    // Tri-state for optional-value flags: None = not requested,
    // Some(None) = requested with the default output file name,
    // Some(Some(path)) = explicit path.
    html: Option<Option<String>>,
    llm_md: Option<Option<String>>,
    focus: Option<String>,
    exclude_dirs: Vec<String>,
    force: bool,
}

fn parse_opts(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts {
        positional: Vec::new(),
        out: None,
        output_dir: None,
        html: None,
        llm_md: None,
        focus: None,
        exclude_dirs: Vec::new(),
        force: false,
    };
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let value = |i: &mut usize| -> Result<String, String> {
            *i += 1;
            args.get(*i)
                .cloned()
                .ok_or_else(|| format!("flag {a} needs a value"))
        };
        match a.as_str() {
            "--out" => o.out = Some(value(&mut i)?),
            "--output-dir" => o.output_dir = Some(value(&mut i)?),
            "--html" => o.html = Some(opt_value(args, &mut i)),
            "--llm-md" => o.llm_md = Some(opt_value(args, &mut i)),
            "--focus" => o.focus = Some(value(&mut i)?),
            "--exclude-dir" => o.exclude_dirs.push(value(&mut i)?),
            "--force" => o.force = true,
            _ if a.starts_with("--") => return Err(format!("unknown flag {a}")),
            _ => o.positional.push(a.clone()),
        }
        i += 1;
    }
    Ok(o)
}

/// Optional flag value: consume the next argument only when present
/// and not another flag.
fn opt_value(args: &[String], i: &mut usize) -> Option<String> {
    match args.get(*i + 1) {
        Some(next) if !next.starts_with("--") => {
            *i += 1;
            Some(next.clone())
        }
        _ => None,
    }
}

/// Resolve an optional-value export path: explicit paths containing a
/// directory are used as given; bare filenames land in the output
/// folder; no value means the default file name there.
fn resolve_output(explicit: &Option<String>, output_dir: &Path, default_name: &str) -> PathBuf {
    match explicit {
        None => output_dir.join(default_name),
        Some(p) => {
            let pb = PathBuf::from(p);
            // Bare filenames and ./name count as "no directory given"
            // and land in the output folder; real directories and
            // absolute paths are honored as given.
            let bare = match pb.parent() {
                None => true,
                Some(parent) => parent.as_os_str().is_empty() || parent == Path::new("."),
            };
            if bare {
                match pb.file_name() {
                    Some(name) => output_dir.join(name),
                    None => output_dir.join(default_name),
                }
            } else {
                pb
            }
        }
    }
}

fn display_root(p: &Path) -> String {
    let s = p.display().to_string();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

fn collect_works(
    root_abs: &Path,
    exclude_dirs: &[String],
) -> Result<(PathBuf, Vec<WorkItem>), String> {
    if root_abs.is_file() {
        let Some(lang) = Lang::from_path(root_abs) else {
            return Err(format!("unsupported file type: {}", root_abs.display()));
        };
        let base = root_abs.parent().unwrap_or(root_abs).to_path_buf();
        let rel = root_abs.file_name().unwrap().to_string_lossy().to_string();
        Ok((base, vec![WorkItem { rel, abs: root_abs.to_path_buf(), lang }]))
    } else {
        Ok((
            root_abs.to_path_buf(),
            scanner::collect_files(root_abs, exclude_dirs),
        ))
    }
}

fn lang_breakdown(langs: &BTreeMap<String, Lang>) -> String {
    let mut by_lang: BTreeMap<&str, usize> = BTreeMap::new();
    for l in langs.values() {
        *by_lang.entry(l.name()).or_default() += 1;
    }
    by_lang
        .iter()
        .map(|(k, v)| format!("{k}: {v}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn cmd_scan(args: &[String]) -> i32 {
    let opts = match parse_opts(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}\n\n{HELP}");
            return 2;
        }
    };
    if opts.focus.is_some() && opts.llm_md.is_none() && opts.html.is_none() {
        eprintln!("error: --focus only applies together with --llm-md and/or --html");
        return 2;
    }
    let root_in = opts.positional.first().cloned().unwrap_or_else(|| ".".to_string());
    let root_abs = match fs::canonicalize(&root_in) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: cannot access '{root_in}': {e}");
            return 1;
        }
    };
    let start = Instant::now();

    let (base, works) = match collect_works(&root_abs, &opts.exclude_dirs) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };

    // Graph + cache stay in the scanned project's hidden .neurocode
    // folder; CLI exports (HTML/LLM Markdown) go to ./output/ in the
    // current directory (or --output-dir when given).
    let output_dir = match &opts.output_dir {
        Some(d) => PathBuf::from(d),
        None => PathBuf::from("output"),
    };
    let outcome = scanner::scan_parsed(&base.join(".neurocode"), &works, opts.force);
    let files = outcome.files;
    let langs = outcome.langs;
    let hits = outcome.cache_hits;

    let (graph, mut stats) = build_graph(&display_root(&base), &files, &langs);
    stats.cache_hits = hits;
    stats.cache_misses = files.len() - hits;

    let out_path = match &opts.out {
        Some(p) => PathBuf::from(p),
        None => base.join(".neurocode").join("graph.json"),
    };
    let write_file = |path: &Path, content: &str| -> Result<(), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
            }
        }
        fs::write(path, content).map_err(|e| format!("cannot write {}: {e}", path.display()))
    };

    let graph_json = serde_json::to_string_pretty(&graph).unwrap_or_default();
    if let Err(e) = write_file(&out_path, &format!("{graph_json}\n")) {
        eprintln!("error: {e}");
        return 1;
    }

    let mut llm_note = String::new();
    if let Some(md_opt) = &opts.llm_md {
        let md_path = resolve_output(md_opt, &output_dir, "llm.md");
        match llm_markdown(&graph, Some(&files), opts.focus.as_deref()) {
            Ok(md) => {
                if let Err(e) = write_file(&md_path, &md) {
                    eprintln!("error: {e}");
                    return 1;
                }
                llm_note = format!("\nLLM markdown : {} ({})", display_root(&md_path), opts.focus.as_deref().map(|f| format!("focus: {f}")).unwrap_or_else(|| "full graph".into()));
            }
            Err(e) => {
                eprintln!("error: {e}");
                return 1;
            }
        }
    }

    let mut html_note = String::new();
    if let Some(html_opt) = &opts.html {
        let html_path = resolve_output(html_opt, &output_dir, "graph.html");
        match crate::view::render_html(&graph, opts.focus.as_deref()) {
            Ok(html) => {
                if let Err(e) = write_file(&html_path, &html) {
                    eprintln!("error: {e}");
                    return 1;
                }
                html_note = format!("\nHTML graph   : {}", display_root(&html_path));
            }
            Err(e) => {
                eprintln!("error: {e}");
                return 1;
            }
        }
    }

    let lang_str = lang_breakdown(&langs);

    println!("NeuroCode scan: {}", display_root(&base));
    println!("Files          : {} ({})", files.len(), lang_str);
    println!("Functions      : {}", stats.functions);
    println!("Edges          : {} contains, {} calls, {} imports (unique pairs)", stats.contains, stats.calls, stats.imports);
    println!("Resolved sites : {} (same-file: {}, imported: {}, unique: {})", stats.resolved_same_file + stats.resolved_imported + stats.resolved_unique, stats.resolved_same_file, stats.resolved_imported, stats.resolved_unique);
    println!("Unresolved sites: {} (external/unknown: {}, ambiguous: {})", stats.unresolved_calls, stats.unresolved_external, stats.unresolved_ambiguous);
    println!("Cache          : {} hit(s), {} parsed", stats.cache_hits, stats.cache_misses);
    println!("Elapsed        : {} ms", start.elapsed().as_millis());
    println!("Graph          : {}{}{}", display_root(&out_path), llm_note, html_note);
    0
}

fn cmd_doctor(args: &[String]) -> i32 {
    let opts = match parse_opts(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}\n\n{HELP}");
            return 2;
        }
    };
    let root_in = opts.positional.first().cloned().unwrap_or_else(|| ".".to_string());
    let root_abs = match fs::canonicalize(&root_in) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: cannot access '{root_in}': {e}");
            return 1;
        }
    };
    let (base, works) = match collect_works(&root_abs, &opts.exclude_dirs) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    let outcome = scanner::scan_parsed(&base.join(".neurocode"), &works, opts.force);
    let (graph, stats) = build_graph(&display_root(&base), &outcome.files, &outcome.langs);
    let py_import_edges = graph
        .edges
        .iter()
        .filter(|e| {
            e.kind == "imports"
                && (e.source.ends_with(".py") || e.source.ends_with(".pyw"))
        })
        .count();
    println!("NeuroCode doctor: {}", display_root(&base));
    println!("Files          : {} ({})", outcome.files.len(), lang_breakdown(&outcome.langs));
    println!("Functions      : {}", stats.functions);
    println!("Edges          : {} contains, {} calls, {} imports (unique pairs; python import edges: {})", stats.contains, stats.calls, stats.imports, py_import_edges);
    println!("Cache          : {} hit(s), {} parsed", outcome.cache_hits, outcome.files.len() - outcome.cache_hits);
    println!("Resolved sites : {} (same-file: {}, imported: {}, unique: {})", stats.resolved_same_file + stats.resolved_imported + stats.resolved_unique, stats.resolved_same_file, stats.resolved_imported, stats.resolved_unique);
    println!("Unresolved sites: {}", stats.unresolved_calls);
    println!("  ambiguous          : {}", stats.unresolved_ambiguous);
    println!("  external/unknown   : {}", stats.unresolved_external);
    println!("    builtin/stdlib   : {}", stats.unresolved_builtin);
    println!("    django/framework : {}", stats.unresolved_django);
    println!("    react/typescript : {}", stats.unresolved_react);
    println!("    dynamic-dispatch : {}", stats.unresolved_dynamic);
    println!("    external-other   : {}", stats.unresolved_external_other);
    0
}

fn cmd_export(args: &[String]) -> i32 {
    let opts = match parse_opts(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}\n\n{HELP}");
            return 2;
        }
    };
    let Some(graph_path) = opts.positional.first() else {
        eprintln!("error: export-llm needs a graph.json path\n\n{HELP}");
        return 2;
    };
    let text = match fs::read_to_string(graph_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: cannot read {graph_path}: {e}");
            return 1;
        }
    };
    let graph: Graph = match serde_json::from_str(&text) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("error: {graph_path} is not a NeuroCode graph.json: {e}");
            return 1;
        }
    };
    let md = match llm_markdown(&graph, None, opts.focus.as_deref()) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    match &opts.out {
        Some(p) => {
            let path = Path::new(p);
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    let _ = fs::create_dir_all(parent);
                }
            }
            match fs::write(path, &md) {
                Ok(()) => println!("Wrote {p}"),
                Err(e) => {
                    eprintln!("error: cannot write {p}: {e}");
                    return 1;
                }
            }
            0
        }
        None => {
            print!("{md}");
            0
        }
    }
}

fn cmd_render(args: &[String]) -> i32 {
    let opts = match parse_opts(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}\n\n{HELP}");
            return 2;
        }
    };
    let Some(graph_path) = opts.positional.first() else {
        eprintln!("error: render needs a graph.json path\n\n{HELP}");
        return 2;
    };
    let text = match fs::read_to_string(graph_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: cannot read {graph_path}: {e}");
            return 1;
        }
    };
    let graph: Graph = match serde_json::from_str(&text) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("error: {graph_path} is not a NeuroCode graph.json: {e}");
            return 1;
        }
    };
    let html = match crate::view::render_html(&graph, opts.focus.as_deref()) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    let out_path = match &opts.out {
        Some(p) => PathBuf::from(p),
        None => Path::new(graph_path).with_extension("html"),
    };
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }
    match fs::write(&out_path, &html) {
        Ok(()) => println!("Wrote {}", out_path.display()),
        Err(e) => {
            eprintln!("error: cannot write {}: {e}", out_path.display());
            return 1;
        }
    }
    0
}

pub(crate) fn run() -> i32 {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("--help") | Some("-h") | Some("help") => {
            print!("{HELP}");
            0
        }
        Some("scan") => cmd_scan(&args[1..]),
        Some("export-llm") => cmd_export(&args[1..]),
        Some("render") => cmd_render(&args[1..]),
        Some("doctor") => cmd_doctor(&args[1..]),
        Some(other) => {
            eprintln!("error: unknown command '{other}'\n\n{HELP}");
            2
        }
    }
}
