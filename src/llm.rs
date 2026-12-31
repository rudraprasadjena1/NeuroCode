//! Optional LLM export: renders a `Graph` as a compact Markdown
//! document meant to be pasted into an LLM. No network/API involved.

use crate::graph::{Graph, GraphEdge, GraphNode, ParsedFile};
use std::collections::BTreeMap;

pub(crate) fn llm_markdown(
    graph: &Graph,
    parsed: Option<&BTreeMap<String, ParsedFile>>,
    focus: Option<&str>,
) -> Result<String, String> {
    let (nodes, edges): (Vec<GraphNode>, Vec<GraphEdge>) = match focus {
        None => (graph.nodes.clone(), graph.edges.clone()),
        Some(f) => {
            let (nodes, edges, _) = crate::graph::focus_subset(graph, f)?;
            (nodes, edges)
        }
    };

    // Defines come from the full graph (looked up only for shown files),
    // so a focused export still lists everything the file defines.
    let mut defines: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for e in &graph.edges {
        if e.kind == "contains" {
            if let Some((_, q)) = e.target.split_once("::") {
                defines.entry(e.source.clone()).or_default().push(q.to_string());
            }
        }
    }

    let count = |kind: &str| edges.iter().filter(|e| e.kind == kind).count();
    let mut s = String::new();
    s.push_str("# NeuroCode — codebase graph export for LLM analysis\n\n");
    s.push_str(&format!("Root: `{}`\n\n", graph.root));
    if let Some(f) = focus {
        s.push_str(&format!(
            "Focus node: `{f}` (showing only it and its direct neighbours)\n\n"
        ));
    }
    s.push_str(&format!(
        "{} files, {} nodes, {} call edges, {} import edges.\n\n",
        nodes.iter().filter(|n| n.kind == "file").count(),
        nodes.len(),
        count("calls"),
        count("imports")
    ));

    s.push_str("## Files\n\n");
    for n in nodes.iter().filter(|n| n.kind == "file") {
        s.push_str(&format!("- `{}` ({})\n", n.path, n.language));
        if let Some(defs) = defines.get(&n.id) {
            if !defs.is_empty() {
                s.push_str(&format!("  defines: {}\n", defs.join(", ")));
            }
        }
        let mut sig_lines = String::new();
        for f in nodes.iter().filter(|m| m.kind == "function" && m.path == n.path) {
            if let Some(sig) = &f.signature {
                sig_lines.push_str(&format!("    - `{}`\n", sig));
            }
            if let Some(doc) = &f.docstring {
                sig_lines.push_str(&format!("      doc: {}\n", doc));
            }
        }
        if !sig_lines.is_empty() {
            s.push_str("  signatures:\n");
            s.push_str(&sig_lines);
        }
        if let Some(p) = parsed.and_then(|m| m.get(&n.path)) {
            if !p.imports.is_empty() {
                s.push_str(&format!("  imports: {}\n", p.imports.join(", ")));
            }
        }
    }

    if focus.is_some() {
        s.push_str("\n## Focused source\n\n");
        let mut any = false;
        for f in nodes.iter().filter(|m| m.kind == "function") {
            if let Some(snippet) = &f.snippet {
                any = true;
                let start = f.line.unwrap_or(0);
                let range = match f.end_line {
                    Some(end) if end > start => format!("{start}-{end}"),
                    _ => format!("{start}"),
                };
                s.push_str(&format!("### `{}` ({}:{})\n\n", f.id, f.path, range));
                if let Some(doc) = &f.docstring {
                    s.push_str(&format!("> {}\n\n", doc));
                }
                s.push_str(&format!("```{}\n{}\n```\n\n", f.language, snippet));
            }
        }
        if !any {
            s.push_str("(no source snippet captured for the focused nodes)\n\n");
        }
    }

    s.push_str("\n## Calls (caller -> callee)\n\n");
    let mut any = false;
    for e in edges.iter().filter(|e| e.kind == "calls") {
        s.push_str(&format!("- `{}` -> `{}`\n", e.source, e.target));
        any = true;
    }
    if !any {
        s.push_str("- (none resolved)\n");
    }

    s.push_str("\n## File imports\n\n");
    let mut any = false;
    for e in edges.iter().filter(|e| e.kind == "imports") {
        s.push_str(&format!("- `{}` -> `{}`\n", e.source, e.target));
        any = true;
    }
    if !any {
        s.push_str("- (none resolved)\n");
    }

    s.push_str(
        "\n## Task\n\n\
         Based only on the graph above (a map of files, functions, calls and imports \
         extracted offline from the source — call resolution is name-based, so a few \
         edges may be missing or ambiguous):\n\n\
         1. Explain what this codebase does and how its parts fit together.\n\
         2. Trace the main execution flow(s) through the call graph.\n\
         3. Flag likely problem spots: highly-coupled files, orphaned functions, \
         and import/call cycles.\n",
    );
    Ok(s)
}
