//! Number formatting (Bevy-free). PLAN.md §5.7. Owned by A1.
use super::data::{SUFFIX_WORDS, SUFFIXES};

/// A non-negative finite amount split for display; mantissas are floored to cents.
enum Parts {
    /// Below 1000: cents.
    Plain(u64),
    /// Cents of the mantissa in [1, 1000) and the suffix index.
    Suffixed(u64, usize),
    /// Cents of the mantissa in [1, 10) and the decimal exponent.
    Sci(u64, i32),
}

/// floor(x * 100), tolerant of representation error just below a cent.
fn floor_cents(x: f64) -> u64 {
    (x * 100.0 + 1e-7).floor() as u64
}

fn parts(v: f64) -> Parts {
    if v < 1000.0 {
        let c = floor_cents(v);
        if c < 100_000 {
            return Parts::Plain(c);
        }
    }
    let mut g = (v.log10() / 3.0).floor().max(1.0) as i32;
    let mut m = v / 1000f64.powi(g);
    if m >= 1000.0 {
        g += 1;
        m /= 1000.0;
    } else if m < 1.0 && g > 1 {
        g -= 1;
        m *= 1000.0;
    }
    let mut c = floor_cents(m);
    if c >= 100_000 {
        g += 1;
        c = 100;
    }
    let idx = (g - 1) as usize;
    if idx < SUFFIXES.len() {
        return Parts::Suffixed(c, idx);
    }
    let mut e = v.log10().floor() as i32;
    let mut m = v / 10f64.powi(e);
    if m >= 10.0 {
        e += 1;
        m /= 10.0;
    } else if m < 1.0 {
        e -= 1;
        m *= 10.0;
    }
    let mut c = floor_cents(m);
    if c >= 1000 {
        e += 1;
        c = 100;
    }
    Parts::Sci(c, e)
}

fn cents(c: u64) -> String {
    format!("{}.{:02}", c / 100, c % 100)
}

/// `$123.45`, `$12.34M`, `$1.23e36`, `MAX` (the number font has no ∞ glyph)
pub fn fmt_money(v: f64) -> String {
    if !v.is_finite() {
        return if v == f64::NEG_INFINITY {
            "-MAX"
        } else {
            "MAX"
        }
        .to_string();
    }
    let sign = if v < 0.0 { "-" } else { "" };
    match parts(v.abs()) {
        Parts::Plain(c) => format!("{sign}${}", cents(c)),
        Parts::Suffixed(c, i) => format!("{sign}${}{}", cents(c), SUFFIXES[i]),
        Parts::Sci(c, e) => format!("{sign}${}e{e}", cents(c)),
    }
}

/// fmt_money + "/s"
pub fn fmt_rate(v: f64) -> String {
    format!("{}/s", fmt_money(v))
}

/// `1,234`
pub fn fmt_count(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// `mm:ss.s` under 1h, `h:mm:ss` above.
pub fn fmt_duration(secs: f64) -> String {
    if secs.is_nan() {
        return "--:--.-".to_string();
    }
    if secs.is_infinite() && secs > 0.0 {
        return "MAX".to_string();
    }
    let secs = secs.max(0.0);
    let tenths = (secs * 10.0).round();
    if tenths < 36_000.0 {
        let t = tenths as u64;
        format!("{:02}:{:02}.{}", t / 600, (t % 600) / 10, t % 10)
    } else {
        let s = secs.round() as u64;
        format!("{}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
    }
}

/// "12.34 Million" (top bar caption only). Below 1000: "123.45".
pub fn fmt_money_long(v: f64) -> String {
    if !v.is_finite() {
        return if v == f64::NEG_INFINITY {
            "-MAX"
        } else {
            "MAX"
        }
        .to_string();
    }
    let sign = if v < 0.0 { "-" } else { "" };
    match parts(v.abs()) {
        Parts::Plain(c) => format!("{sign}{}", cents(c)),
        Parts::Suffixed(c, i) => format!("{sign}{} {}", cents(c), SUFFIX_WORDS[i]),
        Parts::Sci(c, e) => format!("{sign}{}e{e}", cents(c)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fmt_money_suffixes() {
        assert_eq!(fmt_money(0.0), "$0.00");
        assert_eq!(fmt_money(4.0), "$4.00");
        assert_eq!(fmt_money(123.456), "$123.45");
        assert_eq!(fmt_money(999.99), "$999.99");
        assert_eq!(fmt_money(999.999), "$999.99");
        assert_eq!(fmt_money(1000.0), "$1.00K");
        assert_eq!(fmt_money(1234.0), "$1.23K");
        assert_eq!(fmt_money(999_999.0), "$999.99K");
        assert_eq!(fmt_money(999_999.999), "$999.99K");
        assert_eq!(fmt_money(1e6), "$1.00M");
        assert_eq!(fmt_money(12_345_678.0), "$12.34M");
        assert_eq!(fmt_money(7.6e9), "$7.60B");
        assert_eq!(fmt_money(8e15), "$8.00Qa");
        assert_eq!(fmt_money(1e33), "$1.00Dc");
        assert_eq!(fmt_money(999.999e33), "$999.99Dc");
        assert_eq!(fmt_money(1e36), "$1.00e36");
        assert_eq!(fmt_money(1.239e40), "$1.23e40");
        assert_eq!(fmt_money(f64::MAX), "$1.79e308");
        assert_eq!(fmt_money(f64::INFINITY), "MAX");
        assert_eq!(fmt_money(f64::NAN), "MAX");
        assert_eq!(fmt_money(-1234.0), "-$1.23K");
        assert_eq!(fmt_money(-5.5), "-$5.50");
        assert_eq!(fmt_rate(1500.0), "$1.50K/s");
        // Mantissa never reaches 1000 in any group.
        let mut v = 1.0;
        while v < 1e40 {
            for f in [0.999_999_9, 1.0, 1.000_000_1] {
                let s = fmt_money(v * f);
                assert!(!s.contains("1000."), "{v}: {s}");
            }
            v *= 10.0;
        }
    }

    #[test]
    fn fmt_money_long_words() {
        assert_eq!(fmt_money_long(12_345_678.0), "12.34 Million");
        assert_eq!(fmt_money_long(1000.0), "1.00 Thousand");
        assert_eq!(fmt_money_long(12.5), "12.50");
        assert_eq!(fmt_money_long(2e36), "2.00e36");
    }

    #[test]
    fn fmt_count_groups() {
        assert_eq!(fmt_count(0), "0");
        assert_eq!(fmt_count(999), "999");
        assert_eq!(fmt_count(1234), "1,234");
        assert_eq!(fmt_count(1_234_567), "1,234,567");
        assert_eq!(fmt_count(u32::MAX), "4,294,967,295");
    }

    #[test]
    fn fmt_duration_cases() {
        assert_eq!(fmt_duration(0.6), "00:00.6");
        assert_eq!(fmt_duration(59.0), "00:59.0");
        assert_eq!(fmt_duration(65.0), "01:05.0");
        assert_eq!(fmt_duration(384.0), "06:24.0");
        assert_eq!(fmt_duration(3599.9), "59:59.9");
        assert_eq!(fmt_duration(3600.0), "1:00:00");
        assert_eq!(fmt_duration(2.0 * 3600.0 + 3.0 * 60.0), "2:03:00");
        assert_eq!(fmt_duration(-3.0), "00:00.0");
    }
}
