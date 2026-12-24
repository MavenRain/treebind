pub fn max_batch_gas(_epoch: Epoch) -> u64 {
    30_000_000
}

pub const fn max_batch_size(epoch: Epoch) -> usize {
    if epoch < 7 { 1_000_000 } else { 2_000_000 }
}
