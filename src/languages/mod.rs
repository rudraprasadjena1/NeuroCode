//! Language support: shared tree-sitter traversal infrastructure.
//!
//! Each supported language lives in its own submodule folder:
//!   python/      Python definitions, imports, calls
//!   javascript/  JavaScript / TypeScript / TSX (identical node kinds;
//!                only the grammar differs, see `Lang::language`)
//!   rust/        Rust definitions, impl blocks, `use` paths
//!
//! The per-language modules only do node-kind matching. The `Collector`
//! here owns the scope stacks every language shares: the class/impl/
//! module prefix used to qualify names, and the enclosing-function
//! stack used to attribute call sites to their caller.

pub mod javascript;
pub mod python;
pub mod rust;

use crate::graph::{CallSite, FunctionDef, ParsedFile};
use std::path::Path;
use tree_sitter::{Language, Node, Parser};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Lang {
    Python,
    JavaScript,
    TypeScript,
    Tsx,
    Rust,
}

impl Lang {
    pub(crate) fn from_path(p: &Path) -> Option<Self> {
        match p.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "py" | "pyw" => Some(Self::Python),
            "js" | "mjs" | "cjs" | "jsx" => Some(Self::JavaScript),
            "ts" | "mts" | "cts" => Some(Self::TypeScript),
            "tsx" => Some(Self::Tsx),
            "rs" => Some(Self::Rust),
            _ => None,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Python => "python",
            Self::JavaScript => "javascript",
            Self::TypeScript => "typescript",
            Self::Tsx => "tsx",
            Self::Rust => "rust",
        }
    }

    pub(crate) fn sep(self) -> &'static str {
        if self == Self::Rust { "::" } else { "." }
    }

    fn language(self) -> Language {
        match self {
            Self::Python => tree_sitter_python::LANGUAGE.into(),
            Self::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
            Self::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Self::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
            Self::Rust => tree_sitter_rust::LANGUAGE.into(),
        }
    }
}

pub(crate) struct Collector<'a> {
    pub(crate) lang: Lang,
    pub(crate) src: &'a [u8],
    pub(crate) functions: Vec<FunctionDef>,
    pub(crate) imports: Vec<String>,
    pub(crate) calls: Vec<CallSite>,
    /// Directory segments of the current file (its package path),
    /// used to resolve Python relative imports.
    pub(crate) pkg_segments: Vec<String>,
    /// Class / impl / module name stack used to qualify definitions.
    prefix: Vec<String>,
    /// Qualified names of enclosing functions (innermost last).
    fn_stack: Vec<String>,
}

impl<'a> Collector<'a> {
    pub(crate) fn new(lang: Lang, src: &'a [u8], rel_path: &str) -> Self {
        let dir = match rel_path.rsplit_once('/') {
            Some((d, _)) => d,
            None => "",
        };
        Self {
            lang,
            src,
            functions: Vec::new(),
            imports: Vec::new(),
            calls: Vec::new(),
            pkg_segments: dir.split('/').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect(),
            prefix: Vec::new(),
            fn_stack: Vec::new(),
        }
    }

