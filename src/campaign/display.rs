use super::*;
use crate::{hud::Panel, mesh::Mesh};
const WHITE: u32 = 0xe8f7fa;
const CYAN: u32 = 0x54f0e2;
const AMBER: u32 = 0xffbe59;
const DIM: u32 = 0x87b5c3;
const DARK: u32 = 0x04131f;
const BLUE: u32 = 0x0e3241;
const STEEL: u32 = 0x2c5969;
struct Button {
    rect: [f32; 4],
    text: String,
    action: Action,
    primary: bool,
}
impl Button {
    fn hit(&self, p: Vec2) -> bool {
        let [x, y, w, h] = self.rect;
        p.x >= x && p.x < x + w && p.y >= y && p.y < y + h
    }
}
fn ring(u: &mut Panel, p: Vec2, r: f32, color: u32, width: f32) {
    for i in 0..64 {
        let v = |j: i32| p + Vec2::from_angle(j as f32 * std::f32::consts::TAU / 64.) * r;
        u.line(v(i), v(i + 1), width, color);
    }
}
fn node(p: Project) -> [f32; 4] {
    use Project::*;
    let (col, row) = match research::PROJECTS[p.slot()] {
        Siren => (0., 0.5),
        Fin => (1., 0.),
        Husk => (1., 1.),
        Warden => (2., 0.),
        Reaver => (2., 1.),
        Rifle => (3., 0.),
        Lance => (3., 1.),
        _ => unreachable!(),
    };
    [72. + 386. * col, 235. + 290. * row, 298., 233.]
}
fn emblem(u: &mut Panel, p: Project, o: Vec2, c: u32) {
    use Project::*;
    let mut path = |points: &[(i16, i16)], w: f32| {
        let v = |(x, y): (i16, i16)| o + vec2(x as f32, y as f32);
        for pair in points.windows(2) {
            u.line(v(pair[0]), v(pair[1]), w, c);
        }
    };
    match p {
        Drills => {
            for y in [-15, 4, 23] {
                path(&[(-23, y), (0, y - 12), (23, y)], 4.);
            }
        }
        Fins => {
            for s in [-1, 1] {
                path(
                    &[
                        (5 * s, -22),
                        (13 * s, -29),
                        (19 * s, -18),
                        (17 * s, -8),
                        (28 * s, 23),
                        (6 * s, 28),
                        (5 * s, -22),
                    ],
                    3.,
                );
            }
        }
        Trauma => path(
            &[
                (-10, -28),
                (10, -28),
                (10, -10),
                (28, -10),
                (28, 10),
                (10, 10),
                (10, 28),
                (-10, 28),
                (-10, 10),
                (-28, 10),
                (-28, -10),
                (-10, -10),
                (-10, -28),
            ],
            4.,
        ),
        Rescue => {
            for i in [-1, 1] {
                for j in [-1, 1] {
                    path(&[(10 * i, 10 * j), (20 * i, 20 * j)], 7.);
                }
            }
            ring(u, o, 28., c, 3.);
            ring(u, o, 14., c, 3.);
        }
        Triage => {
            path(
                &[
                    (-31, 0),
                    (-16, 0),
                    (-9, -14),
                    (0, 18),
                    (10, -24),
                    (17, 0),
                    (32, 0),
                ],
                4.,
            );
        }
        Adrenal => {
            path(
                &[
                    (6, -31),
                    (-23, 6),
                    (-4, 6),
                    (-9, 30),
                    (23, -8),
                    (3, -8),
                    (6, -31),
                ],
                4.,
            );
        }
        Regen => {
            for j in [-1, 1] {
                path(
                    &[(-14 * j, -28), (-14 * j, -16), (14 * j, 16), (14 * j, 28)],
                    3.,
                );
            }
            for y in [-22, 22] {
                path(&[(-14, y), (14, y)], 3.);
            }
        }
        Loader => {
            for x in [-16, 0, 16] {
                path(
                    &[
                        (x - 5, 19),
                        (x - 5, -11),
                        (x, -23),
                        (x + 5, -11),
                        (x + 5, 19),
                        (x - 5, 19),
                    ],
                    3.,
                );
            }
        }
        Bore => {
            path(
                &[
                    (-13, 25),
                    (-13, -10),
                    (-6, -24),
                    (0, -16),
                    (6, -24),
                    (13, -10),
                    (13, 25),
                    (-13, 25),
                ],
                4.,
            );
            path(&[(-12, 12), (12, 12)], 4.);
        }
        Weave => {
            for s in [-1, 1] {
                for y in [-13, 0, 13] {
                    path(&[(-18, y + 16 * s), (18, y - 16 * s)], 3.);
                }
            }
        }
        Barbs => {
            path(&[(0, 29), (0, -30)], 4.);
            for y in [-12, 1, 14] {
                path(&[(-18, y), (0, y - 17), (18, y)], 4.);
            }
        }
        Gel => {
            path(
                &[
                    (0, -30),
                    (-17, 0),
                    (-16, 15),
                    (-9, 23),
                    (0, 26),
                    (9, 23),
                    (16, 15),
                    (17, 0),
                    (0, -30),
                ],
                4.,
            );
            path(&[(-9, 6), (-7, 13), (0, 17)], 3.);
        }
        Siphon => {
            for y in [-18, -6, 6, 18] {
                path(
                    &[
                        (-22, y),
                        (-13, y - 6),
                        (13, y - 6),
                        (22, y),
                        (13, y + 6),
                        (-13, y + 6),
                        (-22, y),
                    ],
                    3.,
                );
            }
        }
        Decoy => {
            path(&[(0, 25), (0, -26), (-10, -12), (10, -12), (0, -26)], 3.);
            for x in [-18, 18] {
                ring(u, o + vec2(x as f32, 9.), 10., c, 3.);
            }
        }
        Cells => {
            path(
                &[(-16, -22), (16, -22), (16, 26), (-16, 26), (-16, -22)],
                4.,
            );
            for y in [-12, 0, 12, -28] {
                path(&[(-8, y), (8, y)], 4.);
            }
        }
        Refine => {
            path(
                &[
                    (-30, -9),
                    (-14, -23),
                    (14, -23),
                    (30, -9),
                    (0, 24),
                    (-30, -9),
                    (30, -9),
                ],
                4.,
            );
            path(&[(-10, -9), (0, 24), (10, -9), (0, -22), (-10, -9)], 3.);
        }
        Scrub => {
            for s in [-1, 1] {
                path(
                    &[
                        (0, -28),
                        (0, -9),
                        (10 * s, -17),
                        (24 * s, 1),
                        (24 * s, 18),
                        (6 * s, 23),
                        (6 * s, -9),
                    ],
                    3.,
                );
            }
        }
        Drones => {
            path(&[(-19, 0), (19, 0), (0, 18), (-19, 0)], 4.);
            for x in [-18., 18.] {
                ring(u, o + vec2(x, -6.), 12., c, 3.);
            }
        }
        Baffle => {
            for (x, y, r) in [(-13., 9., 13.), (14., -2., 10.), (-6., -19., 7.)] {
                ring(u, o + vec2(x, y), r, c, 3.);
            }
        }
        Array => {
            path(&[(0, 0), (21, -21)], 4.);
            for r in [9., 19., 29.] {
                ring(u, o, r, c, 2.5);
            }
        }
        Jammer => {
            for s in [-1, 1] {
                for x in [12, 24] {
                    path(&[(s * x, -18), (s * (x + 6), 0), (s * x, 18)], 3.);
                }
            }
            path(&[(-18, 28), (18, -28)], 4.);
        }
        Siren => {
            for i in -2i16..=2 {
                let x = i * 10;
                let h = 30 - i.abs() * 5;
                path(&[(x - 3, -h), (x + 3, -8), (x - 3, 8), (x + 2, h)], 4.);
            }
        }
        Fin => {
            path(
                &[
                    (-34, 0),
                    (-16, -14),
                    (0, -18),
                    (16, -14),
                    (34, 0),
                    (16, 14),
                    (0, 18),
                    (-16, 14),
                    (-34, 0),
                ],
                3.,
            );
            path(&[(-21, -22), (0, -30), (21, -22)], 3.);
            ring(u, o, 11., c, 3.);
            u.line(o - Vec2::Y * 6., o + Vec2::Y * 6., 4., c);
        }
        Husk => {
            for i in 0..3 {
                let y = i * 16;
                path(
                    &[
                        (-28, -22 + y),
                        (0, -9 + y),
                        (28, -22 + y),
                        (24, -11 + y),
                        (0, y),
                        (-24, -11 + y),
                        (-28, -22 + y),
                    ],
                    3.,
                );
            }
        }
        Warden => {
            path(&[(-22, 24), (-13, -6), (16, -24), (6, 8), (-22, 24)], 3.);
            path(&[(-15, 16), (12, -17)], 3.);
            ring(u, o + vec2(-22., 24.), 6., c, 3.);
            ring(u, o + vec2(16., -24.), 6., c, 3.);
        }
        Reaver => {
            path(
                &[
                    (0, -30),
                    (27, -18),
                    (22, 8),
                    (0, 30),
                    (-22, 8),
                    (-27, -18),
                    (0, -30),
                ],
                4.,
            );
            path(&[(-23, -14), (0, 4), (23, -14)], 3.);
            path(&[(0, -27), (0, 27)], 3.);
        }
        Rifle => {
            path(
                &[
                    (-34, 18),
                    (-15, -1),
                    (-18, -5),
                    (-6, -17),
                    (1, -11),
                    (21, -29),
                    (28, -22),
                    (8, -4),
                    (12, 1),
                    (-4, 15),
                    (-11, 9),
                    (-27, 27),
                    (-34, 18),
                ],
                3.,
            );
            path(&[(-8, 13), (5, 25), (10, 20), (1, 11)], 4.);
            path(&[(5, -2), (-4, 6)], 4.);
        }
        Lance => {
            path(&[(-28, 28), (20, -20)], 5.);
            path(
                &[(-8, -2), (7, -19), (30, -30), (19, -7), (2, 8), (-8, -2)],
                3.,
            );
            path(&[(-28, 7), (-7, 28)], 4.);
        }
    }
}

