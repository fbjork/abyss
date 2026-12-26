mod campaign;
mod hostile;
mod motion;
mod music;
mod research;
mod sound;
use research::Project;
use sound::Cue;
mod xeno;
use campaign::{Campaign, Screen};
mod combat;
use combat::*;
mod diver;
mod gpu;
mod hud;
mod materials;
mod mesh;
mod world;
use glam::*;
use gpu::*;
use std::{collections::VecDeque, time::Instant};
use winit::{
    event::*,
    event_loop::EventLoop,
    keyboard::{KeyCode as K, PhysicalKey},
    window::WindowBuilder,
};
use world::*;
type Cell = (i32, i32);
fn globe(time: f32) -> (f32, f32, f32, f32) {
    (1115., 450., 373., -0.56 + 0.17 * (time * 0.085).sin())
}
struct Game {
    tech: u32,
    dive: Option<campaign::Dive>,
    yaw: f32,
    zoom: f32,
    pitch: f32,
    squad: [Member; 4],
    active: usize,
    aim: bool,
    aliens: Vec<hostile::Alien>,
    lock: usize,
    strike: Option<hostile::Strike>,
    notice: Option<(hostile::Strike, f32)>,
    sounds: Vec<Cue>,
    shot: Option<Shot>,
    goal: Cell,

    path: VecDeque<Cell>,

