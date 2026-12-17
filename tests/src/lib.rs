#![forbid(unsafe_code)]
//! Cross-contract integration tests for SoroRail.
//!
//! This crate carries no library code. The tests live in `tests/`, where each
//! file is a separate integration binary that links the contract crates the
//! way an external consumer would, rather than reaching into their internals.
//!
//! Per-contract behaviour is covered by unit tests inside each contract crate.
//! What is tested here is what those cannot see: several contracts sharing one
//! token, and whether value is conserved across the system as a whole rather
//! than within one contract at a time.

/// Shared setup parameters for integration scenarios.
#[derive(Clone, Copy, Debug)]
pub struct ScenarioBuilder {
    /// Initial ledger timestamp.
    pub timestamp: u64,
    /// Initial token supply.
    pub minted: i128,
}

impl ScenarioBuilder {
    /// Standard integration-test defaults.
    pub const fn new() -> Self {
        Self {
            timestamp: 1_000_000,
            minted: 100_000_000,
        }
    }
    /// Sets the initial ledger timestamp.
    pub const fn at(mut self, timestamp: u64) -> Self {
        self.timestamp = timestamp;
        self
    }
    /// Sets the initial token supply.
    pub const fn with_mint(mut self, minted: i128) -> Self {
        self.minted = minted;
        self
    }
}

impl Default for ScenarioBuilder {
    fn default() -> Self {
        Self::new()
    }
}
