use crate::{ContextRenderer, Diagnostic, RenderBudget, StoreError};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
pub struct HostSessionStartEvent {
    pub host: String,
    pub cwd: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct HostSessionStartResponse {
    pub continue_signal: bool,
    pub system_context: Option<String>,
    pub diagnostics: Vec<Diagnostic>,
}

pub struct SessionStartContextAdapter<R> {
    renderer: R,
    budget: RenderBudget,
}

impl<R> SessionStartContextAdapter<R> {
    pub fn new(renderer: R, budget: RenderBudget) -> Self {
        Self { renderer, budget }
    }
}

impl<R: ContextRenderer> SessionStartContextAdapter<R> {
    pub fn handle(&self, event: HostSessionStartEvent) -> HostSessionStartResponse {
        if event.host.trim().is_empty() {
            return HostSessionStartResponse {
                continue_signal: true,
                system_context: None,
                diagnostics: vec![Diagnostic::new(
                    "malformed_session_event",
                    "session-start event must identify a host",
                )],
            };
        }

        match self
            .renderer
            .render_active_context_with_cwd(None, self.budget, event.cwd.as_deref())
        {
            Ok(rendered) => HostSessionStartResponse {
                continue_signal: true,
                system_context: (!rendered.text().is_empty())
                    .then_some(rendered.text().to_string()),
                diagnostics: rendered.diagnostics().to_vec(),
            },
            Err(error) => HostSessionStartResponse {
                continue_signal: true,
                system_context: None,
                diagnostics: vec![Diagnostic::new("context_render_failed", error.to_string())],
            },
        }
    }
}

impl<R: ContextRenderer> crate::SessionStartContextPort for SessionStartContextAdapter<R> {
    fn render_for_session_start(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
        cwd: Option<&str>,
    ) -> Result<crate::RenderedContext, StoreError> {
        self.renderer
            .render_active_context_with_cwd(profile, budget, cwd)
    }
}
