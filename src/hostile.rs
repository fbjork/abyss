// Swimmers cross low barricades. Armed walkers check each route for cover.
// Each alien selects a firing position and resolves one attack at a time.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Species {
    Siren,
    Knifefin,
    Husk,
    Warden,
    Reaver,
}
use Species::*;
impl Species {
    pub fn armed(self) -> bool {
        matches!(self, Warden | Reaver)
    }
    pub fn name(self) -> &'static str {
        match self {
            Siren => "SIREN",
            Knifefin => "KNIFEFIN",
            Husk => "HUSK",
            Warden => "WARDEN",
            Reaver => "REAVER",
        }
    }
    pub fn health(self) -> u8 {
        match self {
            Siren => HEALTH,
            Knifefin => 2,
            Husk => 3,
            Warden => 2,
            Reaver => 3,
        }
    }
    fn speed(self) -> f32 {
        match self {
            Siren => 2.8,
            Knifefin => 4.6,
            Husk => 2.2,
            Warden => 2.4,
            Reaver => 1.8,
        }
    }
    fn range(self) -> f32 {
        match self {
            Siren => 11.5,
            Knifefin => 2.15,
            Husk => 5.,
            Warden => 9.,
            Reaver => 7.,
        }
    }
    fn preferred(self) -> f32 {
        match self {
            Siren => 4.6,
            Knifefin => 1.48,
            Husk => 3.1,
            Warden => 5.8,
            Reaver => 4.,
        }
    }
    pub fn color(self) -> u32 {
        match self {
            Siren => 0xff7944,
            Knifefin => 0x6affef,
            Husk => 0xe587ff,
            Warden => 0x81ff49,
            Reaver => 0xff3965,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Alien {
    pub kind: Species,
    pub pos: Vec3,
    pub hp: u8,
    pub max_hp: u8,
    pub death: Option<f32>,
    pub yaw: f32,
    pub reacted: bool,
}
impl Alien {
    pub fn new(kind: Species, x: f32, z: f32) -> Self {
        Self {
            kind,
            pos: vec3(
                x,
                match kind {
                    Siren => 2.23,
                    Knifefin => 1.85,
                    Husk => 1.35,
                    Warden => 1.24,
                    Reaver => 1.24,
                },
                z,
            ),
            hp: kind.health(),
            max_hp: kind.health(),
            death: None,
            yaw: if kind.armed() && z > 2. { -1.4 } else { -0.94 },
            reacted: false,
        }
    }
    pub fn center(self, t: f32) -> Vec3 {
        self.pos
            + Vec3::Y
                * match self.kind {
                    Siren => 0.18 * t.sin(),
                    Knifefin => 0.14 * (t * 2.).sin(),
                    Husk => 0.06 * (t * 3.).sin(),
                    Warden => 0.,
                    Reaver => 0.,
                }
    }
}
pub fn wave(site: usize) -> Vec<Alien> {
    let (x, z) = [(6.88, -3.88), (-1.35, -3.85), (5.63, 1.66), (4.95, -3.55)][site];
    let mut group = vec![Alien::new(Siren, x, z)];
    match site {
        0 => group.extend([
            Alien::new(Knifefin, 3.6, 2.6),
            Alien::new(Warden, -1.65, -2.6),
        ]),
        1 => group.extend([Alien::new(Husk, 4.7, -1.6), Alien::new(Reaver, 3.8, 3.2)]),
        2 => group.extend([
            Alien::new(Knifefin, -2.6, -2.9),
            Alien::new(Warden, 2.7, -3.5),
            Alien::new(Reaver, -3.8, -1.2),
        ]),
        _ => group.extend([
            Alien::new(Reaver, -2.9, -2.7),
            Alien::new(Knifefin, 4.6, 2.3),
            Alien::new(Warden, 0.4, -3.2),
        ]),
    }
    group
}
pub const FALL: f32 = 0.86;
pub const MOVE: f32 = 0.60;
pub const HIT: f32 = 1.04;
const END: f32 = 1.56;
#[derive(Clone, Copy)]
pub struct Strike {
    pub attacker: usize,
    pub victim: usize,
    pub from: Vec3,
    pub to: Vec3,
    pub time: f32,
    pub damage: u8,
    pub counter: bool,
    pub cover: bool,
    pub in_range: bool,
}
impl Game {
    pub fn living(&self) -> usize {
        self.squad.iter().filter(|u| u.life > 0).count()
    }
    pub fn threats(&self) -> usize {
        self.aliens.iter().filter(|a| a.hp > 0).count()
    }
    pub fn select_next(&mut self) {
        for _ in 0..self.aliens.len() {
            self.lock = (self.lock + 1) % self.aliens.len();
            if self.aliens[self.lock].hp > 0 {
                break;
            }
        }
    }
    pub fn next_diver(&mut self) {
        for _ in 0..4 {
            self.active = (self.active + 1) % 4;
            if self.squad[self.active].life > 0 {
                break;
            }
        }
        self.goal = self.squad[self.active].cell;
    }
    // Test the horizontal projection of an attack against cover.
    pub fn covered(&self, from: Vec3, to: Vec3) -> bool {
        let delta = to.xz() - from.xz();
        let obstacles = self
            .dive
            .map_or(&[][..], |d| campaign::SITES[d.site].blocked);
        CRATES.iter().chain(obstacles).any(|&(x, z)| {
            let offset = tile(x, z).xz() - from.xz();
            let f = offset.dot(delta) / delta.length_squared().max(0.001);
            f > 0.
                && f < 1.
                && (offset - delta * f).length()
                    < if CRATES.contains(&(x, z)) { 0.79 } else { 0.57 }
        })
    }
    fn victim(&self, a: Alien) -> Option<usize> {
        self.squad
            .iter()
            .enumerate()
            .filter(|(_, u)| u.life > 0)
            .min_by_key(|(_, u)| {
                let distance = a.pos.xz().distance(u.pos.xz());
                // Predators favor nearby, wounded humans. Ranged species avoid cover.
                let protection = if a.kind != Knifefin && self.covered(a.pos, u.pos) {
                    1.6
                } else {
                    0.
                };
                ((distance + protection + u.life as f32 * 0.74) * 100.) as i32
            })
            .map(|(i, _)| i)
    }
    fn firing_position(&self, index: usize, person: usize, counter: bool) -> Vec3 {
        let a = self.aliens[index];
        let target = self.squad[person].pos;
        let speed = a.kind.speed()
            * if !a.kind.armed() && self.has(Project::Baffle) {
                0.75
            } else {
                1.
            }
            * if counter { 0.62 } else { 1. };
        let mut best = (f32::MAX, a.pos);
        // Sample rings instead of stepping directly toward a diver. This lets
        // shooters flank obstacles and melee hunters fan out around the squad.
        for i in 0..32 {
            let dir = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 32.);
            for step in 1..=5 {
                let p = a.pos + vec3(dir.x, 0., dir.y) * speed * step as f32 / 5.;
                if p.x < -4.3
                    || p.x > 6.9
                    || p.z < -4.6
                    || p.z > 4.8
                    || self
                        .aliens
                        .iter()
                        .enumerate()
                        .any(|(j, b)| j != index && b.hp > 0 && p.xz().distance(b.pos.xz()) < 1.7)
                    || self
                        .squad
                        .iter()
                        .any(|u| u.life > 0 && p.xz().distance(u.pos.xz()) < 1.15)
                {
                    continue;
                }
                if a.kind.armed()
                    && CRATES
                        .iter()
                        .chain(
                            self.dive
                                .map_or(&[][..], |d| campaign::SITES[d.site].blocked),
                        )
                        .any(|&(x, z)| {
                            let offset = tile(x, z).xz() - a.pos.xz();
                            let travel = p.xz() - a.pos.xz();
                            (offset
                                - travel
                                    * (offset.dot(travel) / travel.length_squared()).clamp(0., 1.))
                            .length()
                                < 0.86
                        })
                {
                    continue;
                }
                let range = p.xz().distance(target.xz());
                let cover = if a.kind != Knifefin && self.covered(p, target) {
                    1.35
                } else {
                    0.
                };
                let score = (range - a.kind.preferred()).abs() + cover - 0.08 * step as f32;
                if score < best.0 {
                    best = (score, p);
                }
            }
        }
        best.1
    }
    fn start_strike(&mut self, index: usize, victim: usize, counter: bool) {
        let a = self.aliens[index];
        let end = self.firing_position(index, victim, counter);
        let target = self.squad[victim].pos;
        let distance = end.xz().distance(target.xz());
        let range = a.kind.range()
            - if a.kind.armed() && self.has(Project::Jammer) {
                2.
            } else {
                0.
            };
        let cover = distance <= range && a.kind != Knifefin && self.covered(end, target);
        let power: u8 = if matches!(a.kind, Knifefin | Reaver) {
            3
        } else {
            2
        };
        let damage = if distance > range {
            0
        } else {
            power.saturating_sub(
                counter as u8 * (1 + self.has(Project::Decoy) as u8)
                    + (a.kind == Warden && self.has(Project::Weave)) as u8
                    + (a.kind == Knifefin && self.has(Project::Gel)) as u8
                    + cover as u8 * (1 + self.has(Project::Reaver) as u8)
                    + (a.kind == Husk && self.has(Project::Husk)) as u8,
            )
        };
        if a.pos.distance(end) > 0.01 {
            self.sounds.push(Cue::Glide(a.kind));
        }
        self.strike = Some(Strike {
            attacker: index,
            victim,
            from: a.pos,
            to: end,
            time: 0.,
            damage,
            counter,
            cover,
            in_range: distance <= range,
        });
        self.aim = false;
        self.notice = None;
        let dir = target - end;
        self.aliens[index].yaw = dir.x.atan2(dir.z);
    }
    // A fin can spend its one reaction on a diver passing within three metres.
    // Suspend the route during the attack, then resume only if the diver lives.
    pub fn ambusher(&self, p: Vec3) -> Option<usize> {
        self.aliens.iter().position(|a| {
            a.hp > 0
                && a.kind == Knifefin
                && !a.reacted
                && a.pos.xz().distance(p.xz()) <= if self.has(Project::Fin) { 2. } else { 3. }
        })
    }
    pub fn intercept(&mut self) {
        if let Some(i) = self.ambusher(self.squad[self.active].pos) {
            self.aliens[i].reacted = true;
            self.start_strike(i, self.active, true);
        }
    }
    pub fn after_shot(&mut self) {
        let a = &mut self.aliens[self.lock];
        if a.hp == 0 {
            self.aim = false;
            self.select_next();
        } else if self.dive.is_some() && !a.reacted {
            a.reacted = true;
            self.start_strike(self.lock, self.active, true);
        }
    }
    pub fn alien_turn(&mut self, first: usize) {
        if self.living() == 0 {
            return;
        }
        for i in first..self.aliens.len() {
            let a = self.aliens[i];
            if a.hp > 0 {
                if let Some(v) = self.victim(a) {
                    return self.start_strike(i, v, false);
                }
            }
        }
        self.turn += 1;
        let ap = self.base_ap();
        let max = self.max_life();
        let regen = self.has(Project::Regen) as u8;
        let boost = 2 * self.has(Project::Adrenal) as i32;
        for u in &mut self.squad {
            u.ap = if u.life > 0 {
                let extra = if u.life < max { boost } else { 0 };
                u.life = (u.life + regen).min(max);
                ap + extra
            } else {
                0
            };
        }
        for a in &mut self.aliens {
            a.reacted = false;
        }
    }
    pub fn tick_strike(&mut self, dt: f32) {
        if let Some((_, ttl)) = &mut self.notice {
            *ttl -= dt;
            if *ttl <= 0. {
                self.notice = None;
            }
        }
        let Some(mut s) = self.strike.take() else {
            return;
        };
        let prev = s.time;
        s.time += dt;
        let a = &mut self.aliens[s.attacker];
        if prev < MOVE && s.time >= MOVE && s.in_range {
            self.sounds.push(Cue::Strike(a.kind));
        }
        let f = (s.time / MOVE).min(1.);
        a.pos = s.from.lerp(s.to, f * f * (3. - 2. * f));
        let unit = &mut self.squad[s.victim];
        if a.kind == Knifefin && s.damage > 0 && s.time > MOVE {
            let lunge = (1. - (s.time - HIT).abs() / 0.35).max(0.);
            a.pos = s.to.lerp(unit.pos + Vec3::Y * 1.25, 0.74 * lunge);
        }
        if prev < HIT && s.time >= HIT {
            unit.life = unit.life.saturating_sub(s.damage);
            if unit.life == 0 {
                unit.ap = 0;
            }
        }
        if s.time < END {
            self.strike = Some(s);
            return;
        }
        a.pos = s.to;
        let dead = unit.life == 0;
        self.notice = Some((s, if dead { 3. } else { 1.6 }));
        if dead && self.active == s.victim {
            self.path.clear();
            self.next_diver();
        }
        if !s.counter {
            self.alien_turn(s.attacker + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn battle() -> Game {
        let mut g = Game::new();
        g.dive = Some(campaign::Dive {
            site: 0,
            found: 0,
            air: 4,
            cost: 4,
        });
        g.aliens = wave(0);
        g
    }
    #[test]
    fn armed_enemies_advance_and_fire_once() {
        for kind in [Warden, Reaver] {
            let mut g = battle();
            g.aliens = vec![Alien::new(kind, -2., -2.)];
            g.start_strike(0, 0, false);
            let attack = g.strike.unwrap();
            assert!(attack.in_range && attack.from != attack.to);
            g.update(MOVE);
            assert_eq!(g.sounds, [Cue::Glide(kind), Cue::Strike(kind)]);
            g.update(HIT);
            assert_eq!(g.squad[0].life, 4 - attack.damage);
            assert_eq!(g.sounds.len(), 2);
        }
    }
    #[test]
    fn armor_stops_a_husk_counter_without_silencing_it() {
        let mut g = battle();
        g.aliens = vec![Alien::new(Husk, -2., -1.)];
        g.tech = Project::Husk.bit();
        g.start_strike(0, 0, true);
        assert!(g.strike.unwrap().in_range);
        g.update(2.);
        assert_eq!(g.squad[0].life, 4);
        assert!(g.sounds.contains(&Cue::Strike(Husk)));
    }
    #[test]
    fn reaction_moves_then_hits_once_and_locks_controls() {
        let mut g = battle();
        g.active = 3;
        g.toggle_aim();
        g.fire();
        g.update(1.);
        let s = g.strike.unwrap();
        assert!(s.counter && s.damage > 0);
        assert_eq!(s.victim, 3);
        assert_ne!(s.from, s.to);
        g.cycle();
        g.next();
        g.toggle_aim();
        g.fire();
        assert_eq!(g.active, 3);
        assert!(!g.aim && g.shot.is_none());
        let turn = g.turn;
        g.update(MOVE * 0.5);
        assert_ne!(g.aliens[0].pos, s.from);
        assert_eq!(g.squad[3].life, 4);
        g.update(HIT - MOVE * 0.5 + 0.01);
        let life = g.squad[3].life;
        assert_eq!(life, 4 - s.damage);
        g.update(END);
        assert_eq!(life, g.squad[3].life);
        assert!(g.ready());
        g.toggle_aim();
        g.fire();
        g.update(1.);
        assert!(g.strike.is_none());
        g.next();
        for _ in 0..g.threats() {
            g.update(END + 0.01);
        }
        assert_eq!(g.turn, turn + 1);
        assert!(!g.aliens[0].reacted);
    }
    #[test]
    fn dead_shooter_is_replaced_and_never_targeted() {
        let mut g = battle();
        g.active = 3;
        g.squad[3].life = 1;
        g.toggle_aim();
        g.fire();
        g.update(1.);
        g.update(2.);
        assert_eq!(g.active, 0);
        assert_eq!(g.squad[3].life, 0);
        for _ in 0..3 {
            g.cycle();
        }
        assert_eq!(g.active, 0);
        assert_ne!(g.victim(g.aliens[0]), Some(3));
        g.next();
        g.update(2.);
        g.update(2.);
        assert_eq!(g.squad[3].ap, 0);
    }
    #[test]
    fn ambush_interrupts_a_route_and_death_cancels_it() {
        for hp in [1, 4] {
            let mut g = battle();
            g.squad[0].life = hp;
            g.aliens[1].pos = tile(-1, 2) + Vec3::Y * 1.85;
            g.goal = (-2, 1);
            g.go();
            for _ in 0..20 {
                g.update(0.1);
                if g.strike.is_some() {
                    break;
                }
            }
            assert!(g.strike.is_some());
            assert_eq!(g.squad[0].cell, (-2, 2));
            for _ in 0..40 {
                g.update(0.1);
            }
            assert!(g.ready());
            assert_eq!(g.squad[0].cell, if hp == 1 { (-2, 2) } else { (-2, 1) });
            assert_eq!(g.squad[0].life, hp.saturating_sub(2));
            assert_eq!(g.squad[1].cell, START[1]);
        }
    }
    #[test]
    fn targeting_and_reaction_indicator_follow_the_selected_alien() {
        let mut g = battle();
        let aspect = 16. / 9.;
        let center = g
            .camera(aspect)
            .0
            .project_point3(g.aliens[1].center(0.))
            .truncate();
        g.click(center, aspect);
        assert_eq!(g.lock, 1);
        assert!(g.aim);
        g.key(K::KeyT);
        assert_eq!(g.lock, 2);
        g.key(K::KeyT);
        assert_eq!(g.lock, 0);
        g.key(K::KeyT);
        assert_eq!(g.lock, 1);
        let p = g.aliens[1].pos;
        assert_eq!(g.ambusher(p), Some(1));
        g.fire();
        g.key(K::KeyT);
        g.update(1.);
        assert_eq!(g.lock, 1);
        assert_eq!(g.aliens[0].hp, 4);
        assert_eq!(g.aliens[1].hp, 1);
        assert_eq!(g.ambusher(p), None);
    }
    #[test]
    fn killing_shot_skips_reaction_and_switches_target() {
        let mut g = battle();
        g.aliens[0].hp = 1;
        g.toggle_aim();
        g.fire();
        g.update(2.);
        assert_eq!(g.lock, 1);
        assert!(g.ready() && !g.aim);
        g.next();
        assert_eq!(g.strike.unwrap().attacker, 1);
    }
    #[test]
    fn cover_checks_the_segment_and_melee_requires_range() {
        let mut g = battle();
        assert!(g.covered(tile(-2, 0), tile(2, 0)));
        assert!(!g.covered(tile(-2, 0), tile(-1, 0)));
        g.start_strike(1, 1, false);
        assert_eq!(g.strike.unwrap().damage, 0);
        g.start_strike(1, 2, false);
        assert_eq!(g.strike.unwrap().damage, 3);
    }
}
