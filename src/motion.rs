use glam::*;
use std::f32::consts::{PI, TAU};

fn wrap(a: f32) -> f32 {
    a.sin().atan2(a.cos())
}
fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

#[derive(Clone, Copy, Default)]
pub struct Gait {
    pub yaw: f32,
    pub twist: f32,
    pub look: f32,
    pub weight: f32,
    pub phase: f32,
    speed: f32,
}
impl Gait {
    pub fn new(yaw: f32) -> Self {
        Self {
            yaw,
            ..Self::default()
        }
    }
    pub fn offset(self, rest: Vec3) -> Vec3 {
        let sway = (TAU * self.phase).sin();
        rest.lerp(
            vec3(-0.043 * sway, 0.828 + 0.029 * sway * sway, 0.028),
            self.weight,
        )
    }
    pub fn foot(self, side: f32, stance: f32) -> Vec3 {
        // A stance lasts half a stride. The planted boot travels backwards
        // relative to the hips at precisely the diver's speed.
        let f = (self.phase + if side > 0. { 0.5 } else { 0. }).fract();
        let u = (f * 2. - 1.).max(0.);
        let z = if f < 0.5 {
            0.31 - f * 1.24
        } else {
            0.31 * (2. * ease(u) - 1.)
        };
        let lift = 0.156 * (PI * u).sin().powi(2);
        vec3(side * 0.19, 0.15, -stance * side)
            .lerp(vec3(side * 0.164, 0.15 + lift, z), self.weight)
    }
    // Return travel along the current path segment. A tight reversal pivots
    // before translating. The upper body anticipates the following corner.
    pub fn advance(&mut self, delta: Vec3, next: Option<Vec3>, dt: f32) -> f32 {
        let left = delta.length();
        let heading = delta.x.atan2(delta.z);
        let bend = next.map_or(0., |v| {
            wrap(v.x.atan2(v.z) - heading) * ease(1. - left / 0.62)
        });
        let error = wrap(heading - self.yaw);
        let remaining = wrap(error + 0.23 * bend);
        self.yaw = wrap(self.yaw + remaining.clamp(-4.5 * dt, 4.5 * dt));
        let turn = wrap(heading - self.yaw);
        let braking = if next.is_none() {
            (left * 10.).sqrt()
        } else {
            1.92
        };
        let target = 1.92_f32.min(braking)
            * (1. - 0.55 * bend.abs().min(1.))
            * (1. - ease((turn.abs() - 0.25) / 1.1));
        self.speed += (target - self.speed).clamp(-8. * dt, 6. * dt);
        let step = (self.speed * dt).min(left);
        self.phase = (self.phase + (step + 0.17 * remaining.abs().min(4.5 * dt)) / 1.24).fract();
        let end = if next.is_none() {
            ease((left - step) / 0.44)
        } else {
            1.
        };
        self.weight = (self.weight + dt * 4.).min(end);
        let sway = (TAU * self.phase).cos() * 0.09 * self.weight;
        let desired = (turn + bend * 0.55).clamp(-0.54, 0.54) + sway;
        self.twist += (desired - self.twist) * (1. - (-dt * 12.).exp());
        self.look +=
            ((turn + bend - self.twist).clamp(-0.43, 0.43) - self.look) * (1. - (-dt * 17.).exp());
        if next.is_none() && step >= left {
            *self = Self::new(heading);
        }
        step
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lead_with_upper_body_and_settle_facing_exit() {
        let mut gait = Gait::new(0.);
        let mut left = 1.2;
        for _ in 0..120 {
            if left <= 0. {
                break;
            }
            left -= gait.advance(Vec3::Z * left, Some(Vec3::X), 1. / 60.);
        }
        assert!(gait.yaw > 0. && gait.twist > 0. && gait.look > 0.);
        left = 1.2;
        for _ in 0..120 {
            left -= gait.advance(Vec3::X * left, None, 1. / 60.);
            if left <= 0. {
                break;
            }
        }
        assert_eq!(left, 0.);
        assert_eq!(gait.weight, 0.);
        assert!((gait.yaw - PI / 2.).abs() < 0.001);
    }
    #[test]
    fn shortest_arc_and_pivot_before_reverse() {
        let mut gait = Gait::new(PI - 0.04);
        gait.advance(vec3(-0.1, 0., -1.), None, 0.01);
        assert!(wrap(gait.yaw - PI + 0.04) > 0.);
        let mut back = Gait::new(0.);
        assert_eq!(back.advance(-Vec3::Z, None, 0.05), 0.);
        assert!(back.look.abs() > 0. && back.twist.abs() > 0.);
    }
    #[test]
    fn planted_boot_stays_fixed() {
        let mut g = Gait {
            weight: 1.,
            phase: 0.1,
            speed: 1.92,
            ..Default::default()
        };
        let start = g.foot(-1., 0.3);
        let d = g.advance(Vec3::Z, None, 0.1);
        assert!(start.distance(g.foot(-1., 0.3) + Vec3::Z * d) < 0.0001);
    }
}
