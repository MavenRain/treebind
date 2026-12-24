#[cfg(feature = "small")]
pub fn max_batch_size() -> usize { 1_000 }

#[cfg(not(feature = "small"))]
pub fn max_batch_size() -> usize { 1_000_000 }
