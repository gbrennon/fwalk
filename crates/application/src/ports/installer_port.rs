use crate::{ApplicationError, InstallSummary};

pub trait InstallerPort {
    fn initialize_global(&self) -> Result<InstallSummary, ApplicationError>;
}
