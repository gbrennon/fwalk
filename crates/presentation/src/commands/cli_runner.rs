use super::command::Command;
use super::context_command_handler::ContextCommandHandler;
use super::document_command_handler::DocumentCommandHandler;
use super::global_install_command::GlobalInstallCommand;
use super::profile_command_handler::ProfileCommandHandler;
use super::project_command_handler::ProjectCommandHandler;
use super::proxy_command_handler::ProxyCommandHandler;
use crate::command_line::CommandLine;
use application::{ApplicationError, ApplicationService};
use clap::Parser;
use infrastructure::AgentProxy;
use std::path::PathBuf;

pub struct CliRunner {
    service: ApplicationService,
    proxy: AgentProxy,
}

impl CliRunner {
    pub fn new(service: ApplicationService, proxy: AgentProxy) -> Self {
        Self { service, proxy }
    }

    pub fn run(self) -> Result<(), ApplicationError> {
        let (database_override, command) = CommandLine::parse().into_parts();
        match command {
            Command::Proxy {
                agent,
                real_executable,
                args,
            } => ProxyCommandHandler::new(&self.proxy).run(&agent, &real_executable, &args),
            Command::Init { global: true } => GlobalInstallCommand::new().run(),
            command => {
                let database = self.resolve_database(database_override)?;
                self.run_database_command(&database, command)
            }
        }
    }

    fn resolve_database(
        &self,
        database_override: Option<PathBuf>,
    ) -> Result<String, ApplicationError> {
        database_override
            .map(|path| path.to_string_lossy().into_owned())
            .map_or_else(|| self.service.resolve_default_path(), Ok)
    }

    fn run_database_command(
        &self,
        database: &str,
        command: Command,
    ) -> Result<(), ApplicationError> {
        match command {
            Command::Init { global: false } => self.initialize(database),
            Command::Document { command } => {
                DocumentCommandHandler::new(&self.service, database).run(command)
            }
            Command::Profile { command } => {
                ProfileCommandHandler::new(&self.service, database).run(command)
            }
            Command::Context { command } => {
                ContextCommandHandler::new(&self.service, database).run(command)
            }
            Command::Link { .. } | Command::Links | Command::Unlink => {
                ProjectCommandHandler::new(&self.service, database).run(command)
            }
            Command::Proxy { .. } | Command::Init { global: true } => {
                unreachable!("immediate command reached database dispatch")
            }
        }
    }

    fn initialize(&self, database: &str) -> Result<(), ApplicationError> {
        self.service.initialize(database)?;
        println!("initialized {database}");
        Ok(())
    }
}
