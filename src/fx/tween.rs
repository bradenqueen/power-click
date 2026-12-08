//! In-house tween (PLAN.md §6.5). One `Tween` per entity, driven by `drive_tweens`.
use super::ease::{self, EaseFn};
use bevy::prelude::*;

/// What a tween writes. Translations are in logical px, rotation in degrees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TweenTarget {
    /// `UiTransform::scale` (uniform). On FX-managed buttons it feeds the button-feel multiplier.
    Scale,
    /// Multiplies the entity's `BackgroundColor`, `TextColor` and `TextShadow` alpha
    /// (captured at first apply).
    Alpha,
    TranslateX,
    TranslateY,
    /// `UiTransform::translation.x` in percent of the node's own width.
    TranslateXPercent,
    Rotation,
    /// Absolute alpha of every `BoxShadow` color on the entity.
    GlowAlpha,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeat {
    Once,
    Loop,
    PingPong,
}

#[derive(Component, Clone, Debug)]
pub struct Tween {
    pub target: TweenTarget,
    pub from: f32,
    pub to: f32,
    pub elapsed: f32,
    pub dur: f32,
    pub ease: EaseFn,
    pub repeat: Repeat,
    pub despawn_on_end: bool,
    pub delay: f32,
    /// (background, text, text shadow) alpha captured on the first `Alpha` apply.
    pub base_alpha: Option<[f32; 3]>,
}

impl Tween {
    pub fn new(target: TweenTarget, from: f32, to: f32, dur: f32, ease: EaseFn) -> Self {
        Self {
            target,
            from,
            to,
            elapsed: 0.0,
            dur: dur.max(1e-4),
            ease,
            repeat: Repeat::Once,
            despawn_on_end: false,
            delay: 0.0,
            base_alpha: None,
        }
    }
    pub fn repeat(mut self, repeat: Repeat) -> Self {
        self.repeat = repeat;
        self
    }
    pub fn delay(mut self, secs: f32) -> Self {
        self.delay = secs;
        self
    }
    pub fn despawn(mut self) -> Self {
        self.despawn_on_end = true;
        self
    }

    /// Advance by `dt`; returns (current value, finished).
    pub fn step(&mut self, dt: f32) -> (f32, bool) {
        let mut dt = dt.max(0.0);
        if self.delay > 0.0 {
            let used = dt.min(self.delay);
            self.delay -= used;
            dt -= used;
            if self.delay > 0.0 {
                return (self.from, false);
            }
        }
        self.elapsed += dt;
        let raw = self.elapsed / self.dur;
        let (phase, done) = match self.repeat {
            Repeat::Once => (raw.min(1.0), raw >= 1.0),
            Repeat::Loop => (raw.fract(), false),
            Repeat::PingPong => {
                let k = raw.floor() as u64;
                let f = raw.fract();
                (if k.is_multiple_of(2) { f } else { 1.0 - f }, false)
            }
        };
        // Keep elapsed small for looping tweens to avoid precision loss.
        if self.repeat != Repeat::Once && self.elapsed > self.dur * 1000.0 {
            self.elapsed %= self.dur * 2.0;
        }
        let v = self.from + (self.to - self.from) * (self.ease)(phase);
        (v, done)
    }
}

impl Default for Tween {
    fn default() -> Self {
        Self::new(TweenTarget::Scale, 1.0, 1.0, 1.0, ease::linear)
    }
}

/// Optional multiplier for `Scale` tweens on entities whose scale is also driven by the
/// button-feel system. When present, `Scale` tweens write here instead of `UiTransform`.
#[derive(Component, Clone, Copy, Debug)]
pub struct ScaleMul(pub f32);

impl Default for ScaleMul {
    fn default() -> Self {
        Self(1.0)
    }
}

type TweenItem<'a> = (
    Entity,
    &'a mut Tween,
    Option<&'a mut UiTransform>,
    Option<&'a mut BackgroundColor>,
    Option<&'a mut TextColor>,
    Option<&'a mut BoxShadow>,
    Option<&'a mut ScaleMul>,
    Option<&'a mut TextShadow>,
);

pub fn drive_tweens(time: Res<Time>, mut commands: Commands, mut q: Query<TweenItem>) {
    let dt = time.delta_secs();
    for (e, mut tw, tf, bg, tc, shadow, mul, ts) in &mut q {
        let (v, done) = tw.step(dt);
        match tw.target {
            TweenTarget::Scale => {
                if let Some(mut m) = mul {
                    m.0 = v;
                } else if let Some(mut tf) = tf {
                    tf.scale = Vec2::splat(v);
                }
            }
            TweenTarget::TranslateX => {
                if let Some(mut tf) = tf {
                    tf.translation.x = Val::Px(v);
                }
            }
            TweenTarget::TranslateY => {
                if let Some(mut tf) = tf {
                    tf.translation.y = Val::Px(v);
                }
            }
            TweenTarget::TranslateXPercent => {
                if let Some(mut tf) = tf {
                    tf.translation.x = Val::Percent(v);
                }
            }
            TweenTarget::Rotation => {
                if let Some(mut tf) = tf {
                    tf.rotation = Rot2::degrees(v);
                }
            }
            TweenTarget::Alpha => {
                let base = *tw.base_alpha.get_or_insert_with(|| {
                    [
                        bg.as_ref().map_or(1.0, |b| b.0.alpha()),
                        tc.as_ref().map_or(1.0, |t| t.0.alpha()),
                        ts.as_ref().map_or(1.0, |t| t.color.alpha()),
                    ]
                });
                let v = v.clamp(0.0, 1.0);
                if let Some(mut bg) = bg {
                    bg.0.set_alpha(base[0] * v);
                }
                if let Some(mut tc) = tc {
                    tc.0.set_alpha(base[1] * v);
                }
                if let Some(mut ts) = ts {
                    ts.color.set_alpha(base[2] * v);
                }
            }
            TweenTarget::GlowAlpha => {
                if let Some(mut sh) = shadow {
                    let a = v.clamp(0.0, 1.0);
                    for s in sh.0.iter_mut() {
                        s.color.set_alpha(a);
                    }
                }
            }
        }
        if done {
            if tw.despawn_on_end {
                commands.entity(e).try_despawn();
            } else {
                commands.entity(e).try_remove::<Tween>();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn once_reaches_end() {
        let mut t = Tween::new(TweenTarget::Scale, 0.0, 10.0, 1.0, ease::linear);
        assert_eq!(t.step(0.5), (5.0, false));
        assert_eq!(t.step(0.6), (10.0, true));
    }

    #[test]
    fn delay_holds_from() {
        let mut t = Tween::new(TweenTarget::Alpha, 1.0, 0.0, 1.0, ease::linear).delay(0.5);
        assert_eq!(t.step(0.25), (1.0, false));
        let (v, _) = t.step(0.75);
        assert!((v - 0.5).abs() < 1e-5);
    }

    #[test]
    fn pingpong_returns() {
        let mut t = Tween::new(TweenTarget::GlowAlpha, 0.0, 1.0, 1.0, ease::linear)
            .repeat(Repeat::PingPong);
        let (a, _) = t.step(0.75);
        let (b, done) = t.step(1.0);
        assert!((a - 0.75).abs() < 1e-5 && (b - 0.25).abs() < 1e-5 && !done);
    }

    #[test]
    fn loop_wraps() {
        let mut t =
            Tween::new(TweenTarget::TranslateX, 0.0, -16.0, 0.4, ease::linear).repeat(Repeat::Loop);
        let (v, done) = t.step(0.5);
        assert!((v - -4.0).abs() < 1e-3 && !done);
    }
}
