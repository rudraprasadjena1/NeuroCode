//! Python extraction: function/class definitions, imports, calls.
//! Node kinds per tree-sitter-python 0.25.

use super::Collector;
use tree_sitter::Node;

impl<'a> Collector<'a> {
    /// Returns true when children were already visited (scoped nodes).
    pub(crate) fn visit_python(&mut self, node: Node<'_>) -> bool {
        match node.kind() {
            "function_definition" => {
                let n = self.field_text(node, "name");
                self.visit_function(node, n);
                return true;
            }
            "class_definition" => {
                let n = self.field_text(node, "name");
                self.visit_scoped(node, n);
                return true;
            }
            "import_statement" => self.collect_python_imports(node),
            "import_from_statement" => {
                if let Some(m) = self.field_text(node, "module_name") {
                    // Resolve relative imports (`.services`, `..utils`,
                    // `from . import x`) to absolute dotted paths using
                    // this file's package segments: each extra dot walks
                    // one package up. Absolute imports pass through.
                    let dots = m.chars().take_while(|c| *c == '.').count();
                    let module: Option<String> = if dots == 0 {
                        Some(m)
                    } else if self.pkg_segments.len() >= dots - 1 {
                        let rest = &m[dots..];
                        let mut abs = self.pkg_segments
                            [..self.pkg_segments.len() - (dots - 1)]
                            .join(".");
                        if !rest.is_empty() {
                            if !abs.is_empty() {
                                abs.push('.');
                            }
                            abs.push_str(rest);
                        }
                        Some(abs)
                    } else {
                        None
                    };
                    if let Some(module) = module {
                        // Also try `module.name`: `from pkg import util`
                        // usually means the submodule pkg/util.py.
                        // Imported names are dotted_name/aliased_import
                        // children (the module_name child is skipped).
                        let module_node = node.child_by_field_name("module_name");
                        for child in self.children(node) {
                            if Some(child) == module_node {
                                continue;
                            }
                            let imported = match child.kind() {
                                "identifier" | "dotted_name" => {
                                    Some(self.text(child).trim().to_string())
                                }
                                "aliased_import" => self.field_text(child, "name"),
                                _ => None,
                            };
                            if let Some(name) = imported {
                                if module.is_empty() {
                                    self.imports.push(name);
                                } else {
                                    self.imports.push(format!("{module}.{name}"));
                                }
                            }
                        }
                        if !module.is_empty() {
                            self.imports.push(module);
                        }
                    }
                }
            }
            "call" => self.record_call(node),
            _ => {}
        }
        false
    }

    fn collect_python_imports(&mut self, node: Node<'_>) {
        for child in self.children(node) {
            match child.kind() {
                "dotted_name" => self.imports.push(self.text(child).trim().to_string()),
                "aliased_import" => {
                    if let Some(n) = self.field_text(child, "name") {
                        self.imports.push(n);
                    }
                }
                _ => {}
            }
        }
    }
}