    turn: i32,
    ui: bool,
    time: f32,
}
// Breadth-first search on the square dive area. The northwest and
// northeast corners are occupied by the station and reef.
impl Game {
    fn has(&self, p: Project) -> bool {
        self.tech & p.bit() != 0
    }
    fn max_life(&self) -> u8 {
        HEALTH + self.has(Project::Trauma) as u8
    }
    fn base_ap(&self) -> i32 {
        12 + 2 * self.has(Project::Warden) as i32 + self.has(Project::Drills) as i32
    }
    fn route(&self) -> VecDeque<Cell> {
        let start = self.squad[self.active].cell;
        let goal = self.goal;
        if goal.0.abs() > 3 || goal.1.abs() > 3 {
            return VecDeque::new();
        }
        let mut queue = VecDeque::from([(start, VecDeque::new())]);
        let mut seen = vec![start];
        while let Some(((x, y), path)) = queue.pop_front() {
            if (x, y) == goal {
                return path;
            }
            for next in [(x + 1, y), (x, y - 1), (x - 1, y), (x, y + 1)] {
                if seen.contains(&next)
                    || CRATES.contains(&next)
                    || self
                        .dive
                        .is_some_and(|d| campaign::SITES[d.site].blocked.contains(&next))
                    || self
                        .squad
                        .iter()
                        .any(|unit| unit.life > 0 && unit.cell == next)
                    || ((next.0.abs() > 3 || next.1.abs() > 3)
                        && !matches!(
                            next,
                            (-2, 4..=7) | (-1, 4) | (2, 4) | (3, 4..=5) | (-2, -5) | (-1, -5..=-4)
                        ))
                    || matches!(next, (-3, -3) | (3, -2) | (3, -3) | (-2, -3) | (-3, -2))
                {
                    continue;
                }
                seen.push(next);
                let mut p = path.clone();
                p.push_back(next);
                queue.push_back((next, p))
            }
        }
        VecDeque::new()
    }
    fn new() -> Self {
        Self {
            tech: 0,
            dive: None,
            yaw: 0.,
            zoom: 23.,
            pitch: 0.48,
            active: 0,
            aim: false,
            aliens: vec![hostile::Alien::new(hostile::Species::Siren, 6.88, -3.88)],
            lock: 0,
            strike: None,
            notice: None,
            sounds: Vec::new(),
            shot: None,
            squad: std::array::from_fn(|i| Member {
                gait: motion::Gait::new(DIR[i]),
                cell: START[i],
                pos: [
                    tile(-2, 3),
                    vec3(-6.15, 0., 4.1),
                    vec3(-0.16, 0., 5.65),
                    vec3(1.38, 0., -5.72),
                ][i],
                loaded: true,
                ap: 12,
                life: 4,
            }),
            goal: (1, -3),

            path: VecDeque::new(),

            turn: 4,
            ui: true,
            time: 0.,
        }
    }
    fn camera(&self, aspect: f32) -> (Mat4, Vec3) {
        if self.aim {
            return self.shoulder(aspect);
        }
        let eye = Quat::from_rotation_y(self.yaw)
            * vec3(0., self.pitch.sin(), self.pitch.cos())
            * self.zoom;
        (
            Mat4::perspective_rh(0.506, aspect, 0.12, 105.)
                * Mat4::look_at_rh(eye, Vec3::ZERO, Vec3::Y),
            eye,
        )
    }
    fn hover(&mut self, uv: Vec2, aspect: f32) {
        if self.aim || !self.ready() {
            return;
        }
        let (vp, e) = self.camera(aspect);
        let ray = vp.inverse().project_point3(uv.extend(0.9)) - e;
        if ray.y >= -0.0001 {
            return;
        }
        let p = e - ray * (e.y / ray.y);
        let to = |q: Vec3| p.dot(q).round() as i32;
        let g = (to(tile(1, 0)), to(tile(0, 1)));
        self.goal = g;
        if self.route().is_empty() {
            self.goal = self.squad[self.active].cell
        }
    }
    // Input is normalized to the same 900-unit canvas as the HUD.
    fn click(&mut self, cursor: Vec2, aspect: f32) {
        if !self.ready() {
            return;
        }
        let w = aspect * 900.;
        let pt = vec2((1. + cursor.x) * w * 0.5, (1. - cursor.y) * 450.);
        let button =
            |x: f32, width: f32| (818.0..=874.0).contains(&pt.y) && (x..=x + width).contains(&pt.x);
        if self.ui {
            if button(w - 176., 153.) {
                return self.next();
            }
            if w > 1090. {
                if button(w * 0.5 - 192., 184.) {
                    return self.cycle();
                }
                if button(w * 0.5, 192.) {
                    return if self.aim {
                        self.fire()
                    } else {
                        self.toggle_aim()
                    };
                }
                if self.aim && (pt.x - w * 0.5).abs() < 65. && (778.0..808.).contains(&pt.y) {
                    return self.toggle_aim();
                }
            }
        }
        if self.aim {
            return self.fire();
        }
        if !self.ui {
            return;
        }
        let vp = self.camera(aspect).0;
        // Give rescue markers priority when a swimming enemy overlaps one.
        let distance =
            |p: Vec3| ((vp.project_point3(p).truncate() - cursor) * vec2(aspect, 1.)).length();
        if let Some(d) = self.dive {
            for (i, &(x, z)) in campaign::SITES[d.site].points.iter().enumerate() {
                if d.found & (1 << i) == 0 && distance(tile(x, z)) < 0.045 {
                    self.goal = (x, z);
                    return self.go();
                }
            }
        }
        let mut best = f32::MAX;
        for (i, a) in self.aliens.iter().enumerate() {
            if a.hp == 0 {
                continue;
            }
            let center = a.center(self.time);
            let q = vp.project_point3(center);
            let label = vec2(
                (1. + q.x) * w * 0.5,
                ((1. - q.y) * 450. - 88.).max(68.) + 20.,
            );
            if self.dive.is_some() && (pt - label).abs().cmple(vec2(63., 20.)).all() {
                self.lock = i;
                return self.toggle_aim();
            }
            let r = distance(center);
            let radius = (vp.project_point3(center + Vec3::Y) - vp.project_point3(center))
                .y
                .abs()
                .max(0.06);
            if r < radius * 1.28 && r < best {
                best = r;
                self.lock = i;
            }
        }
        if best < f32::MAX {
            self.toggle_aim()
        } else {
            self.hover(cursor, aspect);
            self.go()
        }
    }
    fn next(&mut self) {
        if self.ready() {
            self.aim = false;
            self.alien_turn(if self.dive.is_some() {
                0
            } else {
                self.aliens.len()
            });
        }
    }
    fn go(&mut self) {
        if self.aim {
            return;
        }
        let path = self.route();
        if self.path.is_empty() && path.len() <= self.squad[self.active].ap as usize {
            self.squad[self.active].ap -= path.len() as i32;
            self.path = path
        }
    }
    fn update(&mut self, dt: f32) {
        self.time += dt;
        let reacting = self.strike.is_some();
        self.tick_strike(dt);
        if reacting {
            return;
        }
        self.tick_shot(dt);
        if let Some(&(x, y)) = self.path.front() {
            let delta = tile(x, y) - self.squad[self.active].pos;
            let next = self.path.get(1).map(|&(a, b)| tile(a, b) - tile(x, y));
            let gait = &mut self.squad[self.active].gait;
            let left = gait.phase < 0.5;
            let step = gait.advance(delta, next, dt);
            if left != (gait.phase < 0.5) && gait.weight > 0.1 {
                self.sounds.push(Cue::Boot(left));
            }
            if step >= delta.length() {
                self.squad[self.active].pos = tile(x, y);
                self.squad[self.active].cell = self.path.pop_front().unwrap();
                let mut rescued = false;
                if let Some(d) = &mut self.dive {
                    for (i, &point) in campaign::SITES[d.site].points.iter().enumerate() {
                        if point == (x, y) && d.found & (1 << i) == 0 {
                            rescued = true;
                            d.found |= 1 << i;
                        }
                    }
                    if rescued {
                        if self.has(Project::Rescue) {
                            self.squad[self.active].ap += 3;
                        }
                        if self.has(Project::Triage) {
                            let hp = self.max_life();
                            for u in &mut self.squad {
                                if u.life > 0 {
                                    u.life = (u.life + 1).min(hp);
                                }
                            }
                        }
                    }
                    self.intercept();
                }
            } else {
                self.squad[self.active].pos += delta.normalize() * step
            }
        }
    }
    fn key(&mut self, k: K) {
        match k {
            K::Escape if self.aim => self.toggle_aim(),
            K::Tab => self.cycle(),
            K::KeyA => self.toggle_aim(),
            K::KeyT if self.ready() => self.select_next(),
            K::KeyF | K::Enter => self.fire(),

            K::KeyH => self.ui = !self.ui,
            K::Space => self.next(),
            K::KeyQ if !self.aim => self.yaw -= 0.1,
            K::KeyE if !self.aim => self.yaw += 0.1,
            _ => (),
        }
    }
    fn render(&self, g: &Gpu, target: &wgpu::TextureView, w: u32, h: u32) {
        self.draw(g, target, w, h, None, Vec2::ZERO)
    }
    fn draw(
        &self,
        g: &Gpu,
        target: &wgpu::TextureView,
        w: u32,
        h: u32,
        menu: Option<&Campaign>,
        cursor: Vec2,
    ) {
        let aspect = w as f32 / h as f32;
        let title = menu.is_some_and(|c| {
            matches!(
                c.screen,
                Screen::Title | Screen::Difficulty | Screen::Confirm
            )
        });
        let (vp, eye) = if title {
            let eye = vec3(0., 0., 5.7);
            (
                Mat4::perspective_rh(0.55, aspect, 0.1, 95.)
                    * Mat4::look_at_rh(eye, Vec3::ZERO, Vec3::Y),
                eye,
            )
        } else {
            self.camera(aspect)
        };
        let sun = Mat4::orthographic_rh(-16., 16., -16., 16., 0.1, 70.)
            * Mat4::look_at_rh(vec3(0.36, 1., -0.47) * 30., Vec3::ZERO, Vec3::Y);
        let positions = self.squad.map(|u| u.pos);
        let aimed = self.aim.then_some(self.target());
        let mut data = vp.to_cols_array().to_vec();
        data.extend(sun.to_cols_array());
        data.extend(eye.extend(self.time).to_array());
        data.extend([
            w as f32,
            h as f32,
            if title {
                -1.
            } else if self.aim {
                5.
            } else {
                self.zoom
            },
            (self.ui && !self.aim) as i32 as f32,
        ]);
        for dir in [false, true] {
            for (i, p) in positions.into_iter().enumerate() {
                let (l, d) = lamp(
                    p,
                    i,
                    self.time,
                    aimed.filter(|_| i == self.active),
                    self.squad[i].gait,
                );
                data.extend(
                    if dir { d } else { l }
                        .extend(self.squad[i].life as f32)
                        .to_array(),
                )
            }
        }
        data.extend(
            self.squad[self.active]
                .pos
                .extend(self.dive.map_or(0., |d| d.site as f32))
                .to_array(),
        );
        if title {
            let (x, y, r, lon) = globe(self.time);
            data.extend([x, y, r, lon]);
        } else {
            data.extend([
                self.goal.0 as f32,
                self.goal.1 as f32,
                self.kick(),
                self.impact(),
            ]);
        }
        let aspect = w as f32 / h as f32;
        if let Some(c) = menu {
            if matches!(c.screen, Screen::Base | Screen::Chart | Screen::Lab) {
                let mut m = mesh::Mesh::default();
                c.overlay(&mut m, cursor, aspect, self);
                return g.draw_ui(target, &data, &m);
            }
        }
        let mut m = if title {
            mesh::Mesh::default()
        } else {
            actors(self)
        };
        self.effects(&mut m);
        let n = m.i.len() as u32;
        if self.aim {
            m.kind = 9.;
            m.block(eye, Vec3::new(42., 22., 42.), 0xffffff);
        }
        if let Some(c) = menu {
            c.overlay(&mut m, cursor, aspect, self);
        } else if self.ui {
            hud::overlay(&mut m, self, vp, w as f32 / h as f32)
        }
        g.draw(target, &data, &m, n, !title)
    }
}
fn main() {
    let inst = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: if cfg!(target_os = "macos") {
            wgpu::Backends::METAL
        } else {
            wgpu::Backends::all()
        },
        ..Default::default()
    });
    let mut game = Game::new();
    if std::env::args().any(|a| a == "--intro-tour") {
        std::fs::create_dir_all("intro").unwrap();
        music::preview();
        let (w, h) = (960, 540);
        let gpu = pollster::block_on(Gpu::new(&inst, None, w, h));
        let tex = texture(&gpu.device, w, h, gpu.format, wgpu::TextureUsages::COPY_SRC);
        let view = tex.create_view(&Default::default());
        let title = Campaign::fresh(None);
        game.aim = true;
        game.ui = false;
        for i in 0..60 {
            game.time = i as f32 / 12.;
            game.draw(&gpu, &view, w, h, Some(&title), Vec2::ZERO);
            gpu.capture(&tex, w, h, &format!("intro/{i:03}.png"));
        }
        game = Game::new();
        game.ui = false;
        game.zoom = 12.;
        game.pitch = 0.47;
        game.goal = (1, 1);
        game.go();
        assert!(!game.path.is_empty());
        for i in 60..120 {
            game.render(&gpu, &view, w, h);
            gpu.capture(&tex, w, h, &format!("intro/{i:03}.png"));
            for _ in 0..5 {
                game.update(1. / 60.);
            }
        }
        assert!(game.path.is_empty());
        return;
    }
    if std::env::args().any(|a| a == "--title") {
        let (w, h) = (1920, 1080);
        let gpu = pollster::block_on(Gpu::new(&inst, None, w, h));
        let tex = texture(&gpu.device, w, h, gpu.format, wgpu::TextureUsages::COPY_SRC);
        game.aim = true;
        game.ui = false;
        game.draw(
            &gpu,
            &tex.create_view(&Default::default()),
            w,
            h,
            Some(&Campaign::fresh(None)),
            Vec2::ZERO,
        );
        gpu.capture(&tex, w, h, "title.png");
        return;
    }
    let assault = std::env::args().any(|x| x == "--assault-tour");
    if std::env::args().any(|x| x == "--sound-tour") {
        campaign::sound_tour(&inst);
        return;
    }
    if assault || std::env::args().any(|x| x == "--campaign-preview") {
        campaign::preview(&inst, assault);
        return;
    }
    let species = std::env::args().any(|x| x == "--species");
    let combat_tour = std::env::args().any(|x| x == "--combat-tour");
    let aim_capture = std::env::args().any(|x| x == "--aim");
    let previews = std::env::args().any(|x| x == "--aim-preview");
    let tour = std::env::args().any(|x| x == "--tour");
    let retina = std::env::args().any(|x| x == "--retina");
    if combat_tour
        || species
        || aim_capture
        || previews
        || tour
        || retina
        || std::env::args().any(|x| x == "--capture")
    {
        let (w, h) = if combat_tour {
            (768, 432)
        } else if species {
            (1280, 720)
        } else if tour || previews {
            (960, 540)
        } else if retina {
            (2560, 1440)
        } else {
            (1920, 1080)
        };
        let g = pollster::block_on(Gpu::new(&inst, None, w, h));
        assert_eq!(
            g.size(),
            (w, h),
            "Capture exceeds this adapter’s maximum resolution"
        );
        let tex = texture(&g.device, w, h, g.format, wgpu::TextureUsages::COPY_SRC);
        let view = tex.create_view(&Default::default());
        if species {
            use hostile::Species::*;
            game.ui = false;
            game.aim = true;
            for kind in [Warden, Reaver, Siren, Knifefin, Husk] {
                game.aliens[0] = hostile::Alien::new(kind, -1.45, -3.1);
                game.aliens[0].yaw = -0.65;
                game.render(&g, &view, w, h);
                g.capture(&tex, w, h, &format!("dive-species-{}.png", kind.name()));
            }
            return;
        }
        if combat_tour {
            std::fs::create_dir_all("combat").unwrap();
            for frame in 0..84 {
                match frame {
                    6 => game.toggle_aim(),
                    14 | 32 | 53 | 70 => game.fire(),
                    26 | 46 | 64 => game.cycle(),
                    _ => {}
                }
                game.render(&g, &view, w, h);
                g.capture(&tex, w, h, &format!("combat/{frame:03}.png"));
                game.update(1. / 12.);
            }
            assert_eq!(game.threats(), 0);
            return;
        }
        if aim_capture {
            game.toggle_aim();
            game.render(&g, &view, w, h);
            g.capture(&tex, w, h, "aim.png");
            return;
        }
        if previews {
            game.toggle_aim();
            for i in 0..4 {
                game.render(&g, &view, w, h);
                g.capture(&tex, w, h, &format!("aim-{i}.png"));
                game.cycle();
            }
            return;
        }
        if tour {
            std::fs::create_dir_all("tour").unwrap();
        }
        for i in 0..if tour { 144 } else { 1 } {
            if i == 31 {
                game.go()
            }
            let phase = (i as f32 / 143. * std::f32::consts::PI).sin().powi(2);
            game.yaw = phase * 0.37;
            game.pitch = 0.48 + phase * 0.14;
            game.zoom = 23. - phase * 4.;
            game.render(&g, &view, w, h);
            let name = if tour {
                format!("tour/{i:03}.png")
            } else {
                if retina {
                    "retina.png".into()
                } else {
                    "relay.png".into()
                }
            };
            g.capture(&tex, w, h, &name);
            game.update(1. / 24.);
        }
        return;
    }
    let mut campaign = Campaign::load();
    game.aim = true;
    game.ui = false;
    let events = EventLoop::new().unwrap();
    let win = std::sync::Arc::new(
        WindowBuilder::new()
            .with_title("ABYSS   /   The Ninth Bell")
            .with_inner_size(winit::dpi::LogicalSize::new(1280, 720))
            .build(&events)
            .unwrap(),
    );
    let surface = inst.create_surface(win.clone()).unwrap();
    let mut size = win.inner_size();
    let mut g = pollster::block_on(Gpu::new(&inst, Some(&surface), size.width, size.height));
    g.resize(&surface, size.width, size.height);
    win.request_redraw();
    let audio = music::Audio::new();
    let mut last = Instant::now();
    let mut drag = false;
    let mut cursor = Vec2::ZERO;
    events
        .run(move |event, el| {
            if let Event::WindowEvent { event, .. } = event {
                match event {
                    WindowEvent::CloseRequested => el.exit(),
                    WindowEvent::Resized(s) => {
                        size = s;
                        if size.width > 0 && size.height > 0 {
                            g.resize(&surface, size.width, size.height);
                            win.request_redraw()
                        }
                    }
                    WindowEvent::KeyboardInput { event, .. } if event.state.is_pressed() => {
                        if let PhysicalKey::Code(k) = event.physical_key {
                            if event.repeat && !matches!(k, K::KeyQ | K::KeyE) {
                                return;
                            }
                            if campaign.key(&mut game, k) {
                                el.exit();
                            }
                        }
                    }
                    WindowEvent::MouseWheel { delta, .. }
                        if campaign.screen == Screen::Diving && !game.aim =>
                    {
                        let z = match delta {
                            MouseScrollDelta::LineDelta(_, y) => y,
                            MouseScrollDelta::PixelDelta(p) => p.y as f32 * 0.03,
                        };
                        game.zoom = (game.zoom - z).clamp(9., 34.)
                    }
                    WindowEvent::MouseInput {
                        button: MouseButton::Right,
                        state,
                        ..
                    } => drag = state.is_pressed(),
                    WindowEvent::MouseInput {
                        button: MouseButton::Left,
                        state: ElementState::Pressed,
                        ..
                    } => {
                        if size.width > 0 && size.height > 0 {
                            campaign.click(
                                &mut game,
                                cursor,
                                size.width as f32 / size.height as f32,
                            );
                        }
                    }
                    WindowEvent::CursorMoved { position, .. } => {
                        let uv = vec2(
                            2. * position.x as f32 / size.width as f32 - 1.,
                            1. - 2. * position.y as f32 / size.height as f32,
                        );
                        if campaign.screen != Screen::Diving {
                            cursor = uv;
                            return;
                        }
                        if drag && !game.aim {
                            game.yaw += (cursor.x - uv.x) * 2.;
                            game.pitch = (game.pitch + uv.y - cursor.y).clamp(0.24, 1.31)
                        } else {
                            game.hover(uv, size.width as f32 / size.height as f32)
                        }
                        cursor = uv
                    }
                    WindowEvent::RedrawRequested if size.width > 0 && size.height > 0 => {
                        campaign.tick(&mut game, last.elapsed().as_secs_f32().min(0.1));
                        audio.set(
                            campaign.music_on(),
                            campaign.screen == Screen::Diving,
                            &mut game,
                        );
                        last = Instant::now();
                        match surface.get_current_texture() {
                            Ok(frame) => {
                                game.draw(
                                    &g,
                                    &frame.texture.create_view(&Default::default()),
                                    g.size().0,
                                    g.size().1,
                                    (campaign.screen != Screen::Diving).then_some(&campaign),
                                    cursor,
                                );
                                frame.present()
                            }
                            Err(wgpu::SurfaceError::OutOfMemory) => el.exit(),
                            Err(_) => g.resize(&surface, size.width, size.height),
                        }
                        win.request_redraw()
                    }
                    _ => (),
                }
            }
        })
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metal_shader_translation() {
        use naga::{back::msl, valid::*};
        for (shader, count) in [
            (include_str!("ocean.wgsl"), 4),
            (include_str!("finish.wgsl"), 2),
        ] {
            let shader = naga::front::wgsl::parse_str(shader).unwrap();
            let info = Validator::new(ValidationFlags::all(), Capabilities::empty())
                .validate(&shader)
                .unwrap();
            let (source, meta) =
                msl::write_string(&shader, &info, &Default::default(), &Default::default())
                    .unwrap();
            assert!(source.contains("fragment"));
            assert_eq!(meta.entry_point_names.len(), count);
            for name in meta.entry_point_names {
                name.unwrap();
            }
        }
    }
    #[test]
    fn camera_pick_after_rotation() {
        let mut g = Game::new();
        for angle in [-1.41, 0., 2.2] {
            g.yaw = angle;
            let (vp, _) = g.camera(1.5);
            let uv = vp.project_point3(tile(1, 2)).truncate();
            g.goal = g.squad[g.active].cell;
            g.hover(uv, 1.5);
            assert_eq!(g.goal, (1, 2))
        }
    }
    #[test]
    fn each_diver_walks_and_keeps_the_last_heading() {
        for (i, goal) in [(1, 1), (-1, 2), (2, 2), (0, -2)].into_iter().enumerate() {
            let mut g = Game::new();
            g.active = i;
            g.goal = goal;
            g.go();
            let &(x, z) = g.path.iter().rev().nth(1).unwrap();
            let heading = (tile(goal.0, goal.1) - tile(x, z)).normalize();
            let mut walking = false;
            for _ in 0..600 {
                g.update(1. / 60.);
                walking |= g.squad[i].gait.weight > 0.95;
                if g.path.is_empty() {
                    break;
                }
            }
            let member = g.squad[i];
            assert!(walking && g.path.is_empty());
            assert_eq!(member.cell, goal);
            assert_eq!(member.gait.weight, 0.);
            assert!(heading.dot(Quat::from_rotation_y(member.gait.yaw) * Vec3::Z) > 0.999);
        }
    }
    #[test]
    fn movement_and_turn() {
        let mut g = Game::new();
        g.go();
        assert_eq!(g.squad[g.active].ap, 3);
        assert!(!g.path.contains(&(0, 0)));
        g.next();
        assert_eq!(g.turn, 4);
        for _ in 0..400 {
            g.update(0.016)
        }
        assert_eq!(g.squad[g.active].cell, g.goal);
        g.goal = (-2, 3);
        g.go();
        assert!(g.path.is_empty());
        g.next();
        assert_eq!((g.turn, g.squad[g.active].ap), (5, 12));
        g.goal = (0, 0);
        g.go();
        assert!(g.path.is_empty());
    }
    #[test]
    fn click_to_aim_switch_shoot_and_return() {
        let mut g = Game::new();
        let aspect = 16. / 9.;
        let ndc = |x: f32, y: f32| vec2(x / 800. - 1., 1. - y / 450.);
        g.click(
            g.camera(aspect).0.project_point3(g.target()).truncate(),
            aspect,
        );
        assert!(g.aim);
        g.click(ndc(700., 840.), aspect);
        assert_eq!(g.active, 1);
        g.click(ndc(900., 840.), aspect);
        assert!(g.shot.is_some());
        g.update(2.);
        g.click(ndc(800., 794.), aspect);
        assert!(!g.aim);
        assert_eq!(g.squad[1].ap, 8);
        g.click(ndc(1480., 845.), aspect);
        assert_eq!(g.squad[1].ap, 12);
    }
    #[test]
    fn scene_geometry() {
        for m in [landscape(), actors(&Game::new())] {
            assert!(m.v.iter().all(|v| v.p.is_finite() && v.n.is_finite()));
            assert!(m.i.iter().all(|&i| (i as usize) < m.v.len()));
        }
    }
}
