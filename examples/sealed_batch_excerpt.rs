// Excerpt of crates/types/src/worker/sealed_batch.rs from
// Telcoin-Association/telcoin-network, which is licensed MIT OR Apache-2.0.

/// Return the max gas per batch in effect at timestamp.
/// Currently always 30,000,000 but can change in the future at a fork.
pub fn max_batch_gas(_epoch: Epoch) -> u64 {
    30_000_000
}

/// Max batch size in effect at an epoch, measured in bytes.
/// Currently always 1,000,000 but can change in the future at a fork.
pub const fn max_batch_size(_epoch: Epoch) -> usize {
    1_000_000
}
