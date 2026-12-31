//! HTML graph view: renders a `Graph` as one self-contained,
//! offline HTML file (Obsidian-style force graph you can open in any
//! browser). Cytoscape.js (MIT) is vendored in `assets/` and embedded
//! into the binary, so the generated page makes no network requests.

use crate::graph::{focus_subset, Graph};

const CYTOSCAPE_JS: &str = include_str!("../assets/cytoscape.min.js");

pub(crate) fn render_html(graph: &Graph, focus: Option<&str>) -> Result<String, String> {
    let (nodes, edges, focus_id) = match focus {
        None => (graph.nodes.clone(), graph.edges.clone(), None),
        Some(f) => {
            let (nodes, edges, id) = focus_subset(graph, f)?;
            (nodes, edges, Some(id))
        }
    };
    let view = Graph {
        version: graph.version,
        root: graph.root.clone(),
        nodes,
        edges,
    };
    // Escape `</` so graph text can never break out of the script tag.
    let json = serde_json::to_string(&view)
        .unwrap_or_else(|_| "null".to_string())
        .replace("</", "<\\/");
    let focus_json =
        serde_json::to_string(&focus_id).unwrap_or_else(|_| "null".to_string());
    Ok(format!(
        "{HEAD}{cyto}{MID}{json};\nconst FOCUS_ID = {focus_json};\n{TAIL}",
        HEAD = HTML_HEAD,
        cyto = CYTOSCAPE_JS,
        MID = HTML_MID,
        TAIL = HTML_TAIL,
    ))
}

