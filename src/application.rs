use crate::{RenderBudget, RenderedContext, StoreError};

pub trait ContextRenderer {
    fn render_active_context(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
    ) -> Result<RenderedContext, StoreError>;

    fn render_active_context_with_cwd(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
        _cwd: Option<&str>,
    ) -> Result<RenderedContext, StoreError> {
        self.render_active_context(profile, budget)
    }
}

pub trait SessionStartContextPort {
    fn render_for_session_start(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
        cwd: Option<&str>,
    ) -> Result<RenderedContext, StoreError>;
}
