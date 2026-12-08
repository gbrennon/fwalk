use application::{ApplicationError, ContextRenderer};
use domain::{RenderBudget, RenderedContext};

struct DefaultRendererFixture;

impl ContextRenderer for DefaultRendererFixture {
    fn render_active_context(
        &self,
        profile: Option<&str>,
        _budget: RenderBudget,
    ) -> Result<RenderedContext, ApplicationError> {
        Ok(RenderedContext::new((
            profile.map(str::to_string),
            Vec::new(),
            "fixture".to_string(),
            Vec::new(),
        )))
    }
}

#[test]
fn default_cwd_method_delegates_to_active_renderer() {
    let fixture = DefaultRendererFixture;

    let rendered = fixture
        .render_active_context_with_cwd(
            Some("coding"),
            RenderBudget::default(),
            Some("/repository"),
        )
        .expect("render context");

    assert_eq!(rendered.profile(), Some("coding"));
    assert_eq!(rendered.text(), "fixture");
}
