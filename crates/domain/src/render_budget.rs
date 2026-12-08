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

#[cfg(test)]
mod tests {
    use super::RenderBudget;

    #[test]
    fn explicit_budget_preserves_byte_limit() {
        assert_eq!(RenderBudget::bytes(512).max_bytes(), 512);
    }

    #[test]
    fn default_budget_is_128_kibibytes() {
        assert_eq!(RenderBudget::default().max_bytes(), 128 * 1024);
    }
}
