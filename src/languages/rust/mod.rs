//! Rust extraction: functions, impl/trait/module scopes, `use` paths.

use super::Collector;
use tree_sitter::Node;

impl<'a> Collector<'a> {
    /// Returns true when children were already visited (scoped nodes).
    pub(crate) fn visit_rust(&mut self, node: Node<'_>) -> bool {
        match node.kind() {
            "function_item" | "function_signature_item" => {
                let n = self.field_text(node, "name");
                self.visit_function(node, n);
                return true;
            }
            "impl_item" => {
                let n = self.rust_impl_name(node);
                self.visit_scoped(node, n);
                return true;
            }
            "trait_item" | "mod_item" => {
                let n = self.field_text(node, "name");
                self.visit_scoped(node, n);
                return true;
            }
            "use_declaration" => self.collect_rust_use(node),
            "call_expression" => self.record_call(node),
            _ => {}
        }
        false
    }

    fn rust_impl_name(&self, node: Node<'_>) -> Option<String> {
        // impl_item: the `type` field is the concrete type (also for
        // `impl Trait for Type`). Strip generics/refs, keep last segment.
        let t = node.child_by_field_name("type")?;
        let raw = self.text(t).trim();
        let raw = raw.split('<').next()?.trim().trim_start_matches('&').trim();
        let last = raw.rsplit("::").next()?.trim();
        if last.is_empty() { None } else { Some(last.to_string()) }
    }

    fn collect_rust_use(&mut self, node: Node<'_>) {
        let raw = self.text(node).trim();
        let raw = raw.strip_prefix("pub").map(str::trim_start).unwrap_or(raw);
        let raw = raw.strip_prefix("use").map(str::trim_start).unwrap_or(raw);
        let raw = raw.trim_end_matches(';').trim();
        // `a::b::{c, d}` -> `a::b`
        let raw = raw.split("::{").next().unwrap_or(raw).trim();
        if !raw.is_empty() {
            self.imports.push(raw.replace(' ', ""));
        }
    }
}
