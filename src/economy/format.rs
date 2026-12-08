//! Number formatting (Bevy-free). PLAN.md §5.7. Owned by A1.
use super::data::{SUFFIX_WORDS, SUFFIXES};

/// `$123.45`, `$12.34M`, `$1.23e36`, `∞`
pub fn fmt_money(v: f64) -> String {
    todo!()
}
/// fmt_money + "/s"
pub fn fmt_rate(v: f64) -> String {
    todo!()
}
pub fn fmt_count(n: u32) -> String {
    todo!()
}
/// `mm:ss.s` under 1h, `h:mm:ss` above.
pub fn fmt_duration(secs: f64) -> String {
    todo!()
}
/// "12.34 Million" (top bar caption only).
pub fn fmt_money_long(v: f64) -> String {
    todo!()
}
