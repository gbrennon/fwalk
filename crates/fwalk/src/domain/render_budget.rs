#[derive(Clone, Copy, Debug)]
pub struct RenderBudget {
    max_bytes: usize,
}

impl RenderBudget {
    pub fn bytes(max_bytes: usize) -> Self {
        Self { max_bytes }
    }

    pub fn max_bytes(&self) -> usize {
        self.max_bytes
    }
}

impl Default for RenderBudget {
    fn default() -> Self {
        Self {
            max_bytes: 128 * 1024,
        }
    }
}
