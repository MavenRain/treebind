pub fn max_batch_gas(_epoch: Epoch) -> u64 {
    30_000_000
}

pub const fn max_batch_size(_epoch: Epoch) -> usize {
    1_000_000
}

pub const fn max_batch_txs(_epoch: Epoch) -> usize {
    4_096
}
