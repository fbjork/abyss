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
struct Game {
    yaw: f32,
    zoom: f32,
    pitch: f32,
    cell: Cell,
    goal: Cell,
    pos: Vec3,
    path: VecDeque<Cell>,
    ap: i32,
    turn: i32,
    ui: bool,
    time: f32,
}
// Breadth-first search on the square dive area. The northwest and
// northeast corners are occupied by the station and reef.
fn route(start: Cell, goal: Cell) -> VecDeque<Cell> {
    let mut queue = VecDeque::from([(start, VecDeque::new())]);
    let mut seen = vec![start];
    while let Some(((x, y), path)) = queue.pop_front() {
        if (x, y) == goal {
            return path;
        }
        for next in [(x + 1, y), (x, y - 1), (x - 1, y), (x, y + 1)] {
            if seen.contains(&next)
                || CRATES.contains(&next)
                || next.0.abs() > 3
                || next.1.abs() > 3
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
impl Game {
    fn new() -> Self {
        Self {
            yaw: 0.,
            zoom: 23.,
            pitch: 0.48,
            cell: (-2, 3),
            goal: (1, -3),
            pos: tile(-2, 3),
            path: VecDeque::new(),
            ap: 12,
            turn: 4,
            ui: true,
            time: 0.,
        }
    }
    fn camera(&self, aspect: f32) -> (Mat4, Vec3) {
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
        let (vp, e) = self.camera(aspect);
        let ray = vp.inverse().project_point3(uv.extend(0.9)) - e;
        let p = e - ray * (e.y / ray.y);
        let to = |q: Vec3| p.dot(q).round() as i32;
        let g = (to(tile(1, 0)), to(tile(0, 1)));
        if self.path.is_empty() && !route(self.cell, g).is_empty() {
            self.goal = g
        }
    }
    fn next(&mut self) {
        if self.path.is_empty() {
            self.turn += 1;
            self.ap = 12
        }
    }
    fn go(&mut self) {
        let path = route(self.cell, self.goal);
        if self.path.is_empty() && path.len() <= self.ap as usize {
            self.ap -= path.len() as i32;
            self.path = path
        }
    }
    fn update(&mut self, dt: f32) {
        self.time += dt;
        if let Some(&(x, y)) = self.path.front() {
            let delta = tile(x, y) - self.pos;
            if delta.length() <= dt * 3. {
                self.pos = tile(x, y);
                self.cell = self.path.pop_front().unwrap()
            } else {
                self.pos += delta.normalize() * dt * 3.
            }
        }
    }
    fn render(&self, g: &Gpu, target: &wgpu::TextureView, w: u32, h: u32) {
        let (vp, eye) = self.camera(w as f32 / h as f32);
        let sun = Mat4::orthographic_rh(-16., 16., -16., 16., 0.1, 70.)
            * Mat4::look_at_rh(vec3(0.36, 1., -0.47) * 30., Vec3::ZERO, Vec3::Y);
        let positions = [
            self.pos,
            vec3(-6.15, 0., 4.1),
            vec3(-0.16, 0., 5.65),
            vec3(1.38, 0., -5.72),
        ];
        let mut data = vp.to_cols_array().to_vec();
        data.extend(sun.to_cols_array());
        data.extend(eye.extend(self.time).to_array());
        data.extend([w as f32, h as f32, self.zoom, self.ui as i32 as f32]);
        for dir in [false, true] {
            for (i, p) in positions.into_iter().enumerate() {
                let (l, d) = lamp(p, i, self.time);
                data.extend(if dir { d } else { l }.extend(0.).to_array())
            }
        }
        data.extend(self.pos.extend(1.).to_array());
        data.extend([self.goal.0 as f32, self.goal.1 as f32, 0., 0.]);
        let mut m = actors(self.time, positions, !self.path.is_empty());
        let n = m.i.len() as u32;
        if self.ui {
            hud::overlay(&mut m, self, vp, w as f32 / h as f32)
        }
        g.draw(target, &data, &m, n)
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
    let tour = std::env::args().any(|x| x == "--tour");
    let retina = std::env::args().any(|x| x == "--retina");
    if tour || retina || std::env::args().any(|x| x == "--capture") {
        let (w, h) = if tour {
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
    let events = EventLoop::new().unwrap();
    let win = std::sync::Arc::new(
        WindowBuilder::new()
            .with_title("ABYSS   /   Relay 07")
            .with_inner_size(winit::dpi::LogicalSize::new(1280, 720))
            .build(&events)
            .unwrap(),
    );
    let surface = inst.create_surface(win.clone()).unwrap();
    let mut size = win.inner_size();
    let mut g = pollster::block_on(Gpu::new(&inst, Some(&surface), size.width, size.height));
    g.resize(&surface, size.width, size.height);
    win.request_redraw();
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
                            match k {
                                K::Escape => el.exit(),
                                K::KeyR => game = Game::new(),
                                K::KeyH => game.ui = !game.ui,
                                K::Space => game.next(),
                                K::KeyQ => game.yaw -= 0.1,
                                K::KeyE => game.yaw += 0.1,
                                _ => (),
                            }
                        }
                    }
                    WindowEvent::MouseWheel { delta, .. } => {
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
                    } if game.ui => {
                        if cursor.x > 1. - 352. / size.width as f32 * size.height as f32 / 900.
                            && cursor.y < -0.81
                        {
                            game.next()
                        } else {
                            let old = game.goal;
                            game.goal = game.cell;
                            game.hover(cursor, size.width as f32 / size.height as f32);
                            if game.goal == game.cell {
                                game.goal = old
                            } else {
                                game.go()
                            }
                        }
                    }
                    WindowEvent::CursorMoved { position, .. } => {
                        let uv = vec2(
                            2. * position.x as f32 / size.width as f32 - 1.,
                            1. - 2. * position.y as f32 / size.height as f32,
                        );
                        if drag {
                            game.yaw += (cursor.x - uv.x) * 2.;
                            game.pitch = (game.pitch + uv.y - cursor.y).clamp(0.24, 1.31)
                        } else {
                            game.hover(uv, size.width as f32 / size.height as f32)
                        }
                        cursor = uv
                    }
                    WindowEvent::RedrawRequested if size.width > 0 && size.height > 0 => {
                        game.update(last.elapsed().as_secs_f32().min(0.1));
                        last = Instant::now();
                        match surface.get_current_texture() {
                            Ok(frame) => {
                                game.render(
                                    &g,
                                    &frame.texture.create_view(&Default::default()),
                                    g.size().0,
                                    g.size().1,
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
        let shader = naga::front::wgsl::parse_str(include_str!("ocean.wgsl")).unwrap();
        let info = Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&shader)
            .unwrap();
        let (source, meta) =
            msl::write_string(&shader, &info, &Default::default(), &Default::default()).unwrap();
        assert!(source.contains("fragment"));
        assert_eq!(meta.entry_point_names.len(), 3);
        for name in meta.entry_point_names {
            name.unwrap();
        }
    }
    #[test]
    fn camera_pick_after_rotation() {
        let mut g = Game::new();
        for angle in [-1.41, 0., 2.2] {
            g.yaw = angle;
            let (vp, _) = g.camera(1.5);
            let uv = vp.project_point3(tile(1, 2)).truncate();
            g.goal = g.cell;
            g.hover(uv, 1.5);
            assert_eq!(g.goal, (1, 2))
        }
    }
    #[test]
    fn movement_and_turn() {
        let mut g = Game::new();
        g.go();
        assert_eq!(g.ap, 3);
        assert!(!g.path.contains(&(0, 0)));
        g.next();
        assert_eq!(g.turn, 4);
        for _ in 0..400 {
            g.update(0.016)
        }
        assert_eq!(g.cell, g.goal);
        g.goal = (-2, 3);
        g.go();
        assert!(g.path.is_empty());
        g.next();
        assert_eq!((g.turn, g.ap), (5, 12));
        g.goal = (0, 0);
        g.go();
        assert!(g.path.is_empty());
    }
    #[test]
    fn scene_geometry() {
        for m in [landscape(), actors(3., [Vec3::ZERO; 4], true)] {
            assert!(m.v.iter().all(|v| v.p.is_finite() && v.n.is_finite()));
            assert!(m.i.iter().all(|&i| (i as usize) < m.v.len()));
        }
    }
}
