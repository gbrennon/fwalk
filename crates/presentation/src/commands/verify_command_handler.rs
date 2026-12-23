use application::ApplicationError;
use infrastructure::run_capability_verification;

pub struct VerifyCommandHandler;

impl VerifyCommandHandler {
    pub fn run(json: bool) -> Result<(), ApplicationError> {
        let report = run_capability_verification();
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            println!("status: {}", report["status"].as_str().unwrap_or("unknown"));
        }
        if report["status"] == "passed" {
            Ok(())
        } else {
            Err(ApplicationError::new("capability verification failed"))
        }
    }
}
