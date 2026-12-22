//! groundwork's domain: what a stage, a question, an answer and a catalog entry are, and the rules
//! between them. Pure: no files, no terminal, no network. Everything here is tested without I/O.

pub mod answers;
pub mod catalog;
pub mod error;
pub mod features;
pub mod labels;
pub mod stage;
pub mod suggest;
pub mod text;
pub mod tree;

pub use error::DomainError;

/// The three parts a project can have. A stack fills one of them.
pub const PARTS: [&str; 3] = ["client", "server", "database"];

/// The key a stage's answers are stored under in the template context: `use-cases` → `use_cases`.
pub fn stage_key(stage_id: &str) -> String {
    stage_id.replace('-', "_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_keys_use_underscores() {
        assert_eq!(stage_key("mvp-pages"), "mvp_pages");
        assert_eq!(stage_key("scope"), "scope");
    }
}
