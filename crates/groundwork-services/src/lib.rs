//! groundwork's use cases. Each takes the ports it needs; none knows which adapter is behind them.

pub mod ask;
pub mod catalog;
pub mod context;
pub mod doctor;
pub mod existing;
pub mod init;
pub mod merge;
pub mod plan;
pub mod recommend;
pub mod status;
pub mod versions;

use groundwork_contracts::{CatalogStore, Clock, Commands, Editor, Registry, Templates, Workspace, Yaml};

/// The driven ports, wired once by the composition root (groundwork-cli).
pub struct Ports<'a> {
    pub catalog: &'a dyn CatalogStore,
    pub workspace: &'a dyn Workspace,
    pub templates: &'a dyn Templates,
    pub yaml: &'a dyn Yaml,
    pub registry: &'a dyn Registry,
    pub commands: &'a dyn Commands,
    pub editor: &'a dyn Editor,
    pub clock: &'a dyn Clock,
}

/// The catalog version this build carries.
pub const CATALOG_VERSION: &str = env!("CARGO_PKG_VERSION");
