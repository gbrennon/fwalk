use super::ProfileCommand;
use crate::serialization::ProfileSummaryDto;
use application::{ApplicationError, ApplicationService};
use serde::Serialize;

pub struct ProfileCommandHandler<'a> {
    service: &'a ApplicationService,
    database: &'a str,
}

impl<'a> ProfileCommandHandler<'a> {
    pub fn new(service: &'a ApplicationService, database: &'a str) -> Self {
        Self { service, database }
    }

    pub fn run(&self, command: ProfileCommand) -> Result<(), ApplicationError> {
        match command {
            ProfileCommand::Create { name } => self.create(&name),
            ProfileCommand::Activate { name } => self.activate(&name),
            ProfileCommand::Show { .. } | ProfileCommand::List => self.show(command),
            ProfileCommand::Add { .. } | ProfileCommand::Remove { .. } => {
                self.update_documents(command)
            }
        }
    }

    fn create(&self, name: &str) -> Result<(), ApplicationError> {
        self.service.create_profile(self.database, name)?;
        println!("created profile {name}");
        Ok(())
    }

    fn activate(&self, name: &str) -> Result<(), ApplicationError> {
        self.service.activate_profile(self.database, name)?;
        println!("activated profile {name}");
        Ok(())
    }

    fn show(&self, command: ProfileCommand) -> Result<(), ApplicationError> {
        match command {
            ProfileCommand::Show { name } => {
                let summary = self.service.show_profile(self.database, &name)?;
                self.print_json(&ProfileSummaryDto::from(&summary))
            }
            ProfileCommand::List => {
                let summaries = self.service.list_profiles(self.database)?;
                let summaries = summaries
                    .iter()
                    .map(ProfileSummaryDto::from)
                    .collect::<Vec<_>>();
                self.print_json(&summaries)
            }
            _ => unreachable!("profile query dispatch received a mutation"),
        }
    }

    fn update_documents(&self, command: ProfileCommand) -> Result<(), ApplicationError> {
        match command {
            ProfileCommand::Add { profile, slug } => {
                self.service
                    .add_document_to_profile(self.database, &profile, &slug)?;
                println!("added {slug} to {profile}");
            }
            ProfileCommand::Remove { profile, slug } => {
                self.service
                    .remove_document_from_profile(self.database, &profile, &slug)?;
                println!("removed {slug} from {profile}");
            }
            _ => unreachable!("profile document dispatch received a different command"),
        }
        Ok(())
    }

    fn print_json<T: Serialize>(&self, value: &T) -> Result<(), ApplicationError> {
        let output = serde_json::to_string_pretty(value)?;
        println!("{output}");
        Ok(())
    }
}
