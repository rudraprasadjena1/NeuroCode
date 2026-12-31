// NeuroCode — offline code graph analyzer.
//
// Pipeline: walk files (.gitignore-aware) -> hash cache -> parse with
// tree-sitter -> build file/function graph (contains / calls / imports)
// -> write graph.json, optionally a Markdown export meant to be pasted
// into an LLM. No network access anywhere.
//
// Module map:
//   cli        argument parsing + scan/export-llm commands (entry point)
//   scanner    filesystem walk, content-hash cache, parallel parsing
//   languages  per-language tree-sitter extraction (python/, javascript/, rust/)
//   graph      data model, import/call resolution, graph building
//   llm        optional Markdown export for LLM analysis
//   view       optional standalone HTML graph view (bundled Cytoscape.js)

mod cli;
mod graph;
mod languages;
mod llm;
mod scanner;
mod view;

use std::process::ExitCode;

fn main() -> ExitCode {
    ExitCode::from(cli::run() as u8)
}
