struct EntrypointTests;

impl EntrypointTests {
    fn exposes_runtime_entrypoint() {
        let entrypoint: fn() = fwalk::run;

        let _ = entrypoint;
    }
}

#[test]
fn exposes_runtime_entrypoint() {
    EntrypointTests::exposes_runtime_entrypoint();
}