    pub(crate) fn text(&self, n: Node<'_>) -> &'a str {
        n.utf8_text(self.src).unwrap_or("")
    }

    pub(crate) fn field_text(&self, node: Node<'_>, field: &str) -> Option<String> {
        let n = node.child_by_field_name(field)?;
        let t = self.text(n).trim();
        if t.is_empty() { None } else { Some(t.to_string()) }
    }

    pub(crate) fn qualified(&self, name: &str) -> String {
        if self.prefix.is_empty() {
            name.to_string()
        } else {
            format!("{}{}{}", self.prefix.join(self.lang.sep()), self.lang.sep(), name)
        }
    }

    pub(crate) fn children<'t>(&self, node: Node<'t>) -> Vec<Node<'t>> {
        (0..node.child_count()).filter_map(|i| node.child(i)).collect()
    }

    pub(crate) fn visit_children(&mut self, node: Node<'_>) {
        for child in self.children(node) {
            self.visit(child);
        }
    }

    /// Record a function/method definition and visit its body with the
    /// function pushed as the current caller scope.
    pub(crate) fn visit_function(&mut self, node: Node<'_>, name: Option<String>) {
        let Some(name) = name else {
            self.visit_children(node);
            return;
        };
        let qualified = self.qualified(&name);
        let (signature, docstring, snippet) = self.capture_source_context(node);
        self.functions.push(FunctionDef {
            name: name.clone(),
            qualified: qualified.clone(),
            line: node.start_position().row + 1,
            end_line: node.end_position().row + 1,
            signature,
            docstring,
            snippet,
        });
        self.prefix.push(name);
        self.fn_stack.push(qualified);
        self.visit_children(node);
        self.prefix.pop();
        self.fn_stack.pop();
    }

    /// Visit children with a class/impl/module prefix pushed.
    pub(crate) fn visit_scoped(&mut self, node: Node<'_>, name: Option<String>) {
        let Some(name) = name else {
            self.visit_children(node);
            return;
        };
        self.prefix.push(name);
        self.visit_children(node);
        self.prefix.pop();
    }

    /// Bounded source context for LLM export: first line as the
    /// signature, a Python docstring when present, and a snippet of
    /// at most 8 lines / 1200 chars from the definition start.
    fn capture_source_context(
        &self,
        node: Node<'_>,
    ) -> (Option<String>, Option<String>, Option<String>) {
        const MAX_SNIPPET_LINES: usize = 8;
        const MAX_SNIPPET_CHARS: usize = 1200;
        let text = self.text(node);
        let signature = text
            .lines()
            .next()
            .map(|l| truncate(l.trim(), 200))
            .filter(|s| !s.is_empty());
        let mut snippet = String::new();
        for line in text.lines().take(MAX_SNIPPET_LINES) {
            let line = line.trim_end();
            if snippet.len() + line.len() + 1 > MAX_SNIPPET_CHARS {
                break;
            }
            if !snippet.is_empty() {
                snippet.push('\n');
            }
            snippet.push_str(line);
        }
        let snippet = truncate(&snippet, MAX_SNIPPET_CHARS);
        let snippet = if snippet.trim().is_empty() { None } else { Some(snippet) };
        let docstring = if self.lang == Lang::Python {
            self.python_docstring(node)
        } else {
            None
        };
        (signature, docstring, snippet)
    }

    fn python_docstring(&self, node: Node<'_>) -> Option<String> {
        let body = node.child_by_field_name("body")?;
        let first = body.named_child(0)?;
        if first.kind() != "expression_statement" {
            return None;
        }
        let s = first.named_child(0)?;
        if s.kind() != "string" {
            return None;
        }
        let raw = self.text(s).trim();
        let raw = raw.trim_start_matches(|c| {
            matches!(c, 'r' | 'R' | 'b' | 'B' | 'u' | 'U')
        });
        let inner = if let Some(x) = raw.strip_prefix("\"\"\"") {
            x.strip_suffix("\"\"\"").unwrap_or(x)
        } else if let Some(x) = raw.strip_prefix("'''") {
            x.strip_suffix("'''").unwrap_or(x)
        } else if let Some(x) = raw.strip_prefix('"') {
            x.strip_suffix('"').unwrap_or(x)
        } else if let Some(x) = raw.strip_prefix('\'') {
            x.strip_suffix('\'').unwrap_or(x)
        } else {
            raw
        };
        let d = truncate(inner.trim(), 300);
        if d.is_empty() { None } else { Some(d) }
    }

    pub(crate) fn record_call(&mut self, node: Node<'_>) {
        let Some(f) = node.child_by_field_name("function") else { return };
        // Only plain name/attribute/member callees; subscripts, chained
        // calls etc. are skipped for the MVP.
        let raw = match f.kind() {
            "identifier" | "dotted_name" | "attribute" | "member_expression"
            | "field_expression" | "scoped_identifier" | "property_identifier" => {
                self.text(f).trim()
            }
            _ => return,
        };
        if raw.is_empty() || raw.contains('(') || raw.contains('[') {
            return;
        }
        self.calls.push(CallSite {
            caller: self.fn_stack.last().cloned(),
            callee: raw.to_string(),
            line: node.start_position().row + 1,
        });
    }

    /// Dispatch to the per-language visitor; `true` means the visitor
    /// already walked the children itself (function/class scopes).
    pub(crate) fn visit(&mut self, node: Node<'_>) {
        let handled = match self.lang {
            Lang::Python => self.visit_python(node),
            Lang::JavaScript | Lang::TypeScript | Lang::Tsx => {
                self.visit_javascript(node)
            }
            Lang::Rust => self.visit_rust(node),
        };
        if !handled {
            self.visit_children(node);
        }
    }
}

fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

pub(crate) fn parse_source(lang: Lang, src: &[u8], rel_path: &str) -> ParsedFile {
    let mut parser = Parser::new();
    if let Err(e) = parser.set_language(&lang.language()) {
        eprintln!("warning: cannot load {} grammar: {:?}", lang.name(), e);
        return ParsedFile::empty(lang);
    }
    let Some(tree) = parser.parse(src, None) else {
        eprintln!("warning: failed to parse {} source", lang.name());
        return ParsedFile::empty(lang);
    };
    let mut c = Collector::new(lang, src, rel_path);
    c.visit(tree.root_node());
    ParsedFile {
        language: lang.name().to_string(),
        functions: c.functions,
        imports: c.imports,
        calls: c.calls,
    }
}
