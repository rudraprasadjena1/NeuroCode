# 🧠 NeuroCode

![Rust](https://img.shields.io/badge/Rust-1.85%2B-orange?logo=rust&logoColor=white)
![Tree-sitter](https://img.shields.io/badge/Tree--sitter-AST%20parsing-brightgreen)
![Cytoscape.js](https://img.shields.io/badge/Cytoscape.js-graph%20view-7aa2f7)
![Status](https://img.shields.io/badge/Status-Active%20Development-orange)
![CI](https://github.com/rudraprasadjena1/NeuroCode/actions/workflows/ci.yml/badge.svg)
![Inspired By](https://img.shields.io/badge/Inspired%20By-Obsidian-purple)
![Offline](https://img.shields.io/badge/100%25-Offline-black)
![License](https://img.shields.io/badge/License-MIT-green)

**NeuroCode turns a codebase into a living, Obsidian-style mind map** — folders, subfolders, files and functions as glowing nodes, with who-calls-whom and who-imports-whom as edges. It runs **completely offline** from a single fast Rust binary, and can also export a compact Markdown summary of the graph for any LLM.

Think of Obsidian's graph view, but for source code instead of notes: instead of reading files one by one and holding the structure in your head, you *see* the structure.

---

## 🎯 Why? The problem

Large codebases fail the same way large cities do: navigation becomes hard.

- **Finding your way is slow.** Jumping file-to-file with search and imports works, but you never see the whole shape of the system — especially split projects like a Next.js `frontend/` + Django `backend/`, where the story is "these two worlds, connected here".
- **Scanners drown you in junk.** Anything that walks a repo also walks `node_modules`, `.next` build output, Django `migrations/`, `staticfiles`, minified bundles and framework scaffold (`settings.py`/`wsgi.py` plumbing that merely *runs* the app). The real workflow code becomes a minority of what you see.
- **LLMs need structure, not file dumps.** Pasting a whole repo into an LLM wastes context and money. A graph neighbourhood ("this function, its callers, its callees, its file") is a far better prompt — but nothing generates it for you.
- **Cloud tools are not an option for private/legacy code.** Reverse-engineering, CTFs, security audits and proprietary codebases shouldn't be uploaded anywhere to be understood.

## 💡 How NeuroCode solves it

```mermaid
flowchart LR
    A["Scan<br/>gitignore-aware, junk excluded"] --> B{"Content-hash cache"}
    B --> C["Parse with tree-sitter<br/>Python · JS · TS/TSX · Rust"]
    C --> D["Resolve imports & calls<br/>same-file → imported → unique"]
    D --> E["graph.json"]
    E --> F["HTML mind map<br/>offline, single file"]
    E --> G["LLM Markdown export<br/>file or clipboard"]
```

1. **Scan** respectfully: `.gitignore` is honoured even outside git repos, and generated/vendor/scaffold folders are skipped by default (plus `--exclude-dir` for anything custom).
2. **Parse** with tree-sitter grammars — real ASTs, not regex — extracting function/class definitions, imports and call sites, in parallel across cores.
3. **Cache** by content hash: rescans only re-parse changed files (the test fixture's second scan was 11/11 cache hits in ~15 ms).
4. **Resolve** raw call names to actual function nodes and imports to actual files, producing a deterministic `graph.json`.
5. **Visualize** as an offline HTML mind map, and **export** structured Markdown for LLMs — no API key, no network, no server.

---

## ✨ Features

### The graph view (`--html`)
- **Grouped layout**: one big hexagon hub per top-level folder, joined by a long spine edge — `frontend` on its side, `backend` on its own
- **Nested boxes**: files live in transparent language-tinted boxes; functions are circles inside their file's box; depth ≥ 2 folders (`api/`, `lib/`, `pkg/`, `src/`) get dashed subfolder boxes, so `folder/folder/file` keeps its structure instead of flattening
- **Shape = kind, colour = language**:

  | Shape | Meaning |
  |---|---|
  | ⬡ Hexagon | Top-level folder hub |
  | ▭ dashed box | Subfolder |
  | ▭ solid box | File / module (filename under the box) |
  | ● Circle | Function (label underneath) |

  Colours: Python blue, JavaScript amber, TypeScript/TSX cyan, Rust pink. Edges: calls (blue, arrows), imports (purple), contains/group (faint, toggleable in the legend)
- **Smart highlight**: select a function → its box, the linked functions, and *their* boxes glow (with big arrowheads), while unrelated functions in the same boxes stay dimmed. Select a folder hub → the whole folder glows with edges hidden for a clean structural view
- **Info panel**: click any node for its path/line and clickable Defines / Calls-to / Called-by lists — plus **Copy info** and **Copy LLM context** buttons right in the panel heading
- **Exports in the page**: *Copy LLM summary* (whole graph) and *Download JSON* in the toolbar; search with Enter-to-cycle; Grouped/Force layout switch; edge-kind toggles in the legend
- **Fully self-contained**: Cytoscape.js is embedded in the binary — the generated `.html` (≈460 KB) opens in any browser with zero network requests

### Scanning & analysis
- Languages: **Python, JavaScript, TypeScript, TSX, Rust** (`.py`, `.js/.jsx/.mjs/.cjs`, `.ts/.mts/.cts`, `.tsx`, `.rs`)
- `.gitignore`-aware walk; junk excluded by default: `node_modules`, `.next`/`.nuxt`, `dist`/`build`/`out`, `target`, venvs & tool caches, `vendor`, Django `migrations/` + `staticfiles/`, `*.min.js`, `manage.py`, and Django's generated startproject package (`settings.py` + `wsgi.py`/`asgi.py` folder — plumbing, not workflow)
- `--exclude-dir NAME` (repeatable) for anything project-specific
- Parallel parsing (rayon) + content-hash cache in `.neurocode/cache.json`
- Call resolution: same-file → imported-file → globally-unique definition, never guessing between ambiguous candidates; Python relative imports (`from .services`, `..utils`, `from . import x`) resolve against the importing file's package. Every scan reports a resolution breakdown (same-file/imported/unique vs external/unknown/ambiguous), and `neurocode doctor` expands the unresolved side into subcategories (builtin/stdlib, Django/framework, React/TypeScript, dynamic dispatch, external-other) plus cache health. Resolved/unresolved counts are per call *site*; graph edges are unique (caller, callee) pairs, so resolved sites ≥ call edges

### LLM export (optional, offline)
- CLI: `--llm-md out.md` during scan, or `export-llm graph.json` afterwards
- `--focus NODE` limits the export to one node + its direct neighbours — the cheapest useful context you can paste into any LLM
- Focused exports include **source context**: per-function signatures and Python docstrings in full exports, plus bounded source snippets (first lines with line ranges, hard-capped) for the focused neighbourhood
- Also available from inside the HTML graph (Copy LLM summary / Copy LLM context). No API is ever called; you paste where you like

---

## 🚀 Quick start

**Prerequisite:** Rust 1.85+ (edition 2024) via [rustup](https://rustup.rs).

```bash
git clone https://github.com/<you>/NeuroCode.git
cd NeuroCode
cargo build              # debug binary:  ./target/debug/neurocode
cargo build --release    # optional, faster: ./target/release/neurocode
```

**Scan a project and open its mind map:**

```bash
neurocode scan /path/to/your/project --html
# then open ./output/graph.html in any browser — no server needed
```

**Other commands:**

```bash
neurocode scan <PATH> [--out FILE] [--output-dir DIR] [--html [FILE]] [--llm-md [FILE]] [--focus NODE] [--exclude-dir DIR]... [--force]
neurocode render <graph.json> [--out FILE] [--focus NODE]     # HTML from an existing graph
neurocode export-llm <graph.json> [--out FILE] [--focus NODE] # Markdown for an LLM (stdout if no --out)
neurocode doctor <PATH> [--force]                                  # analysis health report
neurocode --help
```

Examples:

```bash
# Full combo: graph JSON (in .neurocode/) + HTML mind map + LLM summary (in output/)
neurocode scan . --html --llm-md

# Just one function's neighbourhood, as LLM context
neurocode scan . --llm-md context.md --focus "views.py::user_list"

# Skip extra folders
neurocode scan . --exclude-dir legacy --exclude-dir "src/generated"

# Re-render an old graph.json without rescanning
neurocode render .neurocode/graph.json --out graph.html
```

**Output files:** the graph and its parse cache stay in the hidden `<PATH>/.neurocode/` folder (`graph.json`, `cache.json`) — add `.neurocode` to the scanned project's `.gitignore`. The CLI exports `--html` / `--llm-md` go to the visible `./output/` folder in the current directory instead (`graph.html`, `llm.md`; `--output-dir` to change; a bare filename or `./name` also lands there, a path with directories is used as given), and a root-level `output/` folder is skipped on subsequent scans of that directory. A scan prints a summary like:

```text
NeuroCode scan: /path/to/project
Files          : 5 (python: 2, tsx: 2, typescript: 1)
Functions      : 9
Edges          : 9 contains, 5 calls, 1 imports (unique pairs)
Resolved sites : 5 (same-file: 3, imported: 2, unique: 0)
Unresolved sites: 0 (external/unknown: 0, ambiguous: 0)
Cache          : 0 hit(s), 5 parsed
Elapsed        : 13 ms
```

Rescanning parses only changed files; `--force` re-parses everything.

**Graph JSON shape:**

```json
{
  "version": 1,
  "root": "/path/to/project",
  "nodes": [
    { "id": "backend/api/views.py", "kind": "file", "label": "views.py", "path": "backend/api/views.py", "language": "python" },
    { "id": "backend/api/views.py::user_list", "kind": "function", "label": "user_list", "path": "backend/api/views.py", "language": "python", "line": 4 }
  ],
  "edges": [
    { "source": "backend/api/views.py", "target": "backend/api/views.py::user_list", "kind": "contains" },
    { "source": "backend/api/views.py::user_list", "target": "backend/api/views.py::get_user", "kind": "calls" }
  ]
}
```

---

## 🧩 Architecture

```
NeuroCode/
├── Cargo.toml
├── assets/
│   └── cytoscape.min.js        vendored MIT library, embedded into the binary
└── src/
    ├── main.rs                 entry only: module map + dispatch
    ├── cli.rs                  arguments + scan / render / export-llm commands
    ├── scanner.rs              gitignore-aware walk, exclusions, hash cache, parallel parse
    ├── graph.rs                data model, import/call resolution, graph + focus building
    ├── llm.rs                  Markdown export for LLMs
    ├── view.rs                 standalone HTML mind-map generation (template + app script)
    └── languages/
        ├── mod.rs              Lang enum + shared Collector (scope stacks, call recording)
        ├── python/mod.rs       Python node kinds: defs, classes, imports, calls
        ├── javascript/mod.rs   JS/TS/TSX node kinds (same kinds, grammar swapped in mod.rs)
        └── rust/mod.rs         Rust node kinds: fns, impl/trait/mod scopes, use paths
```

| Module | Responsibility |
|---|---|
| `cli` | Flag parsing (`--out`, `--html`, `--llm-md`, `--focus`, `--exclude-dir`, `--force`), command dispatch, summaries |
| `scanner` | Filesystem walk (ripgrep's `ignore` crate), default junk exclusions, Django scaffold detection, FNV-1a content hash + cache, rayon-parallel parsing |
| `languages` | tree-sitter extraction per language; shared collector qualifies names (`Greeter.run`, `S::boot`) and attributes call sites to their enclosing function |
| `graph` | Symbol table, import→file resolution (Python dotted paths, JS relative paths, Rust `crate::` paths), name-based call resolution, deterministic graph output, `--focus` subsetting |
| `llm` | Renders a graph (or focused neighbourhood) as compact Markdown with an analysis prompt |
| `view` | Renders the graph as one self-contained HTML file: grouped/hub layout, subfolder compounding, shapes/colours, highlight rules, info panel with copy exports, search, legend |

**Design principles:** offline-first (no network anywhere at runtime), deterministic output (sorted nodes/edges — diff-friendly), honest resolution (ambiguous calls are reported unresolved, never guessed), and one static binary with the graph library embedded.

### Tech stack

![Rust](https://img.shields.io/badge/Rust-1.85%2B-orange?logo=rust&logoColor=white)
![Tree-sitter](https://img.shields.io/badge/Tree--sitter-AST%20parsing-brightgreen)
![Cytoscape.js](https://img.shields.io/badge/Cytoscape.js-graph%20view-7aa2f7)

| Layer | Technology |
|---|---|
| Core binary | Rust (edition 2024), single `neurocode` executable |
| Parsing | tree-sitter + grammars: python, javascript, typescript, rust |
| Filesystem walk | `ignore` crate (.gitignore semantics, as in ripgrep) |
| Parallelism | `rayon` work-stealing thread pool |
| Data | `serde` / `serde_json`; custom FNV-1a content hash for the parse cache |
| Visualization | Cytoscape.js (vendored in `assets/`, embedded via `include_str!`), vanilla JS/CSS — zero CDN at runtime |
| Export | Markdown generated in-process; clipboard/download handled by the page itself |

---

## ⚠️ Limitations (honest list)

- **Name-based resolution, not full semantic analysis.** Calls resolve by bare name with same-file → imported-file → globally-unique preference. Dynamic dispatch, reflection, `eval`, and truly ambiguous names (two unrelated `run()`s, no import linking them) stay unresolved — by design, rather than emitting wrong edges
- Chained/subscript calls (`foo()()`, `handlers[i]()`) and Rust macros are skipped in v0.1
- The HTML layout is a heuristic grouped/ring layout; on very large repos use `Force` layout, pan/zoom, search and `--focus` exports
- Generated HTML embeds Cytoscape.js, so each file is ~460 KB (still a single portable file)

## 🧪 Testing & CI

Integration tests live in `tests/integration.rs` against the committed fixture project in `tests/fixtures/sample/` (Python relative imports, ambiguous same-prefix calls, generated/scaffold exclusions, JS/TS + Rust cross-file calls, cache behaviour, source-aware LLM export). Each test copies the fixture to a temp dir and runs the real binary:

```bash
cargo test
```

CI (`.github/workflows/ci.yml`) runs `cargo test` plus a release build on Ubuntu and Windows for every push and pull request.

## 🗺️ Roadmap

- [ ] **VS Code extension** — spawn the binary, show the same mind map in a webview, click node → jump to file/line, clipboard LLM export from the editor
- [ ] Live watch mode: re-scan changed files as you edit
- [ ] More languages via tree-sitter (Go, Java, C/C++, C#)
- [ ] Release binaries + CI packaging
- [ ] Optional direct LLM explain action (bring-your-own API key; export stays the default)

## 📜 License

MIT License — see the repository LICENSE file. Cytoscape.js is MIT-licensed and vendored under `assets/`.

*Humans understand structures, not raw text. A graph turns code from something you read into something you navigate.*
