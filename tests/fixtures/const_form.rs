/// Gas limit.
pub const MAX_BATCH_GAS: u64 = 30_000_000;
/// Byte limit, with the literal on the next line.
pub const MAX_BATCH_SIZE: usize =
    1_000_000_usize;
/// This item does not match the regex, so its body can be an expression.
pub const MAX_TXS: usize = MAX_BATCH_SIZE / 100;
