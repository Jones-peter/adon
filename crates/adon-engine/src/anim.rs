//! Pure-Rust frame-clock spring physics and continuous animations.
//!
//! Runs directly on the Rust engine thread so scrolling, springs, and pulse
//! indicators stay smooth at 60/120 Hz even when Python is busy.

use crate::scene::NodeId;
use std::collections::BTreeMap;

/// Spring physics parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringConfig {
    /// Spring stiffness constant.
    pub stiffness: f32,
    /// Damping coefficient.
    pub damping: f32,
    /// Simulated mass.
    pub mass: f32,
}

impl Default for SpringConfig {
    fn default() -> Self {
        Self { stiffness: 260.0, damping: 24.0, mass: 1.0 }
    }
}

/// Active spring interpolation state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringState {
    /// Current simulated value.
    pub value: f32,
    /// Current velocity.
    pub velocity: f32,
    /// Target value.
    pub target: f32,
    /// Physics configuration.
    pub config: SpringConfig,
}

impl SpringState {
    /// Creates a spring settled at `initial`.
    #[must_use]
    pub const fn new(initial: f32, config: SpringConfig) -> Self {
        Self { value: initial, velocity: 0.0, target: initial, config }
    }

    /// Advances the spring by `dt` seconds; returns `true` while still in motion.
    pub fn step(&mut self, dt: f32) -> bool {
        let clamped_dt = dt.clamp(0.0, 0.05);
        if clamped_dt == 0.0 {
            return (self.target - self.value).abs() > 0.001 || self.velocity.abs() > 0.001;
        }
        let displacement = self.value - self.target;
        let spring_force = -self.config.stiffness * displacement;
        let damping_force = -self.config.damping * self.velocity;
        let accel = (spring_force + damping_force) / self.config.mass.max(0.001);

        self.velocity += accel * clamped_dt;
        self.value += self.velocity * clamped_dt;

        if !self.value.is_finite() || !self.velocity.is_finite() {
            self.value = self.target;
            self.velocity = 0.0;
            return false;
        }

        if (self.target - self.value).abs() < 0.001 && self.velocity.abs() < 0.001 {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }
}

/// Manages active per-node spring animations and smooth continuous phase oscillators.
#[derive(Debug, Default)]
pub struct Animator {
    opacity_springs: BTreeMap<NodeId, SpringState>,
    elapsed_sec: f64,
}

impl Animator {
    /// Creates a new empty [`Animator`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets or retargets an opacity spring for `id`.
    pub fn animate_opacity(&mut self, id: NodeId, target: f32, config: SpringConfig) {
        let clamped = target.clamp(0.0, 1.0);
        self.opacity_springs
            .entry(id)
            .and_modify(|s| {
                s.target = clamped;
                s.config = config;
            })
            .or_insert_with(|| {
                let mut s = SpringState::new(if clamped > 0.5 { 0.0 } else { 1.0 }, config);
                s.target = clamped;
                s
            });
    }

    /// Advances all active springs by `dt` seconds and returns `(active_opacity_updates, pulse_phase)`.
    ///
    /// `pulse_phase` is a smooth `0.0..=1.0` triangle/cosine wave used by continuous busy indicators.
    pub fn tick(&mut self, dt: f32) -> (Vec<(NodeId, f32)>, f32) {
        self.elapsed_sec += f64::from(dt.clamp(0.0, 0.1));
        let mut updates = Vec::new();
        self.opacity_springs.retain(|&id, spring| {
            let active = spring.step(dt);
            updates.push((id, spring.value));
            active
        });

        let pulse = ((self.elapsed_sec * 3.0).cos() * 0.5 + 0.5) as f32;
        (updates, pulse)
    }

    /// Returns true if any finite spring animations remain active.
    #[must_use]
    pub fn has_active_springs(&self) -> bool {
        !self.opacity_springs.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_converges_cleanly_without_nan() {
        let mut spring = SpringState::new(0.0, SpringConfig::default());
        spring.target = 1.0;

        let mut active = true;
        for _ in 0..240 {
            active = spring.step(1.0 / 60.0);
            assert!(spring.value.is_finite());
        }
        assert!(!active);
        assert_eq!(spring.value, 1.0);
    }

    #[test]
    fn animator_ticks_springs_and_retires_settled_entries() {
        let mut anim = Animator::new();
        anim.animate_opacity(NodeId(5), 1.0, SpringConfig::default());
        assert!(anim.has_active_springs());

        let (first, _) = anim.tick(1.0 / 60.0);
        assert_eq!(first.len(), 1);
        for _ in 0..240 {
            anim.tick(1.0 / 60.0);
        }
        assert!(!anim.has_active_springs());
    }
}