fn signals(u: &mut Panel, time: f32) {
    let (cx, cy, r, meridian) = crate::globe(time);
    for (i, (lat, lon, name)) in [
        (46_f32, -35_f32, "01  NORTH ATLANTIC"),
        (21., -63., "02  PUERTO RICO"),
        (-11., -14., "03  ASCENSION"),
        (-44., -39., "04  SOUTH ATLANTIC"),
    ]
    .into_iter()
    .enumerate()
    {
        let lat = lat.to_radians();
        let x = (lon.to_radians() - meridian).sin() * lat.cos();
        let p = vec2(cx + x * r, cy - r * lat.sin());
        let q = p + vec2(34., -34.);
        let red = 0xff6446;
        let wave = (time * 0.54 + i as f32 * 0.27).fract();
        ring(u, p, 13. + wave * 18., red, 2.6 - 2. * wave);
        ring(u, p, 10., red, 2.5);
        u.rect(p.x - 4., p.y - 4., 8., 8., 0xff9473, 1.);
        u.line(p + vec2(9., -9.), q, 1.8, red);
        let width = 18. + name.len() as f32 * 11.;
        let left = q.x;
        u.rect(left, q.y - 25., width, 25., DARK, 0.94);
        u.rect(left, q.y, width, 2., red, 1.);
        u.label(left + 9., q.y - 19., 12., 11., name, WHITE);
    }
    u.label(915., 852., 13., 13., "04   ALIEN BASES DETECTED", 0xff8763);
}

