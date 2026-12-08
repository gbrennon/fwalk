use application::{ApplicationError, SessionStartContextPort};
use domain::{RenderBudget, RenderedContext};

struct SessionStartFixture;

impl SessionStartContextPort for SessionStartFixture {
    fn render_for_session_start(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
        cwd: Option<&str>,
    ) -> Result<RenderedContext, ApplicationError> {
        let text = format!(
            "profile={};budget={};cwd={}",
            profile.unwrap_or("<none>"),
            budget.max_bytes(),
            cwd.unwrap_or("<none>")
        );
        Ok(RenderedContext::new((
            profile.map(str::to_string),
            Vec::new(),
            text,
            Vec::new(),
        )))
    }
}

#[test]
fn session_port_preserves_host_metadata_inputs() {
    let fixture = SessionStartFixture;

    let rendered = fixture
        .render_for_session_start(
            Some("coding"),
            RenderBudget::bytes(512),
            Some("/repository"),
        )
        .expect("render session context");

    assert_eq!(rendered.text(), "profile=coding;budget=512;cwd=/repository");
}
