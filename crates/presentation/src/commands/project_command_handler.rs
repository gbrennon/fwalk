use super::Command;
use application::{ApplicationError, ApplicationService};

pub struct ProjectCommandHandler<'a> {
    service: &'a ApplicationService,
    database: &'a str,
}

impl<'a> ProjectCommandHandler<'a> {
    pub fn new(service: &'a ApplicationService, database: &'a str) -> Self {
        Self { service, database }
    }

    pub fn run(&self, command: Command) -> Result<(), ApplicationError> {
        match command {
            Command::Link { profile } => self.link(&profile),
            Command::Links => self.list(),
            Command::Unlink => self.unlink(),
            _ => unreachable!("project command dispatch received a different command"),
        }
    }

    fn link(&self, profile: &str) -> Result<(), ApplicationError> {
        let project = self.service.link_project(self.database, profile)?;
        println!("linked {project} to profile {profile}");
        Ok(())
    }

    fn list(&self) -> Result<(), ApplicationError> {
        self.service
            .list_project_links(self.database)?
            .into_iter()
            .for_each(|(project_key, repository_root, profile)| {
                println!("{project_key}\t{profile}\t{repository_root}");
            });
        Ok(())
    }

    fn unlink(&self) -> Result<(), ApplicationError> {
        let project = self.service.unlink_project(self.database)?;
        println!("unlinked {project}");
        Ok(())
    }
}
