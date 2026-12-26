use super::*;
use std::{fs, path::PathBuf};
mod display;

pub struct Site {
    pub name: &'static str,
    pub depth: u32,
    pub blocked: &'static [Cell],
    pub points: &'static [Cell],
    brief: &'static str,
    log: &'static str,
    pos: (f32, f32),
    air: i32,
}
pub const SITES: [Site;4] = [
    Site {
        blocked: &[],
        name: "RELAY 07",
        depth: 86,
        points: &[(1,-2)],
        pos: (412.,485.),
        air: 4,
        brief: "A SIREN IS MIMICKING MY SISTER AT THE RELAY. ALIENS ARE HUNTING THE REPAIR CREW. REACH THEIR POD AND KILL THE RAIDERS.",
        log: "THE CREW HEARD MY SISTER MARA CALL FROM THE WRECK. THEN A SIREN REPEATED HER WORDS TO DRAW THEM OUT OF COVER.",
    },
    Site {
        blocked: &[(-1,1),(0,1),(1,1),(1,0)],
        name: "KEEL WRECK",
        depth: 162,
        points: &[(-2,1),(3,1)],
        pos: (604.,260.),
        air: 4,
        brief: "HUSKS HAVE CUT THROUGH THE RESCUE SUB. TWO CREWS ARE SEALED INSIDE ESCAPE PODS. EXTRACT THEM AND STOP THE ATTACK.",
        log: "BOTH CREWS ARE SAFE. THEIR DIVE LOG SHOWS NINE SURVIVORS INCLUDING MARA INSIDE A PRESSURE SHELTER.",
    },
    Site {
        blocked: &[(-2,0),(0,2),(2,0),(0,-2)],
        name: "GLASS VENTS",
        depth: 238,
        points: &[(-1,-2),(2,3)],
        pos: (705.,635.),
        air: 4,
        brief: "KNIFEFINS ARE HERDING MINERS INTO THE HOT VENTS. REACH BOTH PODS BEFORE THEIR AIR RUNS OUT AND CLEAR THE PACK.",
        log: "THE MINERS TRACKED THE PACK BACK TO A HIDDEN HATCH. THE ALIENS ARE ATTACKING THE LAST HUMAN SHELTER.",
    },
    Site {
        blocked: &[(-1,-1),(-1,0),(1,0),(1,1)],
        name: "NINTH BELL",
        depth: 390,
        points: &[(-2,2),(2,-1),(0,-3)],
        pos: (914.,400.),
        air: 3,
        brief: "SONAR FOUND MARA. THE REAVERS ARE BREACHING HER SHELTER. FREE ALL THREE PODS AND WIPE OUT THE ASSAULT GROUP.",
        log: "NINE LIGHTS RISE FROM THE SHELTER. MARA TAKES MY HAND. WE CUT THE RELAY BEFORE THE SIRENS CAN CALL ANOTHER CREW.",
    },
];
#[derive(Clone, Copy)]
pub struct Dive {
    pub site: usize,
    pub found: u8,
    pub air: i32,
    pub cost: i32,
}
impl Dive {
    pub fn complete(self) -> bool {
        self.found.count_ones() as usize == SITES[self.site].points.len()
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Title,
    Confirm,
    Difficulty,
    Chart,
    Lab,
    Base,
    Diving,
    Paused,
    Report,
    Lost,
    Wiped,
}
use Screen::*;
const EMPTY: u8 = 0;
const HUB: u8 = 6;
const MODULES: [(&str, u32, &str); 5] = [
    ("AIR PLANT", 35, "ONE EXTRA TURN EACH DIVE"),
    ("ARMORY", 45, "HARPOONS COST 3 AP"),
    ("SALVAGE BAY", 30, "20 MORE ALLOY PER WIN"),
    ("SONAR", 50, "LOCATES THE NINTH BELL"),
    ("REACTOR", 40, "SUPPLIES 3 MORE POWER"),
];
#[derive(Clone, Copy, Debug, PartialEq)]
enum Level {
    Easy,
    Normal,
    Hard,
}
impl Level {
    fn name(self) -> &'static str {
        match self {
            Self::Easy => "EASY",
            Self::Normal => "NORMAL",
            Self::Hard => "HARD",
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
struct Station {
    recovered: u32,
    tech: u32,
    level: Level,
    done: u8,
    alloy: u32,
    rooms: [u8; 9],
}
impl Default for Station {
    fn default() -> Self {
        Self {
            recovered: 0,
            tech: 0,
            level: Level::Normal,
            done: 0,
            alloy: 70,
            rooms: [0, 0, 0, 0, HUB, 0, 0, 0, 0],
        }
    }
}
impl Station {
    fn has(&self, p: Project) -> bool {
        self.tech & p.bit() != 0
    }
    fn points(&self) -> Option<u32> {
        let spent: u32 = research::TREES[1..]
            .iter()
            .flatten()
            .filter(|&&p| self.has(p))
            .map(|p| p.price())
            .sum();
        (6 + 6 * self.done.count_ones()).checked_sub(spent)
    }
    fn captured(&self, p: Project) -> bool {
        p.sample().map_or(true, |a| self.recovered & a.bit() != 0)
    }
    fn available(&self, p: Project) -> bool {
        p.parent().map_or(true, |a| self.tech & a.bit() != 0)
            && self.captured(p)
            && self.tech & p.bit() == 0
            && if p.tree() == 0 {
                self.alloy >= p.price()
            } else {
                self.points().unwrap_or(0) >= p.price()
            }
    }
    fn power(&self) -> i32 {
        2 + self.has(Project::Cells) as i32 + 3 * self.rooms.contains(&5) as i32
            - self.rooms.iter().filter(|&&r| (1..=4).contains(&r)).count() as i32
    }
    fn linked(&self) -> bool {
        let mut reach = [false; 9];
        reach[4] = true;
        for _ in 0..8 {
            for i in 0..9usize {
                if self.rooms[i] != EMPTY
                    && (0..9usize)
                        .any(|j| reach[j] && (i / 3).abs_diff(j / 3) + (i % 3).abs_diff(j % 3) == 1)
                {
                    reach[i] = true;
                }
            }
        }
        self.rooms
            .iter()
            .enumerate()
            .all(|(i, &r)| r == EMPTY || reach[i])
    }
    fn modify(&self, slot: usize, kind: u8) -> Result<Self, &'static str> {
        let mut next = self.clone();
        let old = self.rooms[slot];
        if old == HUB {
            return Err("COMMAND IS PERMANENT");
        }
        if old != EMPTY {
            next.rooms[slot] = EMPTY;
            next.alloy += MODULES[old as usize - 1].1;
        } else {
            let price = MODULES[kind as usize - 1].1;
            if self.rooms.contains(&kind) {
                return Err("ALREADY INSTALLED");
            }
            if price > self.alloy {
                return Err("NEED MORE ALLOY");
            }
            next.rooms[slot] = kind;
            next.alloy -= price;
        }
        if !next.linked() {
            return Err("KEEP ALL ROOMS CONNECTED");
        }
        if next.power() < 0 {
            return Err("INSUFFICIENT POWER");
        }
        Ok(next)
    }
    fn lock(&self, i: usize) -> Option<&'static str> {
        if self.done & (1 << i) != 0 {
            Some("RECOVERED")
        } else if i > 0 && self.done & 1 == 0 {
            Some("CLEAR RELAY 07")
        } else if i == 3 && self.done & 7 != 7 {
            Some("FINISH BOTH LEADS")
        } else if i == 3 && !self.rooms.contains(&4) && !self.has(Project::Array) {
            Some("BUILD SONAR AT BASE")
        } else {
            None
        }
    }
    fn air(&self, site: &Site) -> i32 {
        site.air
            + self.has(Project::Scrub) as i32
            + (self.tech & Project::Siren.bit() != 0) as i32
            + self.rooms.contains(&1) as i32
            + (self.level == Level::Easy) as i32
    }
    fn encode(&self) -> String {
        format!(
            "ABYSS4 {} {} {} {} {} {}",
            self.recovered,
            self.tech,
            self.level.name(),
            self.done,
            self.alloy,
            self.rooms
                .map(|n| char::from(b'0' + n))
                .iter()
                .collect::<String>()
        )
    }
    fn decode(data: &str) -> Option<Self> {
        let mut parts = data.split_whitespace();
        let version = parts.next()?;
        let (recovered, tech): (u32, u32) = if matches!(version, "ABYSS3" | "ABYSS4") {
            (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?)
        } else {
            (0, 0)
        };
        let level = match version {
            "ABYSS1" => Level::Normal,
            "ABYSS2" | "ABYSS3" | "ABYSS4" => match parts.next()? {
                "EASY" => Level::Easy,
                "NORMAL" => Level::Normal,
                "HARD" => Level::Hard,
                _ => return None,
            },
            _ => return None,
        };
        let done = parts.next()?.parse().ok()?;
        let alloy = parts.next()?.parse().ok()?;
        let mut rooms: [u8; 9] = parts.next()?.as_bytes().try_into().ok()?;
        for r in &mut rooms {
            *r = r.checked_sub(b'0')?;
        }
        let mut available = 0;
        for i in 0..4 {
            if done & (1u8 << i) != 0 {
                available |= research::recover(&hostile::wave(i));
            }
        }
        let recovered = if matches!(version, "ABYSS3" | "ABYSS4") {
            recovered
        } else {
            available
        };
        if recovered & !available != 0
            || tech & research::SAMPLES & !recovered != 0
            || tech >> 28 != 0
            || (version != "ABYSS4" && tech > 127)
        {
            return None;
        }
        let s = Self {
            recovered,
            tech,
            level,
            done,
            alloy,
            rooms,
        };
        if s.points().is_none()
            || research::TREES[1..]
                .iter()
                .flatten()
                .any(|&p| s.has(p) && (!s.captured(p) || p.parent().is_some_and(|a| !s.has(a))))
        {
            return None;
        }
        if !matches!(done, 0 | 1 | 3 | 5 | 7 | 15)
            || alloy > 500
            || rooms[4] != HUB
            || rooms
                .iter()
                .any(|&r| r > HUB || r != 0 && rooms.iter().filter(|&&x| x == r).count() > 1)
            || !s.linked()
            || s.power() < 0
        {
            return None;
        }
        Some(s)
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Resume,
    New,
    Start(Level),
    Chart,
    Lab,
    Base,
    Title,
    Site(usize),
    Slot(usize),
    Module(u8),
    Study(Project),
    Tree(usize),
    Deploy,
    Pause,
    Retry,
}
pub struct Campaign {
    pub screen: Screen,
    station: Station,
    site: usize,
    slot: usize,
    checkpoint: Option<PathBuf>,
    started: bool,
    error: bool,
    tree: usize,
    muted: bool,
}
impl Campaign {
    pub fn music_on(&self) -> bool {
        matches!(self.screen, Title | Difficulty | Confirm) && !self.muted
    }
    pub fn load() -> Self {
        let path = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default()
            .join(".abyss-campaign");
        Self::load_from(path)
    }
    fn load_from(path: PathBuf) -> Self {
        let mut c = Self::fresh(Some(path.clone()));
        match fs::read_to_string(path) {
            Ok(s) => {
                if let Some(save) = Station::decode(&s) {
                    c.station = save;
                    c.started = true;
                } else {
                    c.error = true;
                }
            }
            Err(e) => c.error = e.kind() != std::io::ErrorKind::NotFound,
        }
        c
    }
    pub(super) fn fresh(checkpoint: Option<PathBuf>) -> Self {
        Self {
            screen: Title,
            station: Station::default(),
            site: 0,
            slot: 1,
            checkpoint,
            started: false,
            error: false,
            tree: 0,
            muted: false,
        }
    }
    fn save(&mut self) {
        if let Some(path) = &self.checkpoint {
            let tmp = path.with_extension("tmp");
            self.error = fs::write(&tmp, self.station.encode())
                .and_then(|_| fs::rename(tmp, path))
                .is_err();
        }
    }
    fn pick_next(&mut self) {
        self.site = (0..4)
            .find(|&i| self.station.done & (1 << i) == 0)
            .unwrap_or(3);
    }
    fn deploy(&mut self, g: &mut Game) {
        if self.station.lock(self.site).is_some() {
            return;
        }
        *g = Game::new();
        g.turn = 1;
        g.tech = self.station.tech;
        let hp = g.max_life();
        let ap = g.base_ap() + 2 * g.has(Project::Fins) as i32;
        for unit in &mut g.squad {
            unit.life = hp;
            unit.ap = ap;
        }
        g.aliens = hostile::wave(self.site);
        for a in &mut g.aliens {
            a.hp = match self.station.level {
                Level::Easy => a.hp - 1,
                Level::Normal => a.hp,
                Level::Hard => a.hp + 1,
            };
            a.max_hp = a.hp;
        }
        g.zoom = [23., 25., 24., 27.][self.site];
        g.yaw = [0., -0.48, 0.62, -0.23][self.site];
        g.pitch = [0.48, 0.76, 0.71, 0.88][self.site];
        g.goal = g.squad[0].cell;
        g.dive = Some(Dive {
            site: self.site,
            found: 0,
            air: self.station.air(&SITES[self.site]),
            cost: 4 - self.station.rooms.contains(&2) as i32 - g.has(Project::Lance) as i32,
        });
        self.screen = Diving;
    }
    fn reward(&self) -> u32 {
        45 + 10 * self.station.has(Project::Refine) as u32
            + (20 + 15 * self.station.has(Project::Drones) as u32)
                * self.station.rooms.contains(&3) as u32
    }
    fn act(&mut self, a: Action, g: &mut Game) {
        use Action as A;
        match a {
            A::Resume if self.screen == Paused => self.screen = Diving,
            A::Resume if self.started => {
                self.pick_next();
                self.screen = Chart;
            }
            A::New if self.screen == Title && (self.started || self.error) => self.screen = Confirm,
            A::New => self.screen = Difficulty,
            A::Start(level) => {
                self.tree = 0;
                self.station = Station {
                    level,
                    ..Station::default()
                };
                self.started = true;
                self.slot = 1;
                self.site = 0;
                self.screen = Chart;
                self.save();
            }
            A::Chart => {
                if self.screen == Report {
                    self.pick_next();
                }
                self.screen = Chart;
            }
            A::Tree(i) if self.screen == Lab => self.tree = i,
            A::Study(p) if self.screen == Lab && self.station.available(p) => {
                if p.tree() == 0 {
                    self.station.alloy -= p.price();
                }
                self.station.tech |= p.bit();
                self.save();
            }
            A::Lab => {
                if self.screen == Report {
                    self.pick_next();
                }
                self.screen = Lab;
            }
            A::Base => {
                if self.screen == Report {
                    self.pick_next();
                }
                self.screen = Base;
            }
            A::Title => {
                self.screen = Title;
                *g = Game::new();
                g.aim = true;
                g.ui = false;
            }
            A::Site(i) => self.site = i,
            A::Slot(i) => self.slot = i,
            A::Module(k) => {
                if let Ok(next) = self.station.modify(self.slot, k) {
                    self.station = next;
                    self.save();
                }
            }
            A::Deploy | A::Retry => self.deploy(g),
            A::Pause => self.screen = Paused,
            _ => {}
        }
    }
    pub fn tick(&mut self, g: &mut Game, dt: f32) {
        match self.screen {
            Diving => {
                g.update(dt);
                let d = g.dive.unwrap();
                if g.living() == 0 && g.strike.is_none() {
                    self.screen = Wiped;
                } else if g.ready() && g.threats() == 0 && d.complete() {
                    self.station.recovered |= research::recover(&g.aliens);
                    self.station.alloy += self.reward();
                    self.station.done |= 1 << self.site;
                    self.screen = Report;
                    self.save();
                } else if g.ready()
                    && (g.turn > d.air || g.turn == d.air && g.squad.iter().all(|u| u.ap == 0))
                {
                    self.screen = Lost;
                }
            }
            Title | Difficulty | Confirm | Chart => g.time += dt,
            _ => {}
        }
    }
    pub fn key(&mut self, g: &mut Game, k: K) -> bool {
        use Action as A;
        let a = match (self.screen, k) {
            (Title, K::KeyM) => {
                self.muted = !self.muted;
                return false;
            }
            (Title, K::Escape) => return true,
            (Title, K::Enter) => {
                if self.started {
                    A::Resume
                } else {
                    A::New
                }
            }
            (Title, K::KeyN) | (Confirm, K::Enter) => A::New,
            (Difficulty, K::Digit1) => A::Start(Level::Easy),
            (Difficulty, K::Digit2 | K::Enter) => A::Start(Level::Normal),
            (Difficulty, K::Digit3) => A::Start(Level::Hard),
            (Chart | Difficulty | Confirm, K::Escape) => A::Title,
            (Chart, K::Enter) => A::Deploy,
            (Chart | Base | Report, K::KeyL) => A::Lab,
            (Lab, K::Escape | K::KeyB) => A::Base,
            (Lab, K::KeyM) => A::Chart,
            (Lab, K::Tab | K::ArrowRight) => A::Tree((self.tree + 1) % 4),
            (Lab, K::ArrowLeft) => A::Tree((self.tree + 3) % 4),
            (Lab, key) => {
                let keys = [
                    K::Digit1,
                    K::Digit2,
                    K::Digit3,
                    K::Digit4,
                    K::Digit5,
                    K::Digit6,
                    K::Digit7,
                ];
                let Some(i) = keys.iter().position(|&k| k == key) else {
                    return false;
                };
                A::Study(research::TREES[self.tree][i])
            }
            (Chart | Report, K::KeyB) => A::Base,
            (Chart, K::Tab) => A::Site((self.site + 1) % 4),
            (Base, K::Escape | K::KeyM) | (Report | Lost | Wiped, K::Enter | K::Escape) => A::Chart,
            (Paused, K::Escape | K::Enter) => A::Resume,
            (Paused, K::KeyM) => A::Chart,
            (Lost | Wiped | Paused | Diving, K::KeyR) => A::Retry,
            (Diving, K::Escape) if !g.aim => A::Pause,
            (Diving, _) => {
                g.key(k);
                return false;
            }
            _ => return false,
        };
        self.act(a, g);
        false
    }
}

// Record the same event stream and mixer as the live game at 10 fps.
pub fn sound_tour(inst: &wgpu::Instance) {
    let (w, h) = (768, 432);
    let gpu = pollster::block_on(Gpu::new(inst, None, w, h));
    let tex = texture(&gpu.device, w, h, gpu.format, wgpu::TextureUsages::COPY_SRC);
    let view = tex.create_view(&Default::default());
    fs::create_dir_all("encounter").unwrap();
    let track = record_encounter(|frame, g| {
        g.render(&gpu, &view, w, h);
        gpu.capture(&tex, w, h, &format!("encounter/{frame:03}.png"));
    });
    fs::write("encounter/track.f32", bytemuck::cast_slice(&track)).unwrap();
}
fn record_encounter(mut render: impl FnMut(usize, &Game)) -> Vec<f32> {
    let mut c = Campaign::fresh(None);
    let mut g = Game::new();
    c.act(Action::Start(Level::Easy), &mut g);
    c.station = c.station.modify(1, 2).unwrap();
    c.deploy(&mut g);
    let mut mixer = sound::Effects::default();
    let commands = std::sync::Mutex::new(sound::Commands {
        breathing: true,
        ..Default::default()
    });
    mixer.receive(&commands);
    let mut track = vec![0f32; 48000 * 2 * 11];
    for (frame, chunk) in track.chunks_mut(9600).enumerate() {
        match frame {
            6 => {
                g.goal = (-1, 3);
                g.go();
            }
            21 | 53 => g.toggle_aim(),
            27 | 59 | 75 => g.fire(),
            _ => {}
        }
        for cue in g.sounds.drain(..) {
            mixer.trigger(cue);
        }
        mixer.mix(chunk, 48000, 2);
        render(frame, &g);
        c.tick(&mut g, 0.1);
    }
    assert!(g.aliens[0].death.is_some() && g.ready());
    track
}

pub fn preview(inst: &wgpu::Instance, assault: bool) {
    let (w, h) = if assault { (768, 432) } else { (1600, 900) };
    let gpu = pollster::block_on(Gpu::new(inst, None, w, h));
    let tex = texture(&gpu.device, w, h, gpu.format, wgpu::TextureUsages::COPY_SRC);
    let view = tex.create_view(&Default::default());
    let mut g = Game::new();
    let mut c = Campaign::fresh(None);
    let shot = |name: &str, c: &Campaign, g: &Game| {
        g.draw(
            &gpu,
            &view,
            w,
            h,
            (c.screen != Diving).then_some(c),
            Vec2::splat(-1.),
        );
        gpu.capture(&tex, w, h, name);
    };
    if assault {
        fs::create_dir_all("assault").unwrap();
        c.station.done = 7;
        c.station.rooms[1] = 4;
        c.site = 3;
        c.deploy(&mut g);
        for frame in 0..104 {
            match frame {
                5 => g.toggle_aim(),
                11 => g.fire(),
                39 => g.next(),
                _ => {}
            }
            shot(&format!("assault/{frame:03}.png"), &c, &g);
            c.tick(&mut g, 0.1);
        }
        assert!(g.living() < 4 && g.turn == 2);
        return;
    }
    c.act(Action::Title, &mut g);
    shot("title.png", &c, &g);
    c.act(Action::New, &mut g);
    shot("difficulty.png", &c, &g);
    c.act(Action::Start(Level::Normal), &mut g);
    shot("chart.png", &c, &g);
    c.act(Action::Base, &mut g);
    c.act(Action::Module(1), &mut g);
    c.act(Action::Slot(5), &mut g);
    shot("base.png", &c, &g);
    c.act(Action::Chart, &mut g);
    c.act(Action::Deploy, &mut g);
    shot("dive.png", &c, &g);
    g.lock = 2;
    g.toggle_aim();
    shot("dive-warden.png", &c, &g);
    g.toggle_aim();
    c.screen = Paused;
    shot("dive-pause.png", &c, &g);
    c.station.rooms[5] = 4;
    for i in 1..4 {
        c.station.done = (1 << i) - 1;
        c.site = i;
        c.deploy(&mut g);
        shot(&format!("dive-{i}.png"), &c, &g);
        g.toggle_aim();
        shot(&format!("dive-aim-{i}.png"), &c, &g);
        if i == 1 {
            g.lock = 2;
            shot("dive-reaver.png", &c, &g);
        }
        if i == 3 {
            g.fire();
            c.tick(&mut g, 1.);
            c.tick(&mut g, 0.92);
            shot("counter.png", &c, &g);
            c.tick(&mut g, 1.);
            g.next();
            for _ in 0..3 {
                c.tick(&mut g, 1.7);
            }
            c.tick(&mut g, 1.22);
            shot("assault.png", &c, &g);
        }
    }
    c.station.recovered = research::recover(&hostile::wave(0));
    c.station.done = 1;
    c.station.alloy = 80;
    c.act(Action::Lab, &mut g);
    for p in [Project::Siren, Project::Fin, Project::Warden] {
        c.act(Action::Study(p), &mut g);
    }
    shot("lab.png", &c, &g);
    for i in 1..4 {
        c.act(Action::Tree(i), &mut g);
        c.key(&mut g, K::Digit1);
        shot(&format!("dive-lab-{i}.png"), &c, &g);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn click(c: &mut Campaign, g: &mut Game, x: f32, y: f32) {
        c.click(g, vec2(x / 800. - 1., 1. - y / 450.), 16. / 9.);
    }
    #[test]
    fn all_projects_are_reachable_before_the_finale() {
        let mut seen = 0;
        for (tree, branch) in research::TREES.iter().enumerate() {
            let mut c = Campaign::fresh(None);
            let mut g = Game::new();
            c.screen = Lab;
            c.station.done = 7;
            c.station.recovered = 127;
            c.station.alloy = 205;
            c.act(Action::Tree(tree), &mut g);
            for (slot, &p) in branch.iter().enumerate() {
                assert_eq!((p.tree(), p.slot()), (tree, slot));
                assert_eq!(seen & p.bit(), 0);
                seen |= p.bit();
                assert!(c.station.available(p), "{p:?}");
                c.act(Action::Study(p), &mut g);
                assert!(!c.station.available(p));
                c.station = Station::decode(&c.station.encode()).unwrap();
            }
            assert!(c.station.alloy >= 50);
            assert_eq!(c.station.points(), Some(if tree == 0 { 24 } else { 5 }));
        }
        assert_eq!(seen, (1 << 28) - 1);
    }
    #[test]
    fn lab_navigation_costs_and_save_validation() {
        let mut c = Campaign::fresh(None);
        let mut g = Game::new();
        c.screen = Lab;
        click(&mut c, &mut g, 350., 170.);
        assert_eq!(c.tree, 1);
        c.key(&mut g, K::Digit1);
        c.key(&mut g, K::Digit2);
        c.key(&mut g, K::Digit4);
        assert_eq!(c.station.points(), Some(0));
        assert_eq!(c.station.alloy, 70);
        c.key(&mut g, K::Tab);
        c.key(&mut g, K::Digit1);
        assert!(!c.station.has(Project::Loader));
        c.station.done = 1;
        c.station.recovered = research::recover(&hostile::wave(0));
        assert_eq!(c.station.points(), Some(6));
        c.key(&mut g, K::Digit1);
        assert!(c.station.has(Project::Loader));
        c.key(&mut g, K::ArrowLeft);
        assert_eq!(c.tree, 1);
        let saved = c.station.encode();
        assert_eq!(Station::decode(&saved), Some(c.station.clone()));
        c.station.tech |= Project::Regen.bit();
        assert!(Station::decode(&c.station.encode()).is_none());
        c.station.tech = research::TREES[1].iter().fold(0, |b, p| b | p.bit());
        assert_eq!(c.station.points(), None);
        assert!(Station::decode(&c.station.encode()).is_none());
    }
    #[test]
    fn training_heals_survivors_and_rewards_each_pod_once() {
        let mut c = Campaign::fresh(None);
        let mut g = Game::new();
        c.station.tech = research::TREES[1].iter().fold(0, |b, p| b | p.bit());
        c.deploy(&mut g);
        assert_eq!((g.squad[0].life, g.squad[0].ap), (5, 15));
        g.squad[0].life = 2;
        g.squad[1].life = 0;
        let point = SITES[0].points[0];
        for _ in 0..2 {
            g.squad[0].pos = tile(point.0, point.1);
            g.path.push_back(point);
            g.update(0.05);
        }
        assert_eq!((g.squad[0].life, g.squad[0].ap), (3, 18));
        g.alien_turn(g.aliens.len());
        assert_eq!((g.squad[0].life, g.squad[0].ap), (4, 15));
        assert_eq!((g.squad[1].life, g.squad[1].ap), (0, 0));
        assert_eq!((g.squad[2].life, g.squad[2].ap), (5, 13));
    }
    #[test]
    fn arsenal_and_system_upgrades_apply_to_the_dive() {
        let mut c = Campaign::fresh(None);
        let mut g = Game::new();
        c.station.tech = research::TREES[2..]
            .iter()
            .flatten()
            .fold(0, |b, p| b | p.bit());
        c.station.done = 7;
        c.station.rooms[1] = 3;
        assert_eq!(c.station.power(), 2);
        assert_eq!(c.reward(), 90);
        c.site = 3;
        c.deploy(&mut g);
        assert_eq!(g.dive.unwrap().air, 4);
        assert_eq!(g.shot_cost(), 3);
        g.toggle_aim();
        g.fire();
        g.update(0.8);
        assert_eq!(g.aliens[0].hp, 2);
        assert_eq!(g.shot_cost(), 4);
        g.update(2.);
        g.cycle();
        assert_eq!(g.shot_cost(), 3);
    }
    #[test]
    fn older_research_remains_active() {
        // A player could previously study a weapon before its subject.
        let station = Station::decode("ABYSS3 43 32 NORMAL 1 90 000060000").unwrap();
        let mut c = Campaign::fresh(None);
        c.station = station;
        c.site = 1;
        let mut g = Game::new();
        c.deploy(&mut g);
        assert!(g.has(Project::Rifle));
        assert!(!g.has(Project::Warden));
        assert!(!c.station.available(Project::Rifle));
        assert_eq!(Station::decode(&c.station.encode()).unwrap(), c.station);
    }
    #[test]
    fn research_branches_gate_and_unlock_independently() {
        let mut c = Campaign::fresh(None);
        c.station.done = 7;
        c.station.recovered = 127;
        c.station.alloy = 125;
        c.screen = Lab;
        let mut g = Game::new();
        use Project::*;
        for (p, available) in [
            (Siren, vec![Siren]),
            (Husk, vec![Fin, Husk]),
            (Reaver, vec![Fin, Reaver]),
            (Lance, vec![Fin, Lance]),
            (Fin, vec![Fin]),
            (Warden, vec![Warden]),
            (Rifle, vec![Rifle]),
        ] {
            assert_eq!(
                research::PROJECTS
                    .into_iter()
                    .filter(|&a| c.station.available(a))
                    .collect::<Vec<_>>(),
                available
            );
            c.act(Action::Study(p), &mut g);
        }
        assert_eq!(c.station.tech, 127);
        assert_eq!(c.station.alloy, 0);
    }
    #[test]
    fn recover_and_research_only_on_success() {
        let mut c = Campaign::fresh(None);
        let mut g = Game::new();
        c.deploy(&mut g);
        c.key(&mut g, K::Escape);
        c.key(&mut g, K::KeyM);
        c.key(&mut g, K::KeyL);
        c.key(&mut g, K::Digit6);
        assert_eq!(c.station.tech | c.station.recovered, 0);
        c.deploy(&mut g);
        for a in &mut g.aliens {
            a.hp = 0;
        }
        c.tick(&mut g, 0.1);
        assert_eq!(c.station.recovered, 0);
        g.dive.as_mut().unwrap().found = 1;
        c.tick(&mut g, 0.1);
        assert_eq!(c.screen, Report);
        assert_eq!(
            c.station.recovered,
            Project::Siren.bit()
                | Project::Fin.bit()
                | Project::Warden.bit()
                | Project::Rifle.bit()
        );
        c.key(&mut g, K::KeyL);
        assert_eq!(c.screen, Lab);
        let before = c.station.alloy;
        c.key(&mut g, K::Digit6);
        click(&mut c, &mut g, 1350., 360.);
        assert_eq!(c.station.alloy, before);
        c.key(&mut g, K::Digit1);
        c.key(&mut g, K::Digit2);
        c.key(&mut g, K::Digit4);
        for _ in 0..2 {
            click(&mut c, &mut g, 1350., 360.);
        }
        c.key(&mut g, K::Digit7);
        assert_eq!(c.station.alloy, before - 70);
        assert_eq!(c.station.tech, c.station.recovered);
        c.station = Station::decode(&c.station.encode()).unwrap();
        c.key(&mut g, K::KeyM);
        c.key(&mut g, K::Enter);
        assert_eq!(g.squad[0].ap, 14);
        g.toggle_aim();
        g.fire();
        g.update(0.8);
        assert_eq!(g.aliens[0].hp, 2);
        g.update(2.);
        if !g.aim {
            g.toggle_aim();
        }
        g.fire();
        g.update(1.);
        assert_eq!(g.aliens[0].hp, 1);
    }
    #[test]
    fn research_upgrades_stack_and_require_funds() {
        let mut c = Campaign::fresh(None);
        let mut g = Game::new();
        c.station.done = 7;
        c.station.recovered = 127;
        c.station.rooms[1] = 4;
        c.station.rooms[3] = 2;
        c.station.alloy = 0;
        c.act(Action::Lab, &mut g);
        c.act(Action::Study(Project::Lance), &mut g);
        assert_eq!(c.station.tech, 0);
        c.station.alloy = 125;
        for p in research::PROJECTS {
            c.act(Action::Study(p), &mut g);
        }
        assert_eq!(c.station.alloy, 0);
        c.station = Station::decode(&c.station.encode()).unwrap();
        c.site = 3;
        c.deploy(&mut g);
        assert_eq!(g.shot_cost(), 2);
        assert_eq!(g.dive.unwrap().air, 4);
        assert_eq!(g.ambusher(g.aliens[2].pos + Vec3::X * 2.5), None);
        assert_eq!(g.ambusher(g.aliens[2].pos + Vec3::X * 1.9), Some(2));
        assert!(Station::decode("ABYSS3 0 64 NORMAL 0 70 000060000").is_none());
    }
    #[test]
    fn difficulty_round_trip_and_retry() {
        let old = Station::decode("ABYSS1 0 70 000060000").unwrap();
        assert_eq!(old.level, Level::Normal);
        for (key, level, hp, air) in [
            (K::Digit1, Level::Easy, 3, 5),
            (K::Digit2, Level::Normal, 4, 4),
            (K::Digit3, Level::Hard, 5, 4),
        ] {
            let mut c = Campaign::fresh(None);
            let mut g = Game::new();
            c.key(&mut g, K::KeyN);
            assert_eq!(c.screen, Difficulty);
            c.key(&mut g, key);
            c.station = Station::decode(&c.station.encode()).unwrap();
            assert_eq!(c.station.level, level);
            c.key(&mut g, K::Enter);
            for _ in 0..2 {
                assert_eq!(g.dive.unwrap().air, air);
                assert_eq!(g.aliens[0].hp, hp);
                assert_eq!(g.aliens[1].max_hp, hp - 2);
                c.key(&mut g, K::KeyR);
            }
        }
    }
    #[test]
    fn cancel_difficulty_preserves_station() {
        let mut c = Campaign::fresh(None);
        let mut g = Game::new();
        c.act(Action::Start(Level::Hard), &mut g);
        c.station.done = 1;
        let original = c.station.clone();
        c.act(Action::Title, &mut g);
        for key in [K::KeyN, K::Enter, K::Escape] {
            c.key(&mut g, key);
        }
        assert_eq!(c.screen, Title);
        assert_eq!(original, c.station);
    }
    #[test]
    fn encounter_mix() {
        let track = record_encounter(|_, _| {});
        assert!(track.iter().all(|v| v.abs() < 1.));
    }
    #[test]
    fn encounter_cues() {
        let mut c = Campaign::fresh(None);
        let mut g = Game::new();
        c.deploy(&mut g);
        g.goal = (-1, 3);
        g.go();
        for _ in 0..120 {
            c.tick(&mut g, 1. / 60.);
        }
        assert!(g.sounds.iter().any(|cue| matches!(cue, Cue::Boot(_))));
        g.sounds.clear();
        g.toggle_aim();
        g.fire();
        for _ in 0..180 {
            c.tick(&mut g, 1. / 60.);
        }
        use hostile::Species::Siren;
        assert_eq!(
            g.sounds,
            [Cue::Rifle, Cue::Glide(Siren), Cue::Strike(Siren)]
        );
    }
    #[test]
    fn title_music_controls() {
        let mut c = Campaign::fresh(None);
        let mut g = Game::new();
        assert!(c.music_on());
        click(&mut c, &mut g, 300., 770.);
        assert!(!c.music_on());
        c.key(&mut g, K::KeyM);
        assert!(c.music_on());
        c.key(&mut g, K::Enter);
        assert!(c.music_on());
        c.key(&mut g, K::Enter);
        assert!(!c.music_on());
    }
    #[test]
    fn rescue_in_both_orders() {
        for order in [[0, 1, 2, 3], [0, 2, 1, 3]] {
            let mut c = Campaign::fresh(None);
            let mut g = Game::new();
            click(&mut c, &mut g, 180., 560.);
            click(&mut c, &mut g, 225., 430.);
            assert_eq!(c.screen, Chart);
            for i in order {
                if i == 3 {
                    assert_eq!(c.station.lock(i), Some("BUILD SONAR AT BASE"));
                    click(&mut c, &mut g, 1170., 64.);
                    click(&mut c, &mut g, 1170., 596.);
                    assert!(c.station.rooms.contains(&4));
                    c.key(&mut g, K::KeyM);
                }
                let s = &SITES[i];
                click(&mut c, &mut g, s.pos.0, s.pos.1);
                click(&mut c, &mut g, 1275., 770.);
                assert_eq!(c.screen, Diving);
                for &cell in s.blocked {
                    g.goal = cell;
                    assert!(g.route().is_empty());
                }
                for (j, &(x, y)) in s.points.iter().enumerate() {
                    let unit = [0, 2, 3][j];
                    while g.active != unit {
                        c.key(&mut g, K::Tab);
                    }
                    let point = g.camera(16. / 9.).0.project_point3(tile(x, y)).truncate();
                    assert!(point.abs().max_element() < 1.);
                    c.click(&mut g, point, 16. / 9.);
                    for _ in 0..150 {
                        c.tick(&mut g, 0.05);
                    }
                    assert_eq!(g.squad[unit].cell, (x, y), "site {i}");
                }
                assert!(g.dive.unwrap().complete());
                assert_eq!(c.screen, Diving);
                // Spend remaining AP on each contact, cycling to a fresh
                // diver when necessary. Resolve every reaction before input.
                for _ in 0..80 {
                    if c.screen != Diving {
                        break;
                    }
                    if g.squad.iter().all(|u| u.life == 0 || u.ap < g.shot_cost()) {
                        c.key(&mut g, K::Space);
                    } else if g.squad[g.active].ap < g.shot_cost() {
                        c.key(&mut g, K::Tab);
                    } else {
                        if !g.aim {
                            c.key(&mut g, K::KeyA);
                        }
                        c.key(&mut g, K::KeyF);
                    }
                    for _ in 0..100 {
                        c.tick(&mut g, 0.1);
                        if g.ready() || c.screen != Diving {
                            break;
                        }
                    }
                }
                assert_eq!(c.screen, Report, "site {i}");
                c.tick(&mut g, 1.);
                c.key(&mut g, K::Enter);
                assert_eq!(c.station.lock(i), Some("RECOVERED"));
            }
            assert_eq!(c.station.done, 15);
            assert_eq!(c.station.alloy, 70 + 4 * 45 - 50);
        }
    }
    #[test]
    fn budget_power_connections_and_refunds() {
        let initial = Station::default();
        assert!(initial.modify(0, 2).is_err());
        let s = initial.modify(1, 2).unwrap();
        assert!(s.modify(7, 1).is_err());
        assert_eq!(s.modify(1, 2).unwrap(), initial);
        let s = Station {
            alloy: 300,
            ..initial
        }
        .modify(1, 1)
        .unwrap()
        .modify(0, 3)
        .unwrap();
        assert!(s.modify(1, 1).is_err());
        assert!(s.modify(7, 2).is_err());
        let s = s.modify(5, 5).unwrap().modify(7, 2).unwrap();
        assert!(s.modify(5, 5).is_err());
        assert_eq!(Station::decode(&s.encode()), Some(s));
        assert_eq!(Station::decode("ABYSS1 5 77 000060001"), None);
        assert_eq!(Station::decode("ABYSS1 7 10 00006000X"), None);
    }
    #[test]
    fn checkpoints_pause_loss_and_retry() {
        let path = std::env::temp_dir().join(format!("abyss-test-{}.sav", std::process::id()));
        let mut c = Campaign::fresh(Some(path.clone()));
        let mut g = Game::new();
        c.key(&mut g, K::Enter);
        c.key(&mut g, K::Enter);
        c.key(&mut g, K::KeyB);
        click(&mut c, &mut g, 1220., 290.);
        let mut c = Campaign::load_from(path.clone());
        fs::remove_file(path).unwrap();
        c.checkpoint = None;
        assert!(c.started);
        c.key(&mut g, K::KeyN);
        assert_eq!(c.screen, Confirm);
        c.key(&mut g, K::Escape);
        c.key(&mut g, K::Enter);
        c.key(&mut g, K::Enter);
        assert_eq!(g.dive.unwrap().air, 5);
        c.key(&mut g, K::Escape);
        c.tick(&mut g, 1.);
        assert_eq!(g.time, 0.);
        c.key(&mut g, K::Enter);
        for a in &mut g.aliens {
            a.hp = 0;
        }
        for _ in 0..5 {
            c.key(&mut g, K::Space);
            c.tick(&mut g, 0.1);
        }
        assert_eq!(c.screen, Lost);
        assert_eq!(c.station.done, 0);
        c.key(&mut g, K::KeyR);
        assert_eq!(g.turn, 1);
        assert_eq!(c.station.alloy, 35);
    }
    #[test]
    fn weapon_and_camera_stay_valid_after_moving() {
        let mut c = Campaign::fresh(None);
        let mut g = Game::new();
        c.station.rooms[1] = 4;
        for i in 0..4 {
            c.station.done = (1 << i) - 1;
            c.site = i;
            c.deploy(&mut g);
            for x in -3..=3 {
                for y in -3..=3 {
                    g.goal = (x, y);
                    if g.route().is_empty() {
                        continue;
                    }
                    g.squad[0].pos = tile(x, y);
                    let aim = g.target();
                    let muzzle = diver::muzzle(g.squad[0].pos, 0, g.time, aim);
                    assert!(muzzle.is_finite(), "invalid muzzle at {x} {y} site {i}");
                    for aspect in [1.25, 16. / 9., 2.4] {
                        let projection = g.shoulder(aspect).0.project_point3(aim);
                        assert!(projection.is_finite() && projection.abs().max_element() < 1.);
                    }
                }
            }
        }
    }
    #[test]
    fn special_modules_and_letterboxed_menu() {
        let mut c = Campaign::fresh(None);
        let mut g = Game::new();
        for aspect in [1.25_f32, 2.4] {
            let position = vec2(250. / 800. - 1., 1. - 560. / 450.);
            let ratio = aspect * 9. / 16.;
            c.click(
                &mut g,
                position * vec2((1. / ratio).min(1.), ratio.min(1.)),
                aspect,
            );
            assert_eq!(c.screen, Difficulty);
            c = Campaign::fresh(None);
        }
        c.station.alloy = 100;
        c.station = c.station.modify(1, 2).unwrap().modify(5, 3).unwrap();
        c.deploy(&mut g);
        g.toggle_aim();
        for _ in 0..4 {
            if !g.aim {
                g.toggle_aim();
            }
            g.fire();
            c.tick(&mut g, 2.);
            c.tick(&mut g, 2.);
        }
        assert_eq!(g.squad[0].ap, 0);
        assert_eq!(g.aliens[0].hp, 0);
        assert_eq!(c.screen, Diving);
        assert_eq!(c.reward(), 65);
        c.key(&mut g, K::Escape);
        c.key(&mut g, K::KeyM);
        assert_eq!(c.screen, Chart);
        assert_eq!(c.station.done, 0);
    }

    #[test]
    fn all_waves_fit_dynamic_mesh_buffers() {
        let mut c = Campaign::fresh(None);
        let mut g = Game::new();
        c.station.rooms[1] = 4;
        let aspect = 16. / 9.;
        for site in 0..4 {
            c.station.done = (1 << site) - 1;
            c.site = site;
            c.deploy(&mut g);
            for step in 0..3 {
                if step == 1 {
                    g.toggle_aim();
                    g.fire();
                    g.update(0.01);
                }
                if step == 2 {
                    g.update(1.);
                    g.update(1.1);
                }
                let mut m = actors(&g);
                g.effects(&mut m);
                if g.aim {
                    m.kind = 9.;
                    m.block(Vec3::ZERO, Vec3::splat(40.), 0xffffff);
                }
                hud::overlay(&mut m, &g, g.camera(aspect).0, aspect);
                assert!(m.v.len() <= MAX_VERTICES && m.i.len() <= MAX_INDICES);
                assert!(m.v.iter().all(|v| v.p.is_finite() && v.n.is_finite()));
            }
        }
    }
    #[test]
    fn unopposed_attackers_can_eliminate_the_squad() {
        let mut g = Game::new();
        let mut c = Campaign::fresh(None);
        c.station.done = 7;
        c.station.rooms[1] = 4;
        c.site = 3;
        c.deploy(&mut g);
        for _ in 0..3 {
            c.key(&mut g, K::Space);
            for _ in 0..80 {
                c.tick(&mut g, 0.1);
            }
            if c.screen != Diving {
                break;
            }
        }
        assert_eq!(c.screen, Wiped);
        assert_eq!(g.living(), 0);
        assert_eq!(c.station.done, 7);
        assert_eq!(c.station.alloy, 70);
        c.key(&mut g, K::KeyR);
        assert_eq!(g.living(), 4);
        assert_eq!(g.threats(), 4);
    }
}
