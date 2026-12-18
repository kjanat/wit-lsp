//! Tree-sitter grammar and editor queries for WIT.

use tree_sitter::Language;

unsafe extern "C" {
    fn tree_sitter_wit() -> Language;
}

pub fn language() -> Language {
    // SAFETY: build.rs links the generated parser for this grammar.
    unsafe { tree_sitter_wit() }
}

pub const NODE_TYPES: &str = include_str!("node-types.json");
pub const HIGHLIGHTS_QUERY: &str = include_str!("../queries/highlights.scm");
pub const INJECTIONS_QUERY: &str = include_str!("../queries/injections.scm");
pub const FOLDING_QUERY: &str = include_str!("../queries/folding.scm");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_match_the_grammar() {
        let lang = language();
        for query in [HIGHLIGHTS_QUERY, INJECTIONS_QUERY, FOLDING_QUERY] {
            tree_sitter::Query::new(&lang, query).unwrap();
        }
    }
}
