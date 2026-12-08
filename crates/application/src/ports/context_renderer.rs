use crate::ApplicationError;
use domain::{RenderBudget, RenderedContext};

pub trait ContextRenderer {
    fn render_active_context(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
    ) -> Result<RenderedContext, ApplicationError>;

    fn render_active_context_with_cwd(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
        _cwd: Option<&str>,
    ) -> Result<RenderedContext, ApplicationError> {
        self.render_active_context(profile, budget)
    }
}