const HTML_HEAD: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>NeuroCode Graph</title>
<style>
*{box-sizing:border-box}
html,body{margin:0;height:100%;background:#11131a;color:#c0caf5;font-family:ui-sans-system,system-ui,"Segoe UI",Roboto,sans-serif;overflow:hidden}
#cy{position:fixed;inset:0}
.panel{position:fixed;background:rgba(20,22,32,.92);border:1px solid #2a2f45;border-radius:10px;padding:10px 12px;z-index:10}
#title{top:12px;left:12px;max-width:46vw}
#title h1{font-size:15px;margin:0 0 2px;font-weight:600}
#title .sub{font-size:12px;color:#8b93b8;word-break:break-all}
#toolbar{top:12px;right:12px;display:flex;gap:6px;align-items:center;flex-wrap:wrap;justify-content:flex-end;max-width:60vw}
button{background:#1d2133;color:#c0caf5;border:1px solid #39406b;border-radius:8px;padding:6px 10px;cursor:pointer;font-size:12px}
button:hover{background:#262b45}
input[type=search]{background:#151824;color:#c0caf5;border:1px solid #39406b;border-radius:8px;padding:6px 8px;font-size:12px;width:180px}
#legend{left:12px;bottom:12px;font-size:12px;line-height:1.8}
#legend .dot{display:inline-block;width:9px;height:9px;border-radius:50%;margin-right:5px}
#legend label{margin-right:10px;cursor:pointer;white-space:nowrap}
#info{right:12px;bottom:12px;width:340px;max-width:calc(100vw - 24px);font-size:12.5px;line-height:1.55;display:none;max-height:55vh;overflow:auto}
#info h2{font-size:14px;margin:0 0 4px;word-break:break-all}
#info .row{color:#8b93b8;word-break:break-all}
#info ul{margin:3px 0 8px;padding-left:16px}
#info a{color:#7aa2f7;cursor:pointer;text-decoration:none;word-break:break-all}
#info a:hover{text-decoration:underline}
#hint{position:fixed;bottom:10px;left:50%;transform:translateX(-50%);font-size:11.5px;color:#626b94;z-index:5;pointer-events:none;white-space:nowrap}
@media (max-width:760px){#info{left:12px;right:12px;width:auto}#hint{display:none}#title{max-width:40vw}}
</style>
</head>
<body>
<div id="cy"></div>
<div class="panel" id="title"><h1 id="gtitle">NeuroCode</h1><div class="sub" id="gsub"></div></div>
<div class="panel" id="toolbar">
<input id="search" type="search" placeholder="Search node... (Enter = next)" />
<button id="b-search" type="button">Find</button>
<button id="b-fit" type="button">Fit</button>
<button id="b-grouped" type="button">Grouped</button>
<button id="b-force" type="button">Force</button>
<button id="b-reset" type="button">Reset</button>
<button id="b-copy-llm-all" type="button">Copy LLM summary</button>
<button id="b-export-json" type="button">Download JSON</button>
</div>
<div class="panel" id="legend"></div>
<div class="panel" id="info"></div>
<div id="hint">drag = pan · wheel = zoom · hover = highlight neighbours · click node = details</div>
<script>
"##;

const HTML_MID: &str = r##"
</script>
<script>
"use strict";
const GRAPH = "##;

const HTML_TAIL: &str = r###"(function () {
  var LANG_COLORS = { python: "#7aa2f7", javascript: "#e0af68", typescript: "#7dcfff", tsx: "#7dcfff", rust: "#f7768e" };
  var EDGE_COLORS = { contains: "#39406b", calls: "#7aa2f7", imports: "#bb9af7", group: "#4a5178", "group-link": "#9aa7ff" };

  function esc(s) {
    return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c];
    });
  }

  var deg = {};
  GRAPH.edges.forEach(function (e) {
    deg[e.source] = (deg[e.source] || 0) + 1;
    deg[e.target] = (deg[e.target] || 0) + 1;
  });

  function nodeSize(n) {
    var d = Math.min(deg[n.id] || 0, 20);
    return 10 + d * 1.5;
  }
  function fileW(label) {
    return Math.min(190, Math.max(76, (label || "").length * 8 + 28));
  }

  // Grouped layout: one big hub per top-level folder, its files in a
  // ring around the hub and functions around their file. Hubs sit on a
  // horizontal spine joined by long links, so e.g. frontend stays on
  // its side and backend on its own.
  function groupOf(path) { var i = path.indexOf("/"); return i === -1 ? "(root)" : path.slice(0, i); }
  var groups = {};
  GRAPH.nodes.forEach(function (n) {
    var g = groupOf(n.path);
    if (!groups[g]) groups[g] = { files: [], fnsByFile: {} };
    if (n.kind === "file") { groups[g].files.push(n); }
    else {
      if (!groups[g].fnsByFile[n.path]) groups[g].fnsByFile[n.path] = [];
      groups[g].fnsByFile[n.path].push(n);
    }
  });
  // Intermediate folders (depth >= 2, e.g. backend/api/) become nested
  // compound boxes so deep files don't flatten into the top-level ring.
  var folderIds = {};
  GRAPH.nodes.filter(function (n) { return n.kind === "file"; }).forEach(function (n) {
    var parts = n.path.split("/");
    var pref = "";
    for (var pi = 1; pi < parts.length - 1; pi++) {
      pref = pref ? pref + "/" + parts[pi] : parts[0] + "/" + parts[pi];
      folderIds[pref] = 1;
    }
  });
  function folderOf(path) {
    var parts = path.split("/");
    return parts.length < 3 ? undefined : "__folder__:" + parts.slice(0, -1).join("/");
  }
  function folderParent(pref) {
    var parentPref = pref.slice(0, pref.lastIndexOf("/"));
    return parentPref.split("/").length >= 2 ? "__folder__:" + parentPref : undefined;
  }
  var groupNames = Object.keys(groups).sort();
  var groupPos = {};
  var cursor = 0;
  groupNames.forEach(function (g) {
    var grp = groups[g];
    var fnCount = 0;
    Object.keys(grp.fnsByFile).forEach(function (k) { fnCount += grp.fnsByFile[k].length; });
    var count = grp.files.length + fnCount;
    // Widest estimated file box (label or function grid) in the group,
    // so the ring radius keeps neighbouring boxes from overlapping.
    var maxW = 0;
    var sumW = 0;
    grp.files.forEach(function (f) {
      var nf = (grp.fnsByFile[f.path] || []).length;
      var cols0 = Math.max(1, Math.ceil(Math.sqrt(nf)));
      var ew = Math.max(fileW(f.label), cols0 * 50 + 80);
      f._estW = ew;
      sumW += ew + 40;
      if (ew > maxW) maxW = ew;
    });
    var R = 140 + Math.sqrt(Math.max(count, 1)) * 48;
    if (grp.files.length > 1) {
      var needR = sumW / (2 * Math.PI * 0.847);
      if (needR > R) R = needR;
    }
    var slack = Math.max(170, maxW * 0.75);
    var cx = cursor + (R + slack);
    cursor += 2 * (R + slack);
    grp.files.sort(function (a, b) { return a.path < b.path ? -1 : (a.path > b.path ? 1 : 0); });
    // Ring units: a depth-2 subfolder is one unit, a top-level file is
    // its own unit. Units take ring sectors in path order and files
    // inside a unit stay clustered around their sector, so subfolder
    // boxes stay compact instead of stretching across the group.
    var units = [];
    var unitByKey = {};
    grp.files.forEach(function (f) {
      var parts = f.path.split("/");
      var key = parts.length >= 3 ? parts[0] + "/" + parts[1] : f.id;
      if (!unitByKey[key]) { unitByKey[key] = { files: [] }; units.push(unitByKey[key]); }
      unitByKey[key].files.push(f);
    });
    units.forEach(function (unit, ui) {
      var centerAng = units.length === 1 ? -Math.PI / 2 : (ui / units.length) * Math.PI * 2 - Math.PI / 2;
      unit.files.forEach(function (f, j) {
        var ang = centerAng + (j - (unit.files.length - 1) / 2) * ((f._estW || maxW) + 40) / Math.max(R, 1);
        var fx = cx + Math.cos(ang) * R;
        var fy = Math.sin(ang) * R * 0.66;
        groupPos[f.id] = { x: fx, y: fy };
      var fns = (grp.fnsByFile[f.path] || []).slice().sort(function (a, b) { return a.id < b.id ? -1 : (a.id > b.id ? 1 : 0); });
      // Functions sit in a grid inside their file box (the file node is
      // a Cytoscape compound parent; see elements below).
      var cols = Math.max(1, Math.ceil(Math.sqrt(fns.length)));
      var rows = Math.max(1, Math.ceil(fns.length / cols));
      fns.forEach(function (fn, j) {
        var col = j % cols;
        var row = Math.floor(j / cols);
        groupPos[fn.id] = {
          x: fx + (col - (cols - 1) / 2) * 50,
          y: fy + (row - (rows - 1) / 2) * 44
        };
      });
      });
    });
    groupPos["__group__:" + g] = { x: cx, y: 0 };
  });
  Object.keys(groupPos).forEach(function (id) { groupPos[id].x -= cursor / 2; });
  Object.keys(folderIds).forEach(function (pref) {
    var sx = 0, sy = 0, sc = 0;
    GRAPH.nodes.forEach(function (n) {
      if (n.kind === "file" && groupPos[n.id] && n.path.indexOf(pref + "/") === 0) { sx += groupPos[n.id].x; sy += groupPos[n.id].y; sc++; }
    });
    if (sc) groupPos["__folder__:" + pref] = { x: sx / sc, y: sy / sc };
  });
  var extraEdges = [];
  var gid = 0;
  groupNames.forEach(function (g) {
    groups[g].files.forEach(function (f) {
      extraEdges.push({ data: { id: "g" + (gid++), source: "__group__:" + g, target: f.id, kind: "group" } });
    });
  });
  for (var gi = 0; gi + 1 < groupNames.length; gi++) {
    extraEdges.push({ data: { id: "g" + (gid++), source: "__group__:" + groupNames[gi], target: "__group__:" + groupNames[gi + 1], kind: "group-link" } });
  }

  var cy = cytoscape({
    container: document.getElementById("cy"),
    elements: {
      nodes: GRAPH.nodes.map(function (n) {
        return { data: { id: n.id, label: n.label, kind: n.kind, path: n.path, language: n.language, line: n.line || 0, parent: n.kind === "function" ? n.path : (n.kind === "file" ? folderOf(n.path) : undefined), size: nodeSize(n), w: n.kind === "file" ? fileW(n.label) : 0, h: n.kind === "file" ? 34 : 0, color: LANG_COLORS[n.language] || "#9ece6a" }, position: groupPos[n.id] || { x: 0, y: 0 } };
      }).concat(groupNames.map(function (g) {
        return { data: { id: "__group__:" + g, label: g === "(root)" ? "root" : g, kind: "group", path: g, language: "", line: 0, size: 58, color: "#e8ecff" }, position: groupPos["__group__:" + g] };
      })).concat(Object.keys(folderIds).sort().map(function (pref) {
        return { data: { id: "__folder__:" + pref, label: pref.slice(pref.lastIndexOf("/") + 1), kind: "folder", path: pref, language: "", line: 0, parent: folderParent(pref), size: 40, color: "#9aa7ff" }, position: groupPos["__folder__:" + pref] || { x: 0, y: 0 } };
      })),
      edges: GRAPH.edges.filter(function (e) { return e.kind !== "contains"; }).map(function (e, i) {
        return { data: { id: "e" + i, source: e.source, target: e.target, kind: e.kind } };
      }).concat(extraEdges)
    },
    style: [
      { selector: "node", style: { "shape": "ellipse", "background-color": "data(color)", "label": "data(label)", "font-size": 11, "color": "#dbe4ff", "text-valign": "bottom", "text-halign": "center", "text-margin-y": 3, "width": "data(size)", "height": "data(size)" } },
      { selector: "edge", style: { "width": 1.2, "line-color": EDGE_COLORS.contains, "opacity": 0.18, "curve-style": "bezier" } },
      { selector: 'edge[kind="calls"]', style: { "width": 1.6, "line-color": EDGE_COLORS.calls, "opacity": 0.85, "target-arrow-shape": "triangle", "target-arrow-color": EDGE_COLORS.calls, "arrow-scale": 0.6 } },
      { selector: 'edge[kind="imports"]', style: { "width": 1.6, "line-color": EDGE_COLORS.imports, "opacity": 0.85, "target-arrow-shape": "diamond", "target-arrow-color": EDGE_COLORS.imports, "arrow-scale": 0.6 } },
      { selector: 'node[kind="file"]', style: { "shape": "round-rectangle", "background-opacity": 0.07, "min-width": "data(w)", "min-height": "data(h)", "text-valign": "bottom", "text-halign": "center", "text-margin-y": 6, "font-size": 12, "font-weight": "bold", "color": "#dbe4ff", "border-width": 1.5, "border-opacity": 0.8, "z-index": 10 } },
      { selector: 'node[kind="function"]', style: { "z-index": 20 } },
      { selector: 'node[kind="group"]', style: { "shape": "hexagon", "font-size": 15, "font-weight": "bold", "border-width": 3, "border-color": "#11131a" } },
      { selector: 'edge[kind="group"]', style: { "width": 1, "line-color": "#4a5178", "opacity": 0.45, "line-style": "dashed", "curve-style": "bezier" } },
      { selector: 'edge[kind="group-link"]', style: { "width": 3.5, "line-color": "#9aa7ff", "opacity": 0.9, "curve-style": "bezier" } },
      { selector: 'node[kind="folder"]', style: { "shape": "round-rectangle", "background-opacity": 0.04, "border-width": 1.5, "border-style": "dashed", "border-color": "#5a6390", "border-opacity": 0.9, "text-valign": "top", "text-halign": "left", "text-margin-x": 8, "text-margin-y": 6, "font-size": 11, "font-weight": "bold", "color": "#9aa7ff", "padding": "18px", "z-index": 5 } },
      { selector: ".hl", style: { "border-width": 3, "border-color": "#ffffff" } },
      { selector: "edge.hl", style: { "width": 3, "opacity": 1 } },
      { selector: 'edge[kind="calls"].hl', style: { "arrow-scale": 1.8 } },
      { selector: 'edge[kind="imports"].hl', style: { "arrow-scale": 1.8 } },
      { selector: ".dim", style: { "opacity": 0.07 } },
      { selector: ":selected", style: { "overlay-opacity": 0, "border-width": 3, "border-color": "#ffffff" } }
    ],
    layout: { name: "preset", fit: true, padding: 60, positions: function (node) { return groupPos[node.id()] || { x: 0, y: 0 }; } }
  });

  function clearHl() { cy.elements().removeClass("hl").removeClass("dim"); applyEdgeVisibility(); }
  function applyEdgeVisibility() {
    document.querySelectorAll("#legend input[data-edge]").forEach(function (cb) {
      var kinds = cb.getAttribute("data-edge") === "groups" ? ["group", "group-link"] : [cb.getAttribute("data-edge")];
      kinds.forEach(function (kind) {
        cy.edges('edge[kind="' + kind + '"]').style("display", cb.checked ? "element" : "none");
      });
    });
  }
  function highlight(node) {
    clearHl();
    var hood = node.closedNeighborhood();
    // Compound boxes are linked by nesting, not edges. Glow rules:
    // the selected node's own box, plus the box of every linked
    // function, get the highlight outline — but unrelated functions
    // inside those boxes stay dimmed. Selecting a box itself glows
    // everything inside it.
    if (node.parent().length) hood = hood.union(node.parent());
    hood = hood.union(node.children()).union(node.descendants());
    if (node.data("kind") === "group") {
      var gname = node.id().slice(10);
      var folderFiles = cy.nodes().filter(function (n) {
        return n.data("kind") === "file" && groupOf(n.data("path")) === gname;
      });
      hood = hood.union(folderFiles);
      folderFiles.forEach(function (f) { hood = hood.union(f.children()); });
      folderFiles.forEach(function (f) {
        var p = f.parent();
        while (p.length) { hood = hood.union(p); p = p.first().parent(); }
      });
      hood = hood.difference(cy.nodes().filter(function (n) {
        return n.data("kind") === "group" && n.id() !== node.id();
      }));
    }
    var boxes = [];
    hood.nodes().forEach(function (n) {
      var p = n.parent();
      while (p.length) { boxes.push(p); p = p.first().parent(); }
    });
    boxes.forEach(function (b) { hood = hood.union(b); });
    cy.elements().difference(hood).addClass("dim");
    hood.removeClass("dim").addClass("hl");
    if (node.data("kind") === "group") cy.edges().style("display", "none");
  }

  function graphMarkdown(focusId) {
    var nodes = GRAPH.nodes;
    var edges = GRAPH.edges;
    if (focusId && focusId.indexOf("__group__:") === 0) {
      var g = focusId.slice(10);
      var keepG = {};
      nodes = nodes.filter(function (n) { if (groupOf(n.path) === g) { keepG[n.id] = 1; return true; } return false; });
      edges = edges.filter(function (e) { return keepG[e.source] && keepG[e.target]; });
    } else if (focusId && focusId.indexOf("__folder__:") === 0) {
      var pref = focusId.slice(10) + "/";
      var keepF = {};
      nodes = nodes.filter(function (n) { if (n.path.indexOf(pref) === 0) { keepF[n.id] = 1; return true; } return false; });
      edges = edges.filter(function (e) { return keepF[e.source] && keepF[e.target]; });
    } else if (focusId) {
      var keep = {};
      keep[focusId] = 1;
      edges.forEach(function (e) { if (e.source === focusId || e.target === focusId) { keep[e.source] = 1; keep[e.target] = 1; } });
      var focusNode = null;
      GRAPH.nodes.forEach(function (n) { if (n.id === focusId) focusNode = n; });
      if (focusNode && focusNode.kind === "file") {
        var contained = [];
        edges.forEach(function (e) { if (e.kind === "contains" && keep[e.source]) contained.push(e.target); });
        contained.forEach(function (fid) {
          edges.forEach(function (e) { if (e.source === fid || e.target === fid) { keep[e.source] = 1; keep[e.target] = 1; } });
        });
      }
      nodes = nodes.filter(function (n) { return keep[n.id]; });
      edges = edges.filter(function (e) { return keep[e.source] && keep[e.target]; });
    }
    var defines = {};
    GRAPH.edges.forEach(function (e) {
      if (e.kind === "contains") {
        var q = e.target.slice(e.target.indexOf("::") + 2);
        if (!defines[e.source]) defines[e.source] = [];
        defines[e.source].push(q);
      }
    });
    var s = "# NeuroCode — codebase graph export for LLM analysis\n\n";
    s += "Root: `" + GRAPH.root + "`\n\n";
    var fileCount = nodes.filter(function (n) { return n.kind === "file"; }).length;
    var callEdges = edges.filter(function (e) { return e.kind === "calls"; });
    var importEdges = edges.filter(function (e) { return e.kind === "imports"; });
    s += fileCount + " files, " + nodes.length + " nodes, " + callEdges.length + " call edges, " + importEdges.length + " import edges.\n\n";
    s += "## Files\n\n";
    nodes.filter(function (n) { return n.kind === "file"; }).forEach(function (n) {
      s += "- `" + n.path + "` (" + n.language + ")\n";
      if (defines[n.id] && defines[n.id].length) s += "  defines: " + defines[n.id].join(", ") + "\n";
      var sigLines = "";
      nodes.filter(function (m) { return m.kind === "function" && m.path === n.path; }).forEach(function (f) {
        if (f.signature) sigLines += "    - `" + f.signature + "`\n";
        if (f.docstring) sigLines += "      doc: " + f.docstring + "\n";
      });
      if (sigLines) s += "  signatures:\n" + sigLines;
    });
    if (focusId) {
      s += "\n## Focused source\n\n";
      var anySnippet = false;
      nodes.filter(function (m) { return m.kind === "function" && m.snippet; }).forEach(function (f) {
        anySnippet = true;
        var range = f.end_line && f.line && f.end_line > f.line ? f.line + "-" + f.end_line : String(f.line || 0);
        s += "#" + "## `" + f.id + "` (" + f.path + ":" + range + ")\n\n";
        if (f.docstring) s += "> " + f.docstring + "\n\n";
        s += "```" + f.language + "\n" + f.snippet + "\n```\n\n";
      });
      if (!anySnippet) s += "(no source snippet captured for the focused nodes)\n\n";
    }
    s += "\n## Calls (caller -> callee)\n\n";
    if (callEdges.length) { callEdges.forEach(function (e) { s += "- `" + e.source + "` -> `" + e.target + "`\n"; }); } else { s += "- (none resolved)\n"; }
    s += "\n## File imports\n\n";
    if (importEdges.length) { importEdges.forEach(function (e) { s += "- `" + e.source + "` -> `" + e.target + "`\n"; }); } else { s += "- (none resolved)\n"; }
    s += "\n## Task\n\nBased only on the graph above (a map of files, functions, calls and imports extracted offline from the source — call resolution is name-based, so a few edges may be missing or ambiguous):\n\n1. Explain what this codebase does and how its parts fit together.\n2. Trace the main execution flow(s) through the call graph.\n3. Flag likely problem spots: highly-coupled files, orphaned functions, and import/call cycles.\n";
    return s;
  }
  function copyText(text, btn) {
    function done() {
      if (!btn) return;
      var old = btn.textContent;
      btn.textContent = "Copied ✓";
      setTimeout(function () { btn.textContent = old; }, 1500);
    }
    function fallback() {
      var ta = document.createElement("textarea");
      ta.value = text;
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      try { document.execCommand("copy"); } catch (e) {}
      document.body.removeChild(ta);
      done();
    }
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done, fallback);
    } else { fallback(); }
  }

  var info = document.getElementById("info");
  function uniq(a) { return Array.from(new Set(a)); }
  function relList(title, ids) {
    if (!ids.length) return "";
    var h = "<div><b>" + esc(title) + "</b><ul>";
    ids.forEach(function (id) {
      var label = id;
      for (var i = 0; i < GRAPH.nodes.length; i++) {
        if (GRAPH.nodes[i].id === id) { label = GRAPH.nodes[i].label; break; }
      }
      if (label === id && id.indexOf("__group__:") === 0) label = id.slice(10);
      if (label === id && id.indexOf("__folder__:") === 0) label = id.slice(id.lastIndexOf("/") + 1);
      h += '<li><a data-node="' + esc(id) + '">' + esc(label) + '</a> <span class="row">' + esc(id) + "</span></li>";
    });
    return h + "</ul></div>";
  }
  function showInfo(node) {
    var d = node.data();
    var outE = node.outgoers("edge");
    var inE = node.incomers("edge");
    function targets(kind) {
      return uniq(outE.filter(function (e) { return e.data("kind") === kind; }).map(function (e) { return e.target().id(); }));
    }
    function sources(kind) {
      return uniq(inE.filter(function (e) { return e.data("kind") === kind; }).map(function (e) { return e.source().id(); }));
    }
    var definesList = uniq(node.children().map(function (c) { return c.id(); }));
    var partOfList = node.parent().length ? [node.parent().id()] : [];
    var folderList = targets("group");
    var hubList = sources("group");
    var callsToList = uniq(targets("calls").concat(targets("imports")));
    var calledByList = uniq(sources("calls").concat(sources("imports")));
    var h = '<div style="display:flex;justify-content:space-between;align-items:flex-start;gap:8px;margin-bottom:4px"><h2 style="margin:0">' + esc(d.label) + '</h2><div style="display:flex;gap:6px;flex-shrink:0"><button type="button" id="b-copy-info">Copy info</button><button type="button" id="b-copy-llm">Copy LLM context</button></div></div>';
    h += '<div class="row">' + esc(d.kind) + " · " + esc(d.language || "") + (d.line ? " · line " + d.line : "") + "</div>";
    h += '<div class="row">' + esc(d.path) + "</div>";
    h += '<div class="row">' + esc(d.id) + "</div>";
    h += relList("Defines", definesList);
    h += relList("Part of", partOfList);
    h += relList("In this folder", folderList);
    h += relList("Folder", hubList);
    h += relList("Calls / imports to", callsToList);
    h += relList("Called / imported by", calledByList);
    info.innerHTML = h;
    info.style.display = "block";
    info.querySelectorAll("a[data-node]").forEach(function (a) {
      a.addEventListener("click", function () { selectNode(a.getAttribute("data-node")); });
    });
    var infoText = d.label + " (" + d.kind + (d.language ? ", " + d.language : "") + (d.line ? ", line " + d.line : "") + ")\n"
      + "path: " + d.path + "\nid: " + d.id + "\n"
      + (definesList.length ? "Defines: " + definesList.join(", ") + "\n" : "")
      + (partOfList.length ? "Part of: " + partOfList.join(", ") + "\n" : "")
      + (folderList.length ? "In this folder: " + folderList.join(", ") + "\n" : "")
      + (hubList.length ? "Folder: " + hubList.join(", ") + "\n" : "")
      + (callsToList.length ? "Calls/imports to: " + callsToList.join(", ") + "\n" : "")
      + (calledByList.length ? "Called/imported by: " + calledByList.join(", ") + "\n" : "");
    var bInfo = info.querySelector("#b-copy-info");
    if (bInfo) bInfo.addEventListener("click", function () { copyText(infoText, bInfo); });
    var bLlm = info.querySelector("#b-copy-llm");
    if (bLlm) bLlm.addEventListener("click", function () { copyText(graphMarkdown(d.id), bLlm); });
  }
  function hideInfo() { info.style.display = "none"; }
  function selectNode(id) {
    var t = cy.getElementById(id);
    if (!t || !t.length) return;
    cy.elements().unselect();
    t.select();
    cy.center(t);
    highlight(t);
    showInfo(t);
  }

  cy.on("mouseover", "node", function (e) { highlight(e.target); document.getElementById("cy").style.cursor = "pointer"; });
  cy.on("mouseout", "node", function () { clearHl(); document.getElementById("cy").style.cursor = ""; });
  cy.on("tap", function (e) { if (e.target === cy) { clearHl(); hideInfo(); } });
  cy.on("tap", "node", function (e) { selectNode(e.target.id()); });

  var fileCount = GRAPH.nodes.filter(function (n) { return n.kind === "file"; }).length;
  document.getElementById("gtitle").textContent = "NeuroCode graph";
  document.getElementById("gsub").textContent = GRAPH.root + " — " + fileCount + " files · " + GRAPH.nodes.length + " nodes · " + (GRAPH.edges.filter(function (e) { return e.kind !== "contains"; }).length + extraEdges.length) + " edges";
  var legend = document.getElementById("legend");
  var lh = "";
  Object.keys(LANG_COLORS).forEach(function (l) {
    lh += '<span class="dot" style="background:' + LANG_COLORS[l] + '"></span>' + esc(l) + " ";
  });
  lh += "<br>";
  lh += '<span style="font-size:15px">▭</span> file/module box &nbsp; <span style="font-size:13px">●</span> function &nbsp; <span style="font-size:14px">⬡</span> folder &nbsp; <span style="border:1px dashed #8b93b8;padding:0 5px;font-size:11px">subfolder</span><br>';
  ["calls", "imports", "groups"].forEach(function (k) {
    lh += '<label><input type="checkbox" data-edge="' + k + '" checked> <span class="dot" style="background:' + EDGE_COLORS[k === "groups" ? "group-link" : k] + '"></span>' + k + "</label>";
  });
  legend.innerHTML = lh;
  legend.querySelectorAll("input[data-edge]").forEach(function (cb) {
    cb.addEventListener("change", function () { applyEdgeVisibility(); });
  });

  document.getElementById("b-fit").addEventListener("click", function () { cy.fit(undefined, 60); });
  document.getElementById("b-grouped").addEventListener("click", function () {
    clearHl(); hideInfo();
    cy.layout({ name: "preset", fit: true, padding: 60, animate: true, positions: function (node) { return groupPos[node.id()] || { x: 0, y: 0 }; } }).run();
  });
  document.getElementById("b-force").addEventListener("click", function () {
    clearHl(); hideInfo();
    cy.layout({ name: "cose", animate: true, fit: true, padding: 60, nodeDimensionsIncludeLabels: true, idealEdgeLength: 110 }).run();
  });
  document.getElementById("b-reset").addEventListener("click", function () {
    clearHl(); hideInfo(); cy.elements().unselect(); cy.fit(undefined, 60);
  });
  document.getElementById("b-copy-llm-all").addEventListener("click", function () {
    copyText(graphMarkdown(null), this);
  });
  document.getElementById("b-export-json").addEventListener("click", function () {
    var blob = new Blob([JSON.stringify(GRAPH, null, 2)], { type: "application/json" });
    var a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = "neurocode-graph.json";
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    setTimeout(function () { URL.revokeObjectURL(a.href); }, 1000);
  });

  var searchEl = document.getElementById("search");
  var lastQ = "";
  var hitIdx = -1;
  function doSearch() {
    var q = searchEl.value.trim().toLowerCase();
    if (!q) return;
    var hits = cy.nodes().filter(function (n) {
      var d = n.data();
      return d.id.toLowerCase().indexOf(q) !== -1 || (d.label || "").toLowerCase().indexOf(q) !== -1;
    }).toArray();
    if (!hits.length) return;
    if (q !== lastQ) { hitIdx = 0; } else { hitIdx = (hitIdx + 1) % hits.length; }
    lastQ = q;
    var t = hits[hitIdx];
    selectNode(t.id());
    cy.zoom({ level: Math.max(cy.zoom(), 1.1), renderedPosition: t.renderedPosition() });
  }
  document.getElementById("b-search").addEventListener("click", doSearch);
  searchEl.addEventListener("keydown", function (e) { if (e.key === "Enter") doSearch(); });
  searchEl.addEventListener("input", function () { lastQ = ""; hitIdx = -1; });

  if (FOCUS_ID) {
    cy.ready(function () {
      var t = cy.getElementById(FOCUS_ID);
      if (t && t.length) {
        selectNode(FOCUS_ID);
        cy.zoom({ level: Math.max(cy.zoom(), 1.2), renderedPosition: t.renderedPosition() });
      }
    });
  }
})();
</script>
</body>
</html>
"###;
