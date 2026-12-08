struct PresentationEntrypointTests;

impl PresentationEntrypointTests {
    fn exposes_runtime_entrypoint() {
        let entrypoint: fn() = presentation::run;

        let _ = entrypoint;
    }
}

#[test]
fn exposes_runtime_entrypoint() {
    PresentationEntrypointTests::exposes_runtime_entrypoint();
}
