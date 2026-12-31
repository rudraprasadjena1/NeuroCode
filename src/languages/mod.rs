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
    /// Class / impl / module name stack used to qualify definitions.
    prefix: Vec<String>,
    /// Qualified names of enclosing functions (innermost last).
    fn_stack: Vec<String>,
}

impl<'a> Collector<'a> {
    pub(crate) fn new(lang: Lang, src: &'a [u8]) -> Self {
        Self {
            lang,
            src,
            functions: Vec::new(),
            imports: Vec::new(),
            calls: Vec::new(),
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
        self.functions.push(FunctionDef {
            name: name.clone(),
            qualified: qualified.clone(),
            line: node.start_position().row + 1,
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

pub(crate) fn parse_source(lang: Lang, src: &[u8]) -> ParsedFile {
    let mut parser = Parser::new();
    if let Err(e) = parser.set_language(&lang.language()) {
        eprintln!("warning: cannot load {} grammar: {:?}", lang.name(), e);
        return ParsedFile::empty(lang);
    }
    let Some(tree) = parser.parse(src, None) else {
        eprintln!("warning: failed to parse {} source", lang.name());
        return ParsedFile::empty(lang);
    };
    let mut c = Collector::new(lang, src);
    c.visit(tree.root_node());
    ParsedFile {
        language: lang.name().to_string(),
        functions: c.functions,
        imports: c.imports,
        calls: c.calls,
    }
}
