use crate::ApplicationError;
use domain::{RenderBudget, RenderedContext};

pub trait SessionStartContextPort {
    fn render_for_session_start(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
        cwd: Option<&str>,
    ) -> Result<RenderedContext, ApplicationError>;
}
