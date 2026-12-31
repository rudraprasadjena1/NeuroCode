//! JavaScript / TypeScript / TSX extraction.
//!
//! All three grammars share node kinds, so one visitor serves JS, TS
//! and TSX; the grammar choice happens in `super::Lang::language`.

use super::Collector;
use tree_sitter::Node;

impl<'a> Collector<'a> {
    /// Returns true when children were already visited (scoped nodes).
    pub(crate) fn visit_javascript(&mut self, node: Node<'_>) -> bool {
        match node.kind() {
            "function_declaration" | "generator_function_declaration"
            | "method_definition" => {
                let n = self.field_text(node, "name");
                self.visit_function(node, n);
                return true;
            }
            "class_declaration" | "abstract_class_declaration" => {
                let n = self.field_text(node, "name");
                self.visit_scoped(node, n);
                return true;
            }
            "variable_declarator" => {
                if let Some(v) = node.child_by_field_name("value") {
                    if matches!(v.kind(), "arrow_function" | "function_expression" | "function") {
                        if let Some(n) = node.child_by_field_name("name") {
                            if n.kind() == "identifier" {
                                let name = self.text(n).trim().to_string();
                                self.visit_function(node, Some(name));
                                return true;
                            }
                        }
                    }
                }
            }
            "import_statement" | "export_statement" => {
                if let Some(s) = node.child_by_field_name("source") {
                    self.imports.push(unquote(self.text(s)));
                }
            }
            "call_expression" => self.record_call(node),
            _ => {}
        }
        false
    }
}

fn unquote(s: &str) -> String {
    s.trim().trim_matches(|c| c == '"' || c == '\'').to_string()
}
