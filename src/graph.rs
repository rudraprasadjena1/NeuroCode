//! Data model and graph building.
//!
//! `ParsedFile` is what the language layer extracts per file (and what
//! the scanner caches). `build_graph` resolves raw imports to project
//! files and raw call names to function nodes, producing the final
//! `Graph` (file/function nodes; contains/calls/imports edges).

use crate::languages::Lang;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashSet};

// ------------------------------------------------------------------- model

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct FunctionDef {
    pub(crate) name: String,
    /// Class/impl/module-qualified name, e.g. "Animal.speak" or "Foo::bar".
    pub(crate) qualified: String,
    pub(crate) line: usize,
    pub(crate) end_line: usize,
    /// First line of the definition (bounded), for LLM context.
    pub(crate) signature: Option<String>,
    /// Python docstring when present (bounded).
    pub(crate) docstring: Option<String>,
    /// Bounded source snippet (first lines of the definition).
    pub(crate) snippet: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct CallSite {
    /// Qualified name of the enclosing function, None = file top level.
    pub(crate) caller: Option<String>,
    /// Raw callee text as written, e.g. "self.run", "a.b.c", "crate::f::g".
    pub(crate) callee: String,
    pub(crate) line: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct ParsedFile {
    pub(crate) language: String,
    pub(crate) functions: Vec<FunctionDef>,
    pub(crate) imports: Vec<String>,
    pub(crate) calls: Vec<CallSite>,
}

impl ParsedFile {
    pub(crate) fn empty(lang: Lang) -> Self {
        Self {
            language: lang.name().to_string(),
            functions: Vec::new(),
            imports: Vec::new(),
            calls: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct GraphNode {
    pub(crate) id: String,
    pub(crate) kind: String, // "file" | "function"
    pub(crate) label: String,
    pub(crate) path: String,
    pub(crate) language: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) end_line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) signature: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) docstring: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) snippet: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct GraphEdge {
    pub(crate) source: String,
    pub(crate) target: String,
    pub(crate) kind: String, // "contains" | "calls" | "imports"
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Graph {
    pub(crate) version: u32,
    pub(crate) root: String,
    pub(crate) nodes: Vec<GraphNode>,
    pub(crate) edges: Vec<GraphEdge>,
}

// ------------------------------------------------------------ import resolve

fn parent_dir(file: &str) -> &str {
    match file.rsplit_once('/') {
        Some((dir, _)) => dir,
        None => "",
    }
}

fn normalize_path(p: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for seg in p.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

fn join_rel(dir: &str, rel: &str) -> String {
    if dir.is_empty() {
        normalize_path(rel)
    } else {
        normalize_path(&format!("{dir}/{rel}"))
    }
}

const JS_EXTS: [&str; 9] = [".ts", ".tsx", ".js", ".jsx", ".mts", ".cts", ".mjs", ".cjs", ".d.ts"];

fn resolve_js_import(import: &str, caller_file: &str, known: &HashSet<String>) -> Option<String> {
    if !import.starts_with('.') {
        return None; // external package
    }
    let joined = join_rel(parent_dir(caller_file), import);
    if known.contains(&joined) {
        return Some(joined);
    }
    // `foo.js` often means `foo.ts` in TS projects: also try the stem.
    let stem = JS_EXTS
        .iter()
        .find_map(|ext| joined.strip_suffix(ext))
        .unwrap_or(&joined);
    for ext in JS_EXTS {
        let cand = format!("{stem}{ext}");
        if known.contains(&cand) {
            return Some(cand);
        }
    }
    for ext in JS_EXTS {
        let cand = format!("{joined}/index{ext}");
        if known.contains(&cand) {
            return Some(cand);
        }
    }
    None
}

fn resolve_import(
    import: &str,
    caller_file: &str,
    lang: Lang,
    known: &HashSet<String>,
) -> Option<String> {
    match lang {
        Lang::Python => {
            let p = import.replace('.', "/");
            let dir = parent_dir(caller_file);
            for cand in [
                format!("{p}.py"),
                format!("{p}/__init__.py"),
                join_rel(dir, &format!("{p}.py")),
                join_rel(dir, &format!("{p}/__init__.py")),
            ] {
                if known.contains(&cand) {
                    return Some(cand);
                }
            }
            None
        }
        Lang::JavaScript | Lang::TypeScript | Lang::Tsx => {
            resolve_js_import(import, caller_file, known)
        }
        Lang::Rust => {
            let rest = import.strip_prefix("crate::")?;
            // `crate::util::helper` may point into util.rs (function) or
            // util/helper.rs (nested module): try longest path first,
            // trimming one segment at a time. The crate root may also be
            // nested under the scan root, so try every ancestor folder
            // of the caller file as a base.
            let mut dirs: Vec<String> = Vec::new();
            let mut d = parent_dir(caller_file);
            loop {
                dirs.push(d.to_string());
                if d.is_empty() {
                    break;
                }
                d = parent_dir(d);
            }
            let segs: Vec<&str> = rest.split("::").collect();
            for end in (1..=segs.len()).rev() {
                let p = segs[..end].join("/");
                for dir in &dirs {
                    let bases: Vec<String> = if dir.is_empty() {
                        vec![String::new(), "src".to_string()]
                    } else {
                        vec![dir.clone(), format!("{dir}/src")]
                    };
                    for base in bases {
                        let cand = if base.is_empty() {
                            format!("{p}.rs")
                        } else {
                            format!("{base}/{p}.rs")
                        };
                        let cand_mod = if base.is_empty() {
                            format!("{p}/mod.rs")
                        } else {
                            format!("{base}/{p}/mod.rs")
                        };
                        if known.contains(&cand) {
                            return Some(cand);
                        }
                        if known.contains(&cand_mod) {
                            return Some(cand_mod);
                        }
                    }
                }
            }
            None
        }
    }
}

// ------------------------------------------------------------- graph building

fn bare_name(raw: &str) -> String {
    let s = raw.trim();
    s.rsplit(|c: char| c == '.' || c == ':')
        .next()
        .unwrap_or(s)
        .to_string()
}

fn qualified_prefix(q: &str) -> &str {
    let dot = q.rfind('.');
    let col = q.rfind("::");
    match (dot, col) {
        (Some(d), Some(c)) => &q[..d.max(c)],
        (Some(d), None) => &q[..d],
        (None, Some(c)) => &q[..c],
        (None, None) => "",
    }
}

struct Sym {
    file: String,
    qualified: String,
    id: String,
}

fn pick_candidate(cands: &[&Sym], caller_q: Option<&str>) -> Option<String> {
    if cands.len() == 1 {
        return Some(cands[0].id.clone());
    }
    if let Some(cq) = caller_q {
        let pref = qualified_prefix(cq);
        if !pref.is_empty() {
            let m: Vec<&&Sym> = cands
                .iter()
                .filter(|s| qualified_prefix(&s.qualified) == pref)
                .collect();
            // Only a unique same-prefix candidate is safe to pick;
            // duplicates (e.g. same-named classes in several files)
            // stay unresolved rather than guessing the first.
            if m.len() == 1 {
                return Some(m[0].id.clone());
            }
        }
    }
    None
}

/// Heuristic subcategory for a call with no definition in the scanned
/// project. Name-based only — intended for doctor reporting, not edges.
fn classify_external(callee: &str, bare: &str, lang: Lang) -> &'static str {
    const DJANGO_NAMES: &[&str] = &[
        "get_object_or_404", "get_list_or_404", "JsonResponse", "HttpResponse",
        "HttpResponseRedirect", "HttpResponseBadRequest", "HttpResponseNotFound",
        "PermissionDenied", "reverse", "reverse_lazy", "render", "redirect",
        "login_required", "permission_required", "user_passes_test", "csrf_exempt",
        "require_GET", "require_POST", "require_http_methods", "ValidationError",
        "APIView", "GenericAPIView", "ModelViewSet", "ReadOnlyModelViewSet",
        "ModelSerializer", "IsAuthenticated", "IsAdminUser", "AllowAny",
        "BasePermission", "get_queryset", "get_object", "get_serializer",
        "get_serializer_class", "get_permissions", "perform_create",
        "perform_update", "perform_destroy", "check_object_permissions",
        "handle_exception", "finalize_response", "initialize_request", "as_view",
    ];
    if DJANGO_NAMES.contains(&bare)
        || callee.contains(".objects")
        || callee.starts_with("serializers.")
        || callee.starts_with("status.")
    {
        return "django";
    }
    let is_web = matches!(lang, Lang::JavaScript | Lang::TypeScript | Lang::Tsx);
    let mut ch = bare.chars();
    let hook = ch.next() == Some('u')
        && ch.next() == Some('s')
        && ch.next() == Some('e')
        && ch.next().map(|c| c.is_ascii_uppercase()).unwrap_or(false);
    let web_global = matches!(
        bare,
        "fetch" | "setTimeout" | "setInterval" | "clearTimeout" | "clearInterval"
            | "requestAnimationFrame" | "cancelAnimationFrame"
    );
    let capitalized = bare
        .chars()
        .next()
        .map(|c| c.is_ascii_uppercase())
        .unwrap_or(false);
    if is_web && (hook || web_global || capitalized) {
        return "react";
    }
    const BUILTIN_NAMES: &[&str] = &[
        "print", "len", "str", "int", "float", "bool", "list", "dict", "set",
        "tuple", "frozenset", "range", "isinstance", "issubclass", "type", "super",
        "object", "enumerate", "zip", "map", "filter", "min", "max", "sum", "abs",
        "round", "open", "getattr", "setattr", "hasattr", "delattr", "callable",
        "repr", "id", "hash", "sorted", "reversed", "any", "all", "iter", "next",
        "property", "staticmethod", "classmethod", "vars", "dir", "bytes",
        "bytearray", "complex", "divmod", "format", "input", "ord", "chr", "hex",
        "oct", "bin", "pow", "ValueError", "TypeError", "KeyError", "IndexError",
        "RuntimeError", "AttributeError", "ImportError", "Exception", "OSError",
        "parseInt", "parseFloat", "isNaN", "isFinite", "encodeURIComponent",
        "decodeURIComponent", "encodeURI", "decodeURI", "String", "Number",
        "Boolean", "Array", "Object", "Promise", "Error", "Symbol", "BigInt",
    ];
    if BUILTIN_NAMES.contains(&bare) {
        return "builtin";
    }
    if callee.contains('.') || callee.contains("::") {
        return "dynamic";
    }
    "other"
}

pub(crate) struct Stats {
    pub(crate) functions: usize,
    pub(crate) contains: usize,
    pub(crate) calls: usize,
    pub(crate) imports: usize,
    pub(crate) unresolved_calls: usize,
    pub(crate) resolved_same_file: usize,
    pub(crate) resolved_imported: usize,
    pub(crate) resolved_unique: usize,
    pub(crate) unresolved_external: usize,
    pub(crate) unresolved_ambiguous: usize,
    pub(crate) unresolved_builtin: usize,
    pub(crate) unresolved_django: usize,
    pub(crate) unresolved_react: usize,
    pub(crate) unresolved_dynamic: usize,
    pub(crate) unresolved_external_other: usize,
    pub(crate) cache_hits: usize,
    pub(crate) cache_misses: usize,
}

pub(crate) fn build_graph(
    root_display: &str,
    files: &BTreeMap<String, ParsedFile>,
    langs: &BTreeMap<String, Lang>,
) -> (Graph, Stats) {
    let known: HashSet<String> = files.keys().cloned().collect();

    let mut nodes: BTreeMap<String, GraphNode> = BTreeMap::new();
    for (file, lang) in langs {
        nodes.insert(
            file.clone(),
            GraphNode {
                id: file.clone(),
                kind: "file".to_string(),
                label: file.rsplit('/').next().unwrap_or(file).to_string(),
                path: file.clone(),
                language: lang.name().to_string(),
                line: None,
                end_line: None,
                signature: None,
                docstring: None,
                snippet: None,
            },
        );
    }

    let mut table: BTreeMap<String, Vec<Sym>> = BTreeMap::new();
    let mut fn_count = 0usize;
    for (file, parsed) in files {
        for f in &parsed.functions {
            let id = format!("{file}::{}", f.qualified);
            nodes.entry(id.clone()).or_insert(GraphNode {
                id: id.clone(),
                kind: "function".to_string(),
                label: f.name.clone(),
                path: file.clone(),
                language: langs[file].name().to_string(),
                line: Some(f.line),
                end_line: Some(f.end_line),
                signature: f.signature.clone(),
                docstring: f.docstring.clone(),
                snippet: f.snippet.clone(),
            });
            table.entry(bare_name(&f.qualified)).or_default().push(Sym {
                file: file.clone(),
                qualified: f.qualified.clone(),
                id,
            });
            fn_count += 1;
        }
    }
    for syms in table.values_mut() {
        syms.sort_by(|a, b| a.id.cmp(&b.id));
    }

    // Resolve each file's imports to project files (for edges + call lookup).
    let mut resolved_imports: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (file, parsed) in files {
        let mut set = BTreeSet::new();
        for imp in &parsed.imports {
            if let Some(t) = resolve_import(imp, file, langs[file], &known) {
                if t != *file {
                    set.insert(t);
                }
            }
        }
        resolved_imports.insert(file.clone(), set);
    }

    let mut edges: BTreeSet<(String, String, String)> = BTreeSet::new();
    for (file, parsed) in files {
        for f in &parsed.functions {
            edges.insert((
                file.clone(),
                format!("{file}::{}", f.qualified),
                "contains".to_string(),
            ));
        }
    }
    for (file, targets) in &resolved_imports {
        for t in targets {
            edges.insert((file.clone(), t.clone(), "imports".to_string()));
        }
    }

    let mut resolved_same_file = 0usize;
    let mut resolved_imported = 0usize;
    let mut resolved_unique = 0usize;
    let mut unresolved_external = 0usize;
    let mut unresolved_ambiguous = 0usize;
    let mut unresolved_builtin = 0usize;
    let mut unresolved_django = 0usize;
    let mut unresolved_react = 0usize;
    let mut unresolved_dynamic = 0usize;
    let mut unresolved_external_other = 0usize;
    for (file, parsed) in files {
        for call in &parsed.calls {
            let caller_node = match &call.caller {
                Some(q) => format!("{file}::{q}"),
                None => file.clone(),
            };
            let bare = bare_name(&call.callee);
            let mut target: Option<String> = None;
            let mut how: Option<&str> = None;
            if let Some(cands) = table.get(&bare) {
                let as_refs: Vec<&Sym> = cands.iter().collect();
                let same_file: Vec<&Sym> = as_refs
                    .iter()
                    .copied()
                    .filter(|s| s.file == *file)
                    .collect();
                if !same_file.is_empty() {
                    // Same-file definition wins; ambiguous multi-defs in the
                    // same file stay unresolved unless the class prefix matches.
                    target = pick_candidate(&same_file, call.caller.as_deref());
                    if target.is_some() {
                        how = Some("same-file");
                    }
                } else {
                    let imported: Vec<&Sym> = match resolved_imports.get(file) {
                        Some(imp_files) => as_refs
                            .iter()
                            .copied()
                            .filter(|s| imp_files.contains(&s.file))
                            .collect(),
                        None => Vec::new(),
                    };
                    if !imported.is_empty() {
                        target = pick_candidate(&imported, call.caller.as_deref());
                        if target.is_some() {
                            how = Some("imported");
                        }
                    } else if as_refs.len() == 1 {
                        target = Some(as_refs[0].id.clone());
                        how = Some("unique");
                    }
                }
            }
            match target {
                Some(t) => {
                    edges.insert((caller_node, t, "calls".to_string()));
                    match how {
                        Some("same-file") => resolved_same_file += 1,
                        Some("imported") => resolved_imported += 1,
                        _ => resolved_unique += 1,
                    }
                }
                None => match table.get(&bare) {
                    Some(c) if !c.is_empty() => unresolved_ambiguous += 1,
                    _ => {
                        unresolved_external += 1;
                        match classify_external(&call.callee, &bare, langs[file]) {
                            "builtin" => unresolved_builtin += 1,
                            "django" => unresolved_django += 1,
                            "react" => unresolved_react += 1,
                            "dynamic" => unresolved_dynamic += 1,
                            _ => unresolved_external_other += 1,
                        }
                    }
                },
            }
        }
    }

    let stats = Stats {
        functions: fn_count,
        contains: edges.iter().filter(|e| e.2 == "contains").count(),
        calls: edges.iter().filter(|e| e.2 == "calls").count(),
        imports: edges.iter().filter(|e| e.2 == "imports").count(),
        unresolved_calls: unresolved_external + unresolved_ambiguous,
        resolved_same_file,
        resolved_imported,
        resolved_unique,
        unresolved_external,
        unresolved_ambiguous,
        unresolved_builtin,
        unresolved_django,
        unresolved_react,
        unresolved_dynamic,
        unresolved_external_other,
        cache_hits: 0,
        cache_misses: 0,
    };

    let graph = Graph {
        version: 1,
        root: root_display.to_string(),
        nodes: nodes.into_values().collect(),
        edges: edges
            .into_iter()
            .map(|(source, target, kind)| GraphEdge { source, target, kind })
            .collect(),
    };
    (graph, stats)
}

/// Subset of a graph around one node (exact id or unique substring):
/// the matched node plus its direct neighbours. Returns the subset
/// nodes/edges and the matched node's id. Shared by the LLM and HTML
/// exports so `--focus` behaves identically in both.
pub(crate) fn focus_subset(
    graph: &Graph,
    focus: &str,
) -> Result<(Vec<GraphNode>, Vec<GraphEdge>, String), String> {
    // An exact id match always wins over substring matches (a file id
    // is a prefix of its functions' ids, so substring-only matching
    // would make files unfocusable).
    let exact: Vec<&GraphNode> = graph
        .nodes
        .iter()
        .filter(|n| n.id == focus)
        .collect();
    let nid = if exact.len() == 1 {
        exact[0].id.clone()
    } else {
        let matches: Vec<&GraphNode> = graph
            .nodes
            .iter()
            .filter(|n| n.id.contains(focus))
            .collect();
        match matches.len() {
            0 => return Err(format!("--focus '{focus}' matched no node")),
            1 => matches[0].id.clone(),
            _ => {
                let ids: Vec<&str> =
                    matches.iter().take(10).map(|n| n.id.as_str()).collect();
                return Err(format!(
                    "--focus '{focus}' is ambiguous ({} matches): {}",
                    matches.len(),
                    ids.join(", ")
                ));
            }
        }
    };
    let mut keep: HashSet<String> = HashSet::new();
    keep.insert(nid.clone());
    for e in &graph.edges {
        if e.source == nid || e.target == nid {
            keep.insert(e.source.clone());
            keep.insert(e.target.clone());
        }
    }
    // Containment expansion: when a file is focused, its functions'
    // call neighbours belong to the neighbourhood too (2-hop via the
    // contains edges), not just the functions themselves. Function
    // focus stays strict 1-hop.
    let focus_is_file = graph
        .nodes
        .iter()
        .find(|n| n.id == nid)
        .map(|n| n.kind == "file")
        .unwrap_or(false);
    if focus_is_file {
        let contained: Vec<String> = graph
            .edges
            .iter()
            .filter(|e| e.kind == "contains" && keep.contains(&e.source))
            .map(|e| e.target.clone())
            .collect();
        for fid in contained {
            for e in &graph.edges {
                if e.source == fid || e.target == fid {
                    keep.insert(e.source.clone());
                    keep.insert(e.target.clone());
                }
            }
        }
    }
    Ok((
        graph.nodes.iter().filter(|n| keep.contains(&n.id)).cloned().collect(),
        graph
            .edges
            .iter()
            .filter(|e| keep.contains(&e.source) && keep.contains(&e.target))
            .cloned()
            .collect(),
        nid,
    ))
}
