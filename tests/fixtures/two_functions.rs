/// Return the max gas per batch in effect at timestamp.
pub fn max_batch_gas(_epoch: Epoch) -> u64 {
    30_000_000
}

/// Max batch size in effect at an epoch, measured in bytes.
pub const fn max_batch_size(_epoch: Epoch) -> usize {
    1_000_000
}
