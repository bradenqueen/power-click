//! Easing functions. All map `t` in [0, 1] to a progress value with f(0) = 0 and f(1) = 1
//! (except `hump`, which goes 0 -> 1 -> 0 and is meant for flashes).
use std::f32::consts::PI;

pub type EaseFn = fn(f32) -> f32;

pub fn linear(t: f32) -> f32 {
    t
}

pub fn in_quad(t: f32) -> f32 {
    t * t
}

pub fn out_quad(t: f32) -> f32 {
    1.0 - (1.0 - t) * (1.0 - t)
}

pub fn out_cubic(t: f32) -> f32 {
    let u = 1.0 - t;
    1.0 - u * u * u
}

pub fn in_out_sine(t: f32) -> f32 {
    -((PI * t).cos() - 1.0) / 2.0
}

/// Overshoots past 1 before settling (s = 1.70158).
pub fn out_back(t: f32) -> f32 {
    const S: f32 = 1.70158;
    const C3: f32 = S + 1.0;
    let u = t - 1.0;
    1.0 + C3 * u * u * u + S * u * u
}

/// 0 -> 1 -> 0 (half sine). For flashes and one-shot pops.
pub fn hump(t: f32) -> f32 {
    (PI * t).sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EASES: [(&str, EaseFn); 6] = [
        ("linear", linear),
        ("in_quad", in_quad),
        ("out_quad", out_quad),
        ("out_cubic", out_cubic),
        ("in_out_sine", in_out_sine),
        ("out_back", out_back),
    ];

    #[test]
    fn endpoints() {
        for (name, f) in EASES {
            assert!(f(0.0).abs() < 1e-5, "{name}(0) = {}", f(0.0));
            assert!((f(1.0) - 1.0).abs() < 1e-5, "{name}(1) = {}", f(1.0));
        }
        assert!(hump(0.0).abs() < 1e-5);
        assert!(hump(1.0).abs() < 1e-5);
        assert!((hump(0.5) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn monotone_except_back() {
        for (name, f) in EASES.iter().filter(|(n, _)| *n != "out_back") {
            let mut prev = f(0.0);
            for i in 1..=100 {
                let v = f(i as f32 / 100.0);
                assert!(v >= prev - 1e-6, "{name} not monotone at {i}");
                prev = v;
            }
        }
    }

    #[test]
    fn out_back_overshoots() {
        let peak = (0..=100)
            .map(|i| out_back(i as f32 / 100.0))
            .fold(0.0, f32::max);
        assert!(peak > 1.05 && peak < 1.15, "peak {peak}");
    }
}
