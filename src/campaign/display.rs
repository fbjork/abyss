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
                    for (i, p) in research::PROJECTS.into_iter().enumerate() {
                        if self.station.available(p) {
                            add(
                                [1190., 238. + i as f32 * 82., 312., 54.],
                                &format!("STUDY  {} ALLOY", p.price()),
                                A::Study(p),
                                false,
                            );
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
                u.label(118., 436., 23., 29., self.station.level.name(), CYAN);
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
                    self.lab(u);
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
                        "1 TO 7   STUDY     B   BASE     M   MAP"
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
                            "{} ALLOY    {} RECOVERIES    L   RESEARCH",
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
    fn lab(&self, u: &mut Panel) {
        u.label(76., 149., 26., 24., "NEREID LAB", WHITE);
        u.label(
            414.,
            157.,
            15.,
            14.,
            "WIN DIVES TO RECOVER SPECIMENS AND WEAPONS",
            CYAN,
        );
        u.label(
            1190.,
            157.,
            15.,
            14.,
            &format!("{} OF 7 STUDIED", self.station.tech.count_ones()),
            AMBER,
        );
        for (i, p) in research::PROJECTS.into_iter().enumerate() {
            let (name, bonus) = p.info();
            let y = 224. + 82. * i as f32;
            let unlocked = self.station.recovered & p.bit() != 0;
            let done = self.station.tech & p.bit() != 0;
            let ink = if done {
                CYAN
            } else if unlocked {
                WHITE
            } else {
                DIM
            };
            u.rect(76., y, 1448., 80., BLUE, if unlocked { 0.8 } else { 0.32 });
            u.rect(76., y, 4., 80., ink, 1.);
            u.label(102., y + 31., 18., 16., &format!("0{}", i + 1), ink);
            u.label(
                181.,
                y + 15.,
                12.,
                11.,
                if i >= 5 { "WEAPON" } else { "SPECIMEN" },
                DIM,
            );
            u.label(181., y + 41., 18., 16., name, ink);
            u.label(534., y + 31., 16., 15., bonus, ink);
            if !self.station.available(p) {
                let status = if done {
                    "ACTIVE".to_owned()
                } else if unlocked {
                    format!("NEED {} ALLOY", p.price())
                } else {
                    "NOT RECOVERED".to_owned()
                };
                u.label(
                    1214.,
                    y + 31.,
                    16.,
                    15.,
                    &status,
                    if unlocked && !done { AMBER } else { ink },
                );
            }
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
