// pub fn max_batch_old() -> u64 { 1 }
/* pub fn max_batch_block() -> u64 { 2 } /* nested */ pub fn max_batch_nested() -> u64 { 3 } */
const TEXT: &str = "pub fn max_batch_text() -> u64 { 4 } \" // not a comment";
const RAW: &str = r#"pub fn max_batch_raw() -> u64 { 5 } " "#;
const QUOTE: char = '"';
fn max_batch_private() -> u64 { 6 }
pub(crate) fn max_batch_crate() -> u64 { 7 }
pub fn other<'a>(x: &'a str) -> &'a str { x }

/// See [`max_batch_size`]: the crate's limit, `pub fn max_batch_doc() -> u64 { 8 }`.
pub fn max_batch_size(_epoch: Epoch) -> usize {
    // One megabyte, on purpose.
    1_000_000 /* bytes */
}