fn paragraph(u: &mut Panel, x: f32, y: f32, width: usize, text: &str) {
    let mut line = String::new();
    let mut y = y;
    for word in text.split_whitespace() {
        if line.len() + word.len() + 1 > width {
            u.label(x, y, 16., 13., &line, WHITE);
            line.clear();
            y += 32.;
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    u.label(x, y, 16., 13., &line, WHITE);
}
fn pad(i: usize) -> [f32; 4] {
    [
        125. + (i % 3) as f32 * 262.,
        224. + (i / 3) as f32 * 176.,
        224.,
        140.,
    ]
}
fn music_hit(p: Vec2) -> bool {
    (112.0..543.0).contains(&p.x) && (744.0..793.0).contains(&p.y)
}
fn scale(aspect: f32) -> Vec2 {
    let ratio = aspect * 9. / 16.;
    vec2((1. / ratio).min(1.), ratio.min(1.))
}
impl Campaign {
    fn buttons(&self) -> Vec<Button> {
        use Action as A;
        let mut buttons = vec![];
        let mut add = |rect, text: &str, action, primary| {
            buttons.push(Button {
                rect,
                text: text.to_string(),
                action,
                primary,
            })
        };
        match self.screen {
            Title => {
                if self.started {
                    add([114., 531., 436., 72.], "CONTINUE", A::Resume, true);
                }
                add(
                    [114., if self.started { 620. } else { 531. }, 436., 72.],
                    "NEW CAMPAIGN",
                    A::New,
                    !self.started,
                );
            }
            Difficulty => {
                for (i, level) in [Level::Easy, Level::Normal, Level::Hard]
                    .into_iter()
                    .enumerate()
                {
                    add(
                        [114., 271. + i as f32 * 126., 510., 68.],
                        &format!("{}   {}", i + 1, level.name()),
                        A::Start(level),
                        level == Level::Normal,
                    );
                }
                add([114., 701., 194., 56.], "BACK", A::Title, false);
            }
            Chart | Base | Lab => {
                add(
                    [708., 34., 198., 56.],
                    "RESEARCH",
                    A::Lab,
                    self.screen == Lab,
                );
                add(
                    [918., 34., 180., 56.],
                    "MAP",
                    A::Chart,
                    self.screen == Chart,
                );
                add(
                    [1110., 34., 180., 56.],
                    "BASE",
                    A::Base,
                    self.screen == Base,
                );
                add([1302., 34., 200., 56.], "MENU", A::Title, false);
                if self.screen == Lab {
                    for (i, name) in research::TABS.into_iter().enumerate() {
                        add(
                            [72. + i as f32 * 219., 147., 205., 54.],
                            name,
                            A::Tree(i),
                            i == self.tree,
                        );
                    }
                    for p in research::TREES[self.tree] {
                        if self.station.available(p) {
                            add(node(p), "", A::Study(p), false);
                        }
                    }
                } else if self.screen == Chart {
                    for (i, s) in SITES.iter().enumerate() {
                        add(
                            [s.pos.0 - 76., s.pos.1 - 46., 152., 110.],
                            "",
                            A::Site(i),
                            false,
                        );
                    }
                    add([75., 615., 208., 124.], "", A::Base, false);
                    if self.station.lock(self.site).is_none() {
                        add([1102., 735., 408., 72.], "DEPLOY", A::Deploy, true);
                    } else if self.station.done == 15 {
                        add([1102., 735., 408., 72.], "MAIN MENU", A::Title, true);
                    } else if self.site == 3 && self.station.done == 7 {
                        add([1102., 735., 408., 72.], "OPEN BASE", A::Base, true);
                    }
                } else {
                    for i in 0..9 {
                        add(pad(i), "", A::Slot(i), false);
                    }
                    match self.station.rooms[self.slot] {
                        EMPTY => {
                            for (j, (name, price, _)) in MODULES.iter().enumerate() {
                                let k = j as u8 + 1;
                                if self.station.modify(self.slot, k).is_ok() {
                                    add(
                                        [1090., 268. + j as f32 * 104., 430., 54.],
                                        &format!("{name}    {price}"),
                                        A::Module(k),
                                        false,
                                    );
                                }
                            }
                        }
                        HUB => {}
                        k => {
                            if self.station.modify(self.slot, k).is_ok() {
                                add(
                                    [1090., 536., 430., 60.],
                                    &format!("RECYCLE    {} ALLOY", MODULES[k as usize - 1].1),
                                    A::Module(k),
                                    false,
                                );
                            }
                        }
                    }
                }
            }
            Diving => {}
            _ => {
                let (first, second) = match self.screen {
                    Paused => (("RESUME", A::Resume), ("ABORT TO MAP", A::Chart)),
                    Lost | Wiped => (("RETRY", A::Retry), ("RETURN TO MAP", A::Chart)),
                    Confirm => (("REPLACE SAVE", A::New), ("CANCEL", A::Title)),
                    _ => (("RETURN TO MAP", A::Chart), ("BASE", A::Base)),
                };
                add([418., 609., 365., 68.], first.0, first.1, true);
                add([804., 609., 365., 68.], second.0, second.1, false);
            }
        }
        buttons
    }
    fn pointer(cursor: Vec2, aspect: f32) -> Vec2 {
        let p = cursor / scale(aspect);
        vec2(800. * (1. + p.x), 450. * (1. - p.y))
    }
    pub fn click(&mut self, g: &mut Game, cursor: Vec2, aspect: f32) {
        if self.screen == Diving {
            return g.click(cursor, aspect);
        }
        let p = Self::pointer(cursor, aspect);
        if self.screen == Title && music_hit(p) {
            self.muted = !self.muted;
            return;
        }
        if let Some(b) = self.buttons().iter().find(|b| b.hit(p)) {
            self.act(b.action, g);
        }
    }
    pub fn overlay(&self, m: &mut Mesh, cursor: Vec2, aspect: f32, game: &Game) {
        let time = game.time;
        let start = m.v.len();
        let u = &mut Panel { m, w: 1600. };
        let p = Self::pointer(cursor, aspect);
        match self.screen {
            Title => {
                for i in 0..160 {
                    u.rect(
                        i as f32 * 10.,
                        0.,
                        10.,
                        900.,
                        DARK,
                        (1.16 - i as f32 / 78.).clamp(0., 0.76),
                    );
                }
                signals(u, time);
                for j in 0..3 {
                    let point = |i: f32| {
                        vec2(
                            114. + i,
                            192. + j as f32 * 14. - (i * 0.079 + time).sin() * 6.,
                        )
                    };
                    for i in 0..80 {
                        u.line(point(i as f32), point(i as f32 + 1.), 4., CYAN);
                    }
                }
                u.label(227., 198., 17., 16., "NEREID    390 M", WHITE);
                u.rect(116., 739., 427., 1., STEEL, 1.);
                for i in 0..27 {
                    let h = if self.muted {
                        2.
                    } else {
                        4. + 21.
                            * (time * 3. + i as f32 * 0.41).sin().abs()
                            * (i as f32 * 0.91).cos().abs()
                    };
                    u.rect(116. + i as f32 * 5., 772. - h * 0.5, 2., h, CYAN, 0.88);
                }
                u.label(
                    280.,
                    766.,
                    13.,
                    12.,
                    if self.muted {
                        "M   MUSIC OFF"
                    } else {
                        "M   MUSIC ON"
                    },
                    if music_hit(p) { WHITE } else { DIM },
                );
                // Large stencil lettering for the title.
                let letters: [&[(f32, f32)]; 4] = [
                    &[(0., 106.), (34., 0.), (43., 0.), (77., 106.)],
                    &[
                        (0., 106.),
                        (0., 0.),
                        (58., 0.),
                        (74., 15.),
                        (74., 39.),
                        (58., 51.),
                        (77., 66.),
                        (77., 92.),
                        (61., 106.),
                        (0., 106.),
                    ],
                    &[(0., 0.), (38., 54.), (76., 0.)],
                    &[
                        (76., 0.),
                        (14., 0.),
                        (0., 14.),
                        (0., 39.),
                        (15., 53.),
                        (61., 53.),
                        (76., 67.),
                        (76., 92.),
                        (62., 106.),
                        (0., 106.),
                    ],
                ];
                for i in 0..5 {
                    let origin = vec2(121. + 124. * i as f32, 280.);
                    let stroke = |u: &mut Panel, a: (f32, f32), b: (f32, f32)| {
                        u.line(origin + Vec2::from(a), origin + Vec2::from(b), 12., WHITE)
                    };
                    for pair in letters[i.min(3)].windows(2) {
                        stroke(u, pair[0], pair[1]);
                    }
                    match i {
                        0 => stroke(u, (16., 67.), (60., 67.)),
                        1 => stroke(u, (18., 51.), (58., 51.)),
                        2 => stroke(u, (38., 54.), (38., 106.)),
                        _ => {}
                    }
                }
                u.label(118., 436., 23., 29., "THE NINTH BELL", CYAN);
                u.label(
                    116.,
                    803.,
                    14.,
                    14.,
                    if self.started {
                        "ENTER   CONTINUE      ESC   QUIT"
                    } else {
                        "ENTER   START      ESC   QUIT"
                    },
                    WHITE,
                );
            }
            Difficulty => {
                u.rect(0., 0., 710., 900., DARK, 0.91);
                u.label(114., 121., 16., 15., "NEW CAMPAIGN", CYAN);
                u.label(114., 171., 37., 34., "DIFFICULTY", WHITE);
                for (i, msg) in [
                    "ALIENS LOSE 1 HP    EXTRA AIR TURN",
                    "STANDARD HEALTH AND AIR",
                    "ALIENS GAIN 1 HP    STANDARD AIR",
                ]
                .iter()
                .enumerate()
                {
                    u.label(116., 357. + i as f32 * 126., 15., 14., msg, DIM);
                }
                u.label(344., 721., 14., 13., "ENTER   NORMAL", CYAN);
            }
            Base | Chart | Lab => {
                u.rect(0., 0., 1600., 900., DARK, 1.);
                if self.screen == Chart {
                    u.rect(0., 119., 1047., 715., WHITE, 2.);
                    self.chart(u, time, p);
                } else if self.screen == Lab {
                    self.lab(u, p);
                } else {
                    self.base(u, p);
                }
                u.rect(0., 116., 1600., 2., STEEL, 1.);
                u.label(75., 36., 29., 36., "ABYSS", WHITE);
                u.label(76., 83., 12., 12., self.station.level.name(), CYAN);
                for (i, (name, value)) in [
                    ("ALLOY", self.station.alloy.to_string()),
                    ("FREE POWER", self.station.power().to_string()),
                ]
                .iter()
                .enumerate()
                {
                    let x = 348. + i as f32 * 177.;
                    u.label(x, 32., 13., 11., name, DIM);
                    u.label(x, 62., 22., 19., value, WHITE);
                }
                u.rect(0., 835., 1600., 2., STEEL, 1.);
                u.label(
                    74.,
                    860.,
                    14.,
                    12.,
                    if self.screen == Lab {
                        "TAB   BRANCH     1 TO 7   STUDY     B   BASE     M   MAP"
                    } else if self.screen == Base {
                        "SELECT A BAY    BUILD OR RECYCLE    M   MAP"
                    } else {
                        "SELECT A SITE    ENTER   DEPLOY    B   BASE"
                    },
                    DIM,
                );
                if !self.error {
                    u.label(1280., 860., 14., 12., "CHECKPOINT SAVED", CYAN);
                }
            }
            Diving => {}
            _ => {
                u.rect(0., 0., 1600., 900., DARK, 0.63);
                u.rect(352., 165., 896., 570., DARK, 0.96);
                u.rect(352., 165., 896., 4., CYAN, 1.);
                let (title,body)=match self.screen{
                    Paused=>("DIVE PAUSED","RESUME THE DIVE OR ABORT TO CHANGE YOUR LOADOUT. PRESS R TO RESTART THIS DIVE."),
                    Confirm=>("NEW CAMPAIGN","STARTING AGAIN REPLACES THE PREVIOUS CAMPAIGN AND ALL BASE MODULES."),
                    Wiped=>("SQUAD LOST","NO DIVERS SURVIVED THE ASSAULT. USE CRATES TO REDUCE RANGED DAMAGE AND KILL KNIFEFINS BEFORE THEY CLOSE."),
                    Lost=>("OUT OF AIR","THE TEAM SURFACED EMPTY HANDED. TRY SPLITTING THE ROUTE BETWEEN DIVERS OR BUILD AN AIR PLANT."),
                    _=>(if self.station.done==15{"ALL NINE HOME"}else{"CREW RESCUED"},SITES[self.site].log)
                };
                u.label(419., 237., 16., 17., "NEREID    CREW LOG", CYAN);
                u.label(419., 300., 34., 36., title, WHITE);
                paragraph(u, 419., 390., 56, body);
                if matches!(self.screen, Report | Lost | Wiped) {
                    let losses = game
                        .squad
                        .iter()
                        .enumerate()
                        .filter(|(_, u)| u.life == 0)
                        .map(|(i, _)| NAMES[i])
                        .collect::<Vec<_>>();
                    let (status, color) = if losses.is_empty() {
                        ("ALL DIVERS ALIVE".to_owned(), CYAN)
                    } else {
                        (format!("KIA   {}", losses.join("   ")), 0xff8864)
                    };
                    u.label(419., 493., 15., 14., &status, color);
                }
                if self.screen == Report {
                    u.label(
                        419.,
                        538.,
                        17.,
                        15.,
                        &format!(
                            "{} ALLOY    6 RP    {} RECOVERIES    L   RESEARCH",
                            self.reward(),
                            research::recover(&game.aliens).count_ones()
                        ),
                        AMBER,
                    );
                }
            }
        }
        for b in self.buttons() {
            if b.text.is_empty() {
                continue;
            }
            let [x, y, w, h] = b.rect;
            let hover = b.hit(p);
            let fill = if hover {
                WHITE
            } else if b.primary {
                CYAN
            } else {
                BLUE
            };
            if self.screen == Title {
                u.rect(x, y, w, h, if hover { CYAN } else { DARK }, 0.91);
                u.rect(x, y, 4., h, if hover { WHITE } else { CYAN }, 1.);
                u.rect(x, y + h - 1., w, 1., STEEL, 1.);
                let ink = if hover { DARK } else { WHITE };
                u.label(x + 30., y + 26., 20., 18., &b.text, ink);
                let tip = vec2(x + w - 28., y + h * 0.5);
                u.line(tip - vec2(10., 10.), tip, 3., ink);
                u.line(tip + vec2(-10., 10.), tip, 3., ink);
                continue;
            }
            u.rect(x, y, w, h, fill, 1.);
            u.rect(x, y, 4., h, if b.primary { WHITE } else { CYAN }, 1.);
            u.label(
                x + 24.,
                y + h * 0.5 - 8.,
                16.,
                15.,
                &b.text,
                if b.primary || hover { DARK } else { WHITE },
            );
        }
        if self.error {
            u.rect(1030., 848., 567., 42., DARK, 1.);
            u.label(
                1050.,
                859.,
                15.,
                13.,
                "SAVE ERROR   CHECK FILE ACCESS",
                AMBER,
            );
        }
        for v in &mut u.m.v[start..] {
            v.p *= scale(aspect).extend(1.);
        }
    }
    fn chart(&self, u: &mut Panel, t: f32, p: Vec2) {
        u.label(62., 160., 14., 16., "PELAGIC TRENCH", CYAN);
        let home = vec2(174., 668.);
        for (a, b) in [(4, 0), (0, 1), (0, 2), (1, 3), (2, 3)] {
            let from = if a == 4 {
                home
            } else {
                Vec2::from(SITES[a].pos)
            };
            let to = Vec2::from(SITES[b].pos);
            for i in 2..18 {
                let q = from.lerp(to, i as f32 / 20.);
                u.line(
                    q,
                    q + (to - from) * 0.024,
                    2.,
                    if a == 4 || self.station.done & (1 << a) != 0 {
                        CYAN
                    } else {
                        STEEL
                    },
                );
            }
        }
        for r in [44., 96., 150.] {
            ring(u, home, r, 0x226074, 1.4);
        }
        u.rect(152., 646., 44., 44., CYAN, 1.);
        u.rect(159., 653., 30., 30., DARK, 1.);
        u.rect(166., 660., 16., 16., CYAN, 1.);
        u.label(106., 713., 15., 13., "NEREID BASE", WHITE);
        for (i, s) in SITES.iter().enumerate() {
            let q = Vec2::from(s.pos);
            let color = if self.station.done & (1 << i) != 0 {
                CYAN
            } else if self.station.lock(i).is_some() {
                DIM
            } else {
                AMBER
            };
            if self.site == i || q.distance(p) < 44. {
                ring(u, q, 34., color, 3.);
                ring(u, q, 42. + (t * 3.).sin() * 4., color, 1.);
            }
            ring(u, q, 19., color, 3.);
            u.rect(q.x - 7., q.y - 7., 14., 14., color, 1.);
            let x = q.x - 6.5 * s.name.len() as f32;
            u.rect(
                x - 13.,
                q.y + 49.,
                26. + s.name.len() as f32 * 13.,
                35.,
                DARK,
                0.93,
            );
            u.label(x, q.y + 59., 15., 13., s.name, WHITE);
        }
        let s = &SITES[self.site];
        let done = self.station.done & (1 << self.site) != 0;
        let locked = self.station.lock(self.site);
        u.label(
            1102.,
            170.,
            14.,
            14.,
            &format!("DIVE 0{}    {} M", self.site + 1, s.depth),
            CYAN,
        );
        u.label(1102., 225., 29., 31., s.name, WHITE);
        u.rect(1102., 286., 406., 2., STEEL, 1.);
        u.label(
            1102.,
            316.,
            14.,
            14.,
            if done {
                "CREW LOG"
            } else {
                "VEGA    TRANSMISSION"
            },
            AMBER,
        );
        paragraph(
            u,
            1102.,
            366.,
            31,
            if done {
                s.log
            } else if locked.is_some() {
                "NO SIGNAL. COMPLETE THE REQUIREMENTS BELOW TO OPEN THIS CHANNEL."
            } else {
                s.brief
            },
        );
        u.rect(1102., 581., 406., 2., STEEL, 1.);
        if let Some(reason) = locked {
            u.label(1102., 630., 17., 15., reason, AMBER);
            if self.station.done == 15 {
                u.label(1102., 690., 16., 14., "CAMPAIGN COMPLETE", CYAN);
            }
        } else {
            u.label(
                1102.,
                615.,
                15.,
                13.,
                &format!(
                    "SAVE {} CREW POD{}",
                    s.points.len(),
                    if s.points.len() == 1 { "" } else { "S" }
                ),
                WHITE,
            );
            u.label(
                1102.,
                650.,
                15.,
                13.,
                &format!("KILL {} ALIENS", hostile::wave(self.site).len()),
                WHITE,
            );
            u.label(
                1102.,
                687.,
                15.,
                13.,
                &format!(
                    "{} TURN{}     {} ALLOY",
                    self.station.air(s),
                    if self.station.air(s) == 1 { "" } else { "S" },
                    self.reward()
                ),
                CYAN,
            );
        }
    }
    fn lab(&self, u: &mut Panel, cursor: Vec2) {
        let st = &self.station;
        u.label(
            997.,
            153.,
            17.,
            15.,
            &format!("{} RP AVAILABLE", st.points().unwrap_or(0)),
            AMBER,
        );
        u.label(997., 182., 13., 12., "EARN 6 RP PER WIN", DIM);
        u.label(
            1273.,
            166.,
            15.,
            14.,
            &format!("{} OF 28 ACTIVE", st.tech.count_ones()),
            CYAN,
        );
        for p in research::TREES[self.tree] {
            let Some(parent) = p.parent() else {
                continue;
            };
            let [x, y, _, h] = node(p);
            let [a, b, w, _] = node(parent);
            let mid = (a + w + x) * 0.5;
            let entry = vec2(x, y + h / 2.);
            let ink = if st.tech & parent.bit() != 0 {
                CYAN
            } else {
                STEEL
            };
            for pair in [
                vec2(a + w, b + h / 2.),
                vec2(mid, b + h / 2.),
                vec2(mid, entry.y),
                entry,
            ]
            .windows(2)
            {
                u.line(pair[0], pair[1], 3., ink);
            }
            for s in [-1., 1.] {
                u.line(entry - vec2(24., s * 7.), entry - vec2(15., 0.), 3., ink);
            }
        }
        for (i, p) in research::TREES[self.tree].into_iter().enumerate() {
            let [x, y, w, h] = node(p);
            let (name, benefit) = p.info();
            let done = st.tech & p.bit() != 0;
            let captured = st.captured(p);
            let currency = if self.tree == 0 { "ALLOY" } else { "RP" };
            let ready = st.available(p);
            let hover = ready && (x..x + w).contains(&cursor.x) && (y..y + h).contains(&cursor.y);
            let ink = if hover {
                WHITE
            } else if done {
                CYAN
            } else if ready {
                AMBER
            } else {
                DIM
            };
            let border = if ready || done { ink } else { STEEL };
            u.rect(x, y, w, h, border, 1.);
            u.rect(
                x + 2.,
                y + 2.,
                w - 4.,
                h - 4.,
                if done || hover { BLUE } else { DARK },
                1.,
            );
            u.label(x + 15., y + 16., 13., 12., &format!("0{}", i + 1), ink);
            let center = vec2(x + w / 2., y + 53.);
            ring(u, center, 41., STEEL, 1.5);
            emblem(u, p, center, ink);
            let mut centered = |text: &str, dy: f32, sz: f32, color| {
                u.label(
                    x + (w - text.len() as f32 * sz) * 0.5,
                    y + dy,
                    sz,
                    sz,
                    text,
                    color,
                )
            };
            centered(name, 107., 16., if captured { WHITE } else { DIM });
            let split = benefit
                .match_indices(' ')
                .min_by_key(|(j, _)| j.abs_diff(benefit.len() / 2))
                .unwrap()
                .0;
            centered(&benefit[..split], 142., 12., DIM);
            centered(&benefit[split + 1..], 160., 12., DIM);
            let status = if done {
                "ACTIVE".into()
            } else if !captured {
                if self.tree == 0 {
                    "NOT RECOVERED".into()
                } else {
                    format!("NEED {}", p.sample().unwrap().info().0)
                }
            } else if let Some(parent) = p.parent().filter(|a| st.tech & a.bit() == 0) {
                format!("NEEDS 0{}", parent.slot() + 1)
            } else if ready {
                format!("STUDY   {} {currency}", p.price())
            } else {
                format!("NEED {} {currency}", p.price())
            };
            u.rect(
                x + 2.,
                y + h - 43.,
                w - 4.,
                41.,
                if ready { ink } else { border },
                if ready { 1. } else { 0.28 },
            );
            u.label(
                x + (w - status.len() as f32 * 14.) / 2.,
                y + 204.,
                14.,
                14.,
                &status,
                if ready { DARK } else { ink },
            );
        }
    }
    fn base(&self, u: &mut Panel, p: Vec2) {
        u.label(124., 157., 23., 23., "NEREID BASE", WHITE);
        u.label(529., 163., 14., 12., "CONNECT BAYS TO COMMAND", CYAN);
        for i in 0..9 {
            let [x, y, w, h] = pad(i);
            if i % 3 != 2 {
                u.rect(x + w, y + 57., 38., 26., STEEL, 1.);
            }
            if i < 6 {
                u.rect(x + 99., y + h, 26., 36., STEEL, 1.);
            }
        }
        for (i, &k) in self.station.rooms.iter().enumerate() {
            let [x, y, w, h] = pad(i);
            let color = if self.slot == i {
                AMBER
            } else if (p.x - x).abs() < w && p.x >= x && p.y >= y && p.y < y + h {
                WHITE
            } else if k > 0 {
                CYAN
            } else {
                STEEL
            };
            u.rect(x, y, w, h, color, 1.);
            u.rect(
                x + 2.,
                y + 2.,
                w - 4.,
                h - 4.,
                if k == 0 { DARK } else { BLUE },
                1.,
            );
            u.label(x + 12., y + 12., 12., 10., &format!("0{}", i + 1), color);
            let center = vec2(x + 112., y + 55.);
            if k == 0 {
                u.rect(x + 96., y + 54., 32., 3., color, 1.);
                u.rect(x + 111., y + 39., 3., 32., color, 1.);
            } else {
                ring(u, center, 33., STEEL, 2.);
                let path: &[(i32, i32)] = match k {
                    1 => &[
                        (-13, 16),
                        (-13, -13),
                        (0, -21),
                        (13, -13),
                        (13, 16),
                        (-13, 16),
                        (-13, 4),
                        (13, 4),
                    ],
                    2 => &[(-17, 17), (17, -17), (15, -4), (17, -17), (4, -15)],
                    3 => &[
                        (-18, -12),
                        (18, -12),
                        (18, 14),
                        (-18, 14),
                        (-18, -12),
                        (18, 14),
                    ],
                    4 => &[(0, 0), (17, -17), (0, 0), (-17, -17)],
                    5 => &[(7, -21), (-12, 3), (9, 3), (-7, 21)],
                    _ => &[(-19, 12), (0, -18), (19, 12), (0, 5), (-19, 12)],
                };
                for pair in path.windows(2) {
                    let v = |(a, b): (i32, i32)| center + vec2(a as f32, b as f32);
                    u.line(v(pair[0]), v(pair[1]), 3., color);
                }
                if k == 4 {
                    ring(u, center, 17., color, 2.);
                }
            }
            let name = match k {
                EMPTY => "EMPTY",
                HUB => "COMMAND",
                _ => MODULES[k as usize - 1].0,
            };
            u.label(
                x + 112. - name.len() as f32 * 6.,
                y + 107.,
                14.,
                12.,
                name,
                if k == 0 { DIM } else { WHITE },
            );
        }
        let k = self.station.rooms[self.slot];
        u.rect(1035., 119., 2., 715., STEEL, 1.);
        u.label(
            1090.,
            166.,
            24.,
            22.,
            &format!("BAY 0{}", self.slot + 1),
            AMBER,
        );
        if k == 0 {
            u.label(1090., 219., 14., 12., "BUILD   COST IN ALLOY", CYAN);
            for (i, (_, _, desc)) in MODULES.iter().enumerate() {
                let y = 268. + i as f32 * 104.;
                if let Err(reason) = self.station.modify(self.slot, i as u8 + 1) {
                    u.label(
                        1090.,
                        y + 3.,
                        14.,
                        13.,
                        &format!("{}    {}", MODULES[i].0, MODULES[i].1),
                        WHITE,
                    );
                    u.label(1090., y + 30., 12., 11., reason, AMBER);
                }
                u.label(1090., y + 66., 13., 12., desc, DIM);
            }
        } else if k == HUB {
            paragraph(u,1090.,280.,32,"COMMAND SUPPLIES TWO POWER. BAYS MUST CONNECT BY AN EDGE. EACH MODULE USES ONE POWER EXCEPT THE REACTOR.");
        } else {
            let (name, _, desc) = MODULES[k as usize - 1];
            u.label(1090., 263., 22., 20., name, WHITE);
            u.label(1090., 324., 15., 13., desc, CYAN);
            paragraph(
                u,
                1090.,
                390.,
                32,
                "RECYCLE FOR A FULL REFUND. KEEP ALL BAYS LINKED AND POWERED.",
            );
            if let Err(reason) = self.station.modify(self.slot, k) {
                u.label(1090., 536., 14., 13., reason, AMBER);
            }
        }
        u.label(
            125.,
            785.,
            14.,
            12.,
            "ONE POWER PER MODULE    REACTOR ADDS THREE    FULL REFUNDS",
            DIM,
        );
    }
}
