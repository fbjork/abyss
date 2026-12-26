use super::*;
use mesh::Mesh;
const WHITE: u32 = 0xecf8fc;
const AQUA: u32 = 0x4effff;
const GOLD: u32 = 0xffbc4a;
const INK: u32 = 0x031522;
pub(crate) struct Panel<'a> {
    pub m: &'a mut Mesh,
    pub w: f32,
}
impl Panel<'_> {
    pub fn pos(&self, p: Vec2) -> Vec3 {
        vec3(p.x * 2. / self.w - 1., 1. - p.y / 450., 0.)
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32, alpha: f32) {
        self.m.kind = 10. + alpha;
        self.m.quad(
            self.pos(vec2(x + w * 0.5, y + h * 0.5)),
            vec3(w / self.w, 0., 0.),
            vec3(0., h / 900., 0.),
            c,
        )
    }
    pub fn line(&mut self, a: Vec2, b: Vec2, s: f32, c: u32) {
        let d = (b - a).normalize_or_zero();
        if d == Vec2::ZERO {
            return;
        }
        let p = self.pos((a + b) * 0.5);
        self.m.kind = 11.;
        self.m.quad(
            p,
            self.pos(b + d * s * 0.36) - p,
            self.pos(d.perp() * s * 0.5) - self.pos(Vec2::ZERO),
            c,
        )
    }
    pub fn label(&mut self, x: f32, y: f32, h: f32, space: f32, text: &str, c: u32) {
        for (i, ch) in text.chars().enumerate() {
            // Stroke paths on a three by five point lattice.
            let paths = match ch {
                'A' => "c315e 68",
                'B' => "0ce86 0258",
                'C' => "20ce",
                'D' => "0cdb510",
                'E' => "20ce 67",
                'F' => "20c 68",
                'G' => "20ce87",
                'H' => "0c 2e 68",
                'I' => "02 1d ce",
                'J' => "02ebdc9",
                '.' => "de",
                '-' => "68",
                'K' => "0c 26e",
                'L' => "0ce",
                'M' => "c072e",
                'N' => "c0e2",
                'O' => "02ec0",
                'P' => "c0286",
                'Q' => "02ec0 7e",
                'R' => "c0286 7e",
                'S' => "2068ec",
                'T' => "02 1d",
                'U' => "0ce2",
                'V' => "09db2",
                'W' => "0c7e2",
                'X' => "0e 2c",
                'Y' => "072 7d",
                'Z' => "02ce",
                '0' => "02ec0",
                '1' => "31d ce",
                '2' => "0286ce",
                '3' => "02ec 78",
                '4' => "068 2e",
                '5' => "2068ec",
                '6' => "20ce86",
                '7' => "02d",
                '8' => "02ec0 68",
                '9' => "8602ec",
                _ => "",
            };
            let pt = |b: char| {
                let j = b.to_digit(16).unwrap();
                vec2(
                    x + i as f32 * space + (j % 3) as f32 * h * 0.31,
                    y + (j / 3) as f32 * h * 0.25,
                )
            };
            for path in paths.split_whitespace() {
                for (a, b) in path.chars().zip(path.chars().skip(1)) {
                    self.line(pt(a), pt(b), (h * 0.13).max(1.94), c)
                }
            }
        }
    }
}
pub(super) fn overlay(m: &mut Mesh, g: &Game, vp: Mat4, aspect: f32) {
    let w = aspect * 900.;
    let mut u = Panel { m, w };
    let member = g.squad[g.active];
    let path = g.route();
    let ok = path.len() <= member.ap as usize;
    let ambush =
        ok && g.ready() && !g.aim && path.iter().any(|&(x, z)| g.ambusher(tile(x, z)).is_some());
    let col = if !ok {
        0xff7356
    } else if ambush {
        GOLD
    } else {
        AQUA
    };
    if !g.aim && g.ready() && !path.is_empty() {
        // Round the preview inside each cell. Movement still uses the exact tile centres.
        let mut p = member.pos;
        u.m.kind = 0.;
        for (index, &(x, y)) in path.iter().enumerate() {
            let q = tile(x, y);
            let prev = if index == 0 { p } else { (p + q) * 0.5 };
            let next = path
                .get(index + 1)
                .map_or(q, |&(a, b)| (q + tile(a, b)) * 0.5);
            let count = match (index == 0, index + 1 == path.len()) {
                (true, false) => 6,
                (false, true) => 2,
                _ => 4,
            };
            let point = |j: f32| {
                let t = j / count as f32;
                prev.lerp(q, t).lerp(q.lerp(next, t), t) + Vec3::Y * 0.036
            };
            for j in 0..count {
                u.m.tube(point(j as f32), point(j as f32 + 0.53), 0.031, col);
            }
            p = q
        }
        let ndc = vp.project_point3(p);
        let x = (1. + ndc.x) * w * 0.5;
        let y = (1. - ndc.y) * 450.;
        if ambush {
            u.rect(x - 68., y - 94., 136., 30., INK, 0.95);
            u.label(x - 57., y - 86., 12., 11., "AMBUSH RISK", GOLD);
        }
        u.rect(x - 34., y - 63., 68., 31., INK, 0.89);
        u.rect(x - 34., y - 63., 68., 1., col, 1.);
        u.rect(x - 1., y - 32., 2., 21., col, 0.93);
        u.label(
            x - 24.,
            y - 55.,
            14.,
            12.,
            &format!("{:2} AP", path.len()),
            WHITE,
        )
    }
    u.rect(0., 0., 288., 136., INK, 0.72);
    u.rect(25., 66., 238., 1., WHITE, 0.36);
    for row in 0..3 {
        let p = |i: f32| vec2(27. + i, 24. + row as f32 * 9. - (i * 0.144).sin() * 3.7);
        for j in 0..44 {
            u.line(p(j as f32), p(j as f32 + 1.), 3.5, WHITE)
        }
    }
    u.label(94., 21., 24., 36., "ABYSS", WHITE);
    u.rect(26., 82., 4., 15., AQUA, 1.);
    let site = &campaign::SITES[g.dive.map_or(0, |d| d.site)];
    u.label(43., 82., 14., 16., site.name, WHITE);
    u.rect(27., 111., 7., 7., GOLD, 1.);
    u.label(
        44.,
        109.,
        11.,
        11.,
        if g.threats() == 0 {
            "AREA CLEAR"
        } else {
            "KILL ALL ALIENS"
        },
        0xcee4ec,
    );
    u.rect(w - 239., 0., 239., 63., INK, 0.74);
    u.label(w - 214., 24., 14., 12., &format!("{} M", site.depth), WHITE);
    u.rect(w - 142., 20., 1., 24., AQUA, 0.6);
    u.label(
        w - 119.,
        25.,
        13.,
        13.,
        &format!("TURN {:02}", g.turn),
        WHITE,
    );
    if let Some(d) = g.dive {
        let n = d.found.count_ones();
        let air = d.air - g.turn + 1;
        u.rect(0., 136., 288., 90., INK, 0.84);
        u.label(
            26.,
            147.,
            13.,
            11.,
            &format!("PODS  {} OF {}", n, site.points.len()),
            AQUA,
        );
        u.label(
            26.,
            175.,
            12.,
            10.,
            &format!("AIR  {} TURN{} LEFT", air, if air == 1 { "" } else { "S" }),
            if air <= 1 { GOLD } else { WHITE },
        );
        u.label(26., 202., 11., 10., "ESC   PAUSE", WHITE);
        if !g.aim {
            for (i, &(x, y)) in site.points.iter().enumerate() {
                if d.found & (1 << i) != 0 {
                    continue;
                }
                let q = vp.project_point3(tile(x, y));
                let center = vec2((1. + q.x) * w * 0.5, (1. - q.y) * 450.);
                let r = 20. + (g.time * 3.).sin() * 3.;
                let mut p = center + Vec2::Y * r;
                for delta in [-Vec2::X, -Vec2::Y, Vec2::X, Vec2::Y] {
                    u.line(p, center + delta * r, 3., GOLD);
                    p = center + delta * r;
                }
                u.rect(center.x - 4., center.y - 4., 8., 8., GOLD, 1.);
            }
            for (i, a) in g.aliens.iter().enumerate() {
                if a.hp == 0 {
                    continue;
                }
                let q = vp.project_point3(a.center(g.time));
                let x = (1. + q.x) * w * 0.5;
                let y = ((1. - q.y) * 450. - 88.).max(68.);
                let color = if i == g.lock { GOLD } else { a.kind.color() };
                u.rect(x - 63., y, 126., 40., INK, 0.89);
                u.label(x - 54., y + 7., 12., 11., a.kind.name(), color);
                if !a.reacted {
                    u.rect(x + 41., y + 5., 5., 10., 0xff7956, 1.);
                    u.rect(x + 41., y + 18., 5., 4., 0xff7956, 1.);
                }
                for j in 0..a.max_hp {
                    let size = 111. / a.max_hp as f32;
                    u.rect(
                        x - 54. + size * j as f32,
                        y + 26.,
                        size - 3.,
                        7.,
                        if j < a.hp { 0xff6549 } else { 0x354a59 },
                        1.,
                    );
                }
            }
        }
        for (i, unit) in g.squad.iter().enumerate() {
            let y = 82. + i as f32 * 35.;
            let color = if unit.life == 0 {
                0xff725c
            } else if g.active == i {
                AQUA
            } else {
                WHITE
            };
            u.rect(w - 214., y, 214., 33., INK, 0.82);
            u.label(w - 202., y + 10., 13., 12., NAMES[i], color);
            if unit.life == 0 {
                u.label(w - 118., y + 10., 13., 12., "KIA", color);
            } else {
                for h in 0..g.max_life() {
                    u.rect(
                        w - 132. + 16. * h as f32,
                        y + 11.,
                        13.,
                        10.,
                        if h < unit.life { color } else { 0x43515b },
                        1.,
                    );
                }
                u.label(w - 47., y + 10., 12., 12., &format!("{:2}", unit.ap), WHITE);
            }
        }
        let (message, color) = if let Some(s) = g.strike.or(g.notice.map(|n| n.0)) {
            let a = g.aliens[s.attacker];
            let name = NAMES[s.victim];
            let text = if s.time < hostile::HIT {
                format!(
                    "{}   {} TO {}",
                    if s.counter { "COUNTER" } else { "ENEMY TURN" },
                    a.kind.name(),
                    name
                )
            } else if g.squad[s.victim].life == 0 {
                format!("{} KILLED BY {}", name, a.kind.name())
            } else if s.damage == 0 && s.cover {
                format!("{name}   COVER BLOCKED HIT")
            } else if s.damage == 0 && s.in_range {
                format!("{name}   ARMOR BLOCKED HIT")
            } else if s.damage == 0 {
                format!("{}   CLOSING IN", a.kind.name())
            } else {
                format!(
                    "{name}   -{} HP  {}",
                    s.damage,
                    if s.cover { "COVER" } else { "" }
                )
            };
            (text, 0xff8864)
        } else if g.aim {
            let a = g.aliens[g.lock];
            (
                format!(
                    "{}    {}",
                    a.kind.name(),
                    if a.hp == 0 {
                        "DOWN"
                    } else if a.reacted {
                        "REACTION SPENT"
                    } else {
                        "CAN COUNTER"
                    }
                ),
                GOLD,
            )
        } else if !d.complete() {
            ("RESCUE GOLD PODS".to_string(), GOLD)
        } else {
            (format!("{} ALIENS    A   AIM", g.threats()), GOLD)
        };
        let bw = message.len() as f32 * 13. + 44.;
        u.rect((w - bw) * 0.5, 17., bw, 42., INK, 0.89);
        u.label((w - bw) * 0.5 + 22., 31., 14., 13., &message, color);
        if g.threats() > 0 {
            u.rect(0., 228., 288., 58., INK, 0.82);
            u.label(26., 238., 12., 10., "T   NEXT ALIEN", WHITE);
            u.rect(26., 260., 4., 9., 0xff7956, 1.);
            u.rect(26., 272., 4., 4., 0xff7956, 1.);
            u.label(44., 263., 12., 10., "CAN COUNTER", 0xff8864);
        }
        if let Some(s) = g.strike {
            let p = vp.project_point3(g.squad[s.victim].pos + Vec3::Y * 1.15);
            let center = vec2((1. + p.x) * w * 0.5, (1. - p.y) * 450.);
            for j in 0..24 {
                let point =
                    |a: f32| center + Vec2::from_angle(a * std::f32::consts::TAU / 24.) * 52.;
                u.line(point(j as f32), point(j as f32 + 0.69), 3., 0xff643e);
            }
        }
    }
    u.rect(20., 799., 334., 80., INK, 0.86);
    u.rect(20., 799., 4., 80., AQUA, 1.);
    u.label(46., 817., 16., 18., NAMES[g.active], WHITE);
    u.label(46., 853., 10., 11., "HP", WHITE);
    for j in 0..g.max_life() {
        u.rect(
            82. + j as f32 * 23.,
            851.,
            19.,
            12.,
            if j < member.life { AQUA } else { 0x41606b },
            1.,
        )
    }
    u.label(246., 848., 15., 15., &format!("{:2} AP", member.ap), WHITE);
    u.rect(w - 176., 818., 153., 56., INK, 0.88);
    u.rect(w - 176., 818., 153., 2., GOLD, 1.);
    u.label(
        w - 155.,
        839.,
        14.,
        14.,
        if g.strike.is_some() {
            "HOSTILE"
        } else {
            "END TURN"
        },
        GOLD,
    );
    if g.aim && g.aliens[g.lock].hp > 0 {
        let ndc = vp.project_point3(g.target());
        let point = vec2((1. + ndc.x) * w * 0.5, (1. - ndc.y) * 450.);
        let hit = g.impact() > 0.;
        let color = if hit { GOLD } else { WHITE };
        for x in [-1., 1.] {
            for y in [-1., 1.] {
                let corner = point + vec2(x, y) * (43. + g.kick() * 11.);
                u.line(corner, corner - Vec2::X * x * 13., 2.6, color);
                u.line(corner, corner - Vec2::Y * y * 13., 2.6, color);
                if hit {
                    u.line(point + vec2(x, y) * 6., point + vec2(x, y) * 16., 3., GOLD);
                }
            }
        }
        u.rect(point.x - 2., point.y - 2., 4., 4., WHITE, 1.);
        let point = if g.aliens[g.lock].kind.armed() {
            let crown = vp.project_point3(g.target() + Vec3::Y * 1.25);
            vec2(
                point.x,
                (450. * (1. - crown.y) + 89.).clamp(206., point.y.max(206.)),
            )
        } else {
            point
        };
        u.rect(point.x - 47., point.y - 126., 94., 15., INK, 0.8);
        let max_hp = g.aliens[g.lock].max_hp;
        for i in 0..max_hp {
            u.rect(
                point.x - 43. + 88. / max_hp as f32 * i as f32,
                point.y - 122.,
                88. / max_hp as f32 - 3.,
                7.,
                if i < g.aliens[g.lock].hp {
                    0xff6949
                } else {
                    0x364553
                },
                1.,
            );
        }
        u.rect(point.x + 50., point.y - 130., 92., 24., INK, 0.78);
        u.label(
            point.x + 60.,
            point.y - 124.,
            13.,
            12.,
            if hit { "HIT" } else { "LOCKED" },
            color,
        );
    }
    if g.threats() == 0 && g.dive.is_none() {
        u.rect(w * 0.5 - 151., 38., 302., 44., INK, 0.86);
        u.label(w * 0.5 - 126., 53., 13., 13., "TARGET DOWN   R RESET", AQUA);
    }
    if w > 1090. {
        let x = w * 0.5 - 192.;
        u.rect(x, 818., 184., 56., INK, 0.88);
        u.rect(x, 818., 184., 2., AQUA, 1.);
        u.label(x + 21., 840., 13., 12., "TAB   NEXT", WHITE);
        let enabled = g.ready() && g.threats() > 0 && (!g.aim || member.ap >= g.shot_cost());
        let color = if enabled { GOLD } else { 0x95a4ab };
        u.rect(x + 192., 818., 192., 56., INK, 0.88);
        u.rect(x + 192., 818., 192., 2., color, 1.);
        let action = if g.threats() == 0 {
            "AREA CLEAR"
        } else if !g.aim {
            "A   AIM"
        } else if g.shot.is_some() {
            "FIRING"
        } else if member.ap < g.shot_cost() {
            "LOW AP"
        } else {
            if g.shot_cost() == 1 {
                "F  FIRE  1 AP"
            } else if g.shot_cost() == 2 {
                "F  FIRE  2 AP"
            } else if g.shot_cost() == 3 {
                "F  FIRE  3 AP"
            } else {
                "F  FIRE  4 AP"
            }
        };
        u.label(x + 213., 840., 13., 12., action, color);
        if g.aim {
            u.rect(x + 128., 778., 123., 30., INK, 0.83);
            u.label(x + 140., 788., 12., 11., "A   BACK", WHITE)
        }
    }
}
