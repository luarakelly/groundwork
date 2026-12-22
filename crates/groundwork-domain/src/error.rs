use thiserror::Error;

/// A rule of the domain that the answers or the catalog break.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("{use_case} {relation} \"{title}\": no use case with that title in {feature}")]
    UnknownUseCase { use_case: String, relation: String, title: String, feature: String },

    #[error("the story \"{story}\" is for {use_case}, and there's no such use case")]
    StoryWithoutUseCase { story: String, use_case: String },

    #[error("two features use the prefix {0}: each feature needs its own")]
    DuplicatePrefix(String),

    #[error("{stage}.{question}: {problem}")]
    InvalidAnswer { stage: String, question: String, problem: String },
}
