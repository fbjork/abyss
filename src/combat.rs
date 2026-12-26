use super::*;
pub const NAMES: [&str; 4] = ["VEGA", "REEF", "LIN", "SATO"];
pub const COST: i32 = 4;
pub const HEALTH: u8 = 4;
pub const START: [Cell; 4] = [(-2, 3), (-2, 7), (3, 5), (-2, -5)];
#[derive(Clone, Copy)]
pub struct Member {
    pub loaded: bool,
    pub pos: Vec3,
    pub gait: crate::motion::Gait,
    pub cell: Cell,
    pub ap: i32,
    pub life: u8,
}
#[derive(Clone, Copy)]
pub struct Shot {
    pub from: Vec3,
    pub end: Vec3,
    pub elapsed: f32,
    pub flight: f32,
}
impl Game {
    pub fn target(&self) -> Vec3 {
        self.aliens[self.lock].center(self.time)
    }
    pub fn ready(&self) -> bool {
        self.path.is_empty() && self.shot.is_none() && self.strike.is_none() && self.living() > 0
    }
    pub fn cycle(&mut self) {
        if !self.ready() {
            return;
        }
        self.next_diver();
    }
    pub fn toggle_aim(&mut self) {
        if self.ready() && (self.aim || self.threats() > 0) {
            self.aim = !self.aim;
        }
    }
    pub fn kick(&self) -> f32 {
        self.shot.map_or(0., |s| (-s.elapsed * 13.).exp())
    }
    pub fn impact(&self) -> f32 {
        self.shot.map_or(0., |s| {
            if s.elapsed >= s.flight {
                (-(s.elapsed - s.flight) * 8.).exp()
            } else {
                0.
            }
        })
    }
    pub fn shoulder(&self, aspect: f32) -> (Mat4, Vec3) {
        let p = self.squad[self.active].pos;
        let head = p + diver::chest(self.active, 0.) + Vec3::Y * 0.794;
        let aim = self.target();
        let delta = aim - head;
        let forward = if delta.xz().length() < 0.85 {
            Vec3::Z
        } else {
            delta.normalize()
        };
        let right = forward.cross(Vec3::Y).normalize();
        let eye = head + right * 0.973 - forward * 1.29 + Vec3::Y * 0.065;
        // Widen the lens at close range to keep the guardian and the rifle in frame.
        let near = ((8. - head.distance(aim)) / 5.).clamp(0., 1.);
        let center = (aim - eye).normalize() - right * ((0.124 - 0.023 * near) * aspect.min(1.8))
            + Vec3::Y * (0.052 * self.kick() - 0.027);
        (
            Mat4::perspective_rh(0.564 + 0.24 * near, aspect, 0.42, 95.)
                * Mat4::look_to_rh(eye, center.normalize(), Vec3::Y),
            eye,
        )
    }
    pub fn shot_cost(&self) -> i32 {
        self.dive.map_or(COST, |d| d.cost)
            - (self.has(Project::Loader) && self.squad[self.active].loaded) as i32
    }
    pub fn fire(&mut self) {
        let unit = self.squad[self.active];
        if !self.aim || !self.ready() || self.threats() == 0 || unit.ap < self.shot_cost() {
            return;
        }
        let target = self.target();
        let from = diver::muzzle(unit.pos, self.active, self.time, target);
        let dir = (target - from).normalize_or_zero();
        let end = target - dir * (from.distance(target) * 0.5).min(0.53);
        self.squad[self.active].ap -= self.shot_cost();
        self.squad[self.active].loaded = false;
        self.notice = None;
        self.sounds.push(Cue::Rifle);
        self.shot = Some(Shot {
            from,
            end,
            elapsed: 0.,
            flight: (from.distance(end) / 24.).max(0.01),
        });
    }
    pub fn tick_shot(&mut self, dt: f32) {
        if let Some(s) = &mut self.shot {
            let before = s.elapsed;
            s.elapsed += dt;
            if before < s.flight && s.elapsed >= s.flight {
                let a = &mut self.aliens[self.lock];
                let bonus = self.tech & Project::Rifle.bit() != 0 && a.hp == a.max_hp;
                let exploit = match a.kind {
                    hostile::Species::Husk => Project::Bore.bit(),
                    hostile::Species::Siren => Project::Barbs.bit(),
                    _ => 0,
                };
                a.hp =
                    a.hp.saturating_sub(1 + bonus as u8 + (self.tech & exploit != 0) as u8);
                if a.hp == 0 {
                    if self.tech & Project::Siphon.bit() != 0 {
                        self.squad[self.active].ap += 2;
                    }
                    a.death = Some(self.time - (s.elapsed - s.flight));
                    self.sounds.push(Cue::Death(a.kind));
                }
            }
            let killed = self.aliens[self.lock].hp == 0;
            let landing = s.flight + hostile::FALL;
            if killed && before < landing && s.elapsed >= landing {
                self.sounds.push(Cue::Land);
            }
            if s.elapsed
                >= if killed {
                    landing + 0.36
                } else {
                    s.flight + 0.44
                }
            {
                self.shot = None;
                self.after_shot();
            }
        }
    }
    pub fn effects(&self, m: &mut mesh::Mesh) {
        let Some(s) = self.shot else { return };
        m.origin = Vec3::ZERO;
        m.yaw = 0.;
        m.kind = 8.;
        let dir = (s.end - s.from).normalize_or_zero();
        let t = s.elapsed - s.flight;
        if t < 0. {
            let tip = s.from.lerp(s.end, s.elapsed / s.flight);
            m.tube(tip - dir * 0.53, tip, 0.021, 0xffc059);
            m.pipe(tip - dir * 0.12, tip, 0.054, 0.003, 0xfff5c7, 8);
            m.bead(s.from, 0.108 * self.kick() + 0.009, 0xffdc83);
            for j in 0..22 {
                let p = tip.lerp(s.from, j as f32 / 22.);
                let d = vec3(m.rand() - 0.5, m.rand(), m.rand() - 0.5);
                m.bead(p + d * 0.085, 0.009, 0x77ebff)
            }
        } else if t < 0.44 {
            for _ in 0..68 {
                let d = vec3(m.rand() - 0.5, m.rand() - 0.4, m.rand() - 0.5).normalize_or_zero();
                let p = s.end + d * (0.15 + t * (1. + m.rand() * 2.5)) + Vec3::Y * t * t;
                let c = if m.rand() > 0.45 { 0xffba55 } else { 0x8afaff };
                m.tube(p, p + d * (0.14 - t * 0.25), 0.017 * (1. - t * 2.), c);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shell_lands_once_and_stays_on_floor() {
        for kind in [
            hostile::Species::Siren,
            hostile::Species::Knifefin,
            hostile::Species::Husk,
            hostile::Species::Warden,
            hostile::Species::Reaver,
        ] {
            let mut g = Game::new();
            g.aliens[0] = hostile::Alien::new(kind, 3., 1.);
            g.aliens[0].hp = 1;
            g.toggle_aim();
            g.fire();
            g.update(g.shot.unwrap().flight + 0.01);
            assert_eq!(g.sounds, [Cue::Rifle, Cue::Death(kind)]);
            assert_eq!(g.threats(), 0);
            g.update(hostile::FALL);
            assert_eq!(g.sounds.last(), Some(&Cue::Land));
            let shell = |game: &Game| {
                world::actors(game)
                    .v
                    .into_iter()
                    .filter(|v| v.kind == 5.)
                    .map(|v| v.p)
                    .collect::<Vec<_>>()
            };
            g.update(0.5);
            let positions = shell(&g);
            assert!(positions.len() > 100);
            let y = positions.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            assert!(y.abs() < 0.001);
            g.update(5.);
            assert_eq!(shell(&g), positions);
            assert_eq!(g.sounds.len(), 3);
        }
    }
    #[test]
    fn all_divers_can_move_and_cannot_stack() {
        for index in 0..4 {
            let mut g = Game::new();
            g.active = index;
            g.goal = (-2, 3);
            assert!(g.route().is_empty());
            g.goal = (0, 1);
            let cost = g.route().len() as i32;
            assert!((1..=12).contains(&cost), "{index}: {cost}");
            g.go();
            g.cycle();
            g.toggle_aim();
            assert_eq!(g.active, index);
            assert!(!g.aim);
            for _ in 0..600 {
                g.update(0.016)
            }
            assert_eq!(g.squad[index].pos, tile(0, 1));
            assert_eq!(g.squad[index].ap, 12 - cost);
            g.cycle();
            assert_eq!(g.squad[g.active].ap, 12);
        }
    }
    #[test]
    fn target_and_weapon_alignment() {
        let mut g = Game::new();
        g.toggle_aim();
        for i in 0..4 {
            for aspect in [1.25, 16. / 9., 2.4] {
                let target = g.camera(aspect).0.project_point3(g.target());
                assert!(
                    target.x.abs() < 0.8 && target.y.abs() < 0.6 && (0.0..1.).contains(&target.z)
                );
            }
            let p = g.squad[i].pos;
            let (yaw, pitch) = diver::angles(p, i, g.time, g.target());
            let dir = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch) * Vec3::Z;
            let muzzle = diver::muzzle(p, i, g.time, g.target());
            assert!(dir.dot((g.target() - muzzle).normalize()) > 0.99999);
            g.cycle();
        }
        assert_eq!(g.active, 0);
    }
    #[test]
    fn shots_cost_points_and_damage_once_on_arrival() {
        let mut g = Game::new();
        g.fire();
        assert!(g.shot.is_none());
        g.toggle_aim();
        for i in 0..3 {
            g.fire();
            g.fire();
            g.cycle();
            g.next();
            assert_eq!(g.active, 0);
            let flight = g.shot.unwrap().flight;
            g.update(flight * 0.8);
            assert_eq!(g.aliens[0].hp, HEALTH - i);
            g.update(flight * 0.25);
            assert_eq!(g.aliens[0].hp, HEALTH - i - 1);
            g.update(0.6);
        }
        assert_eq!(g.squad[0].ap, 0);
        g.fire();
        assert!(g.shot.is_none());
        g.cycle();
        assert!(g.aim);
        g.fire();
        g.update(2.);
        assert_eq!(g.aliens[0].hp, 0);
        assert!(!g.aim);
        assert_eq!(g.squad[1].ap, 8);
        g.toggle_aim();
        assert!(!g.aim);
        g.next();
        assert!(g.squad.iter().all(|u| u.ap == 12))
    }
}
