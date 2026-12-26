use glam::*;
use std::f32::consts::TAU;
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub p: Vec3,
    pub n: Vec3,
    pub c: Vec3,
    pub kind: f32,
    pub skin: Vec2,
}
pub fn rgb(c: u32) -> Vec3 {
    vec3((c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32) / 255.
}
#[derive(Default)]
pub struct Mesh {
    pub v: Vec<Vertex>,
    pub i: Vec<u32>,
    pub kind: f32,
    pub yaw: f32,
    pub origin: Vec3,
    pub seed: u32,
}
impl Mesh {
    pub fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.
    }
    pub fn add(&mut self, p: Vec3, n: Vec3, c: u32) {
        let q = Quat::from_rotation_y(self.yaw);
        self.v.push(Vertex {
            p: q * p + self.origin,
            n: q * n,
            c: rgb(c),
            kind: self.kind,
            skin: p.xy() + p.z * vec2(0.39, 0.61),
        });
    }
    pub fn quad(&mut self, p: Vec3, x: Vec3, y: Vec3, c: u32) {
        let k = self.v.len() as u32;
        for a in [p - x - y, p + x - y, p + x + y, p - x + y] {
            self.add(a, x.cross(y).normalize(), c)
        }
        self.i.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
    }
    pub fn block(&mut self, p: Vec3, s: Vec3, c: u32) {
        let [a, b, d] = [Vec3::X * s.x, Vec3::Y * s.y, Vec3::Z * s.z];
        for (x, y, z) in [(a, b, d), (b, d, a), (d, a, b)] {
            self.quad(p + z, x, y, c);
            self.quad(p - z, y, x, c)
        }
    }
    pub fn tube(&mut self, a: Vec3, b: Vec3, r: f32, c: u32) {
        self.pipe(a, b, r, r, c, 9)
    }
    pub fn pipe(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, c: u32, l: u32) {
        let z = (b - a).normalize_or_zero();
        if z == Vec3::ZERO {
            return;
        }
        let (x, y) = z.any_orthonormal_pair();
        let k = self.v.len() as u32;
        for j in 0..=l {
            let t = TAU * j as f32 / l as f32;
            let n = x * t.cos() + y * t.sin();
            self.add(a + n * r, n, c);
            self.add(b + n * s, n, c);
            if j > 0 {
                let k = k + j * 2;
                self.i.extend([k - 2, k - 1, k, k, k - 1, k + 1]);
                if j > 1 {
                    self.i
                        .extend([k - 2, k, k - j * 2, k - 1, k + 1, k - j * 2 + 1])
                }
            }
        }
    }
    pub fn ball(&mut self, p: Vec3, s: Vec3, c: u32, l: u32) {
        let k = self.v.len() as u32;
        for j in 0..=l {
            let t = (j as f32 / l as f32 - 0.5) * TAU * 0.5;
            for i in 0..=l * 2 {
                let a = i as f32 * TAU / (l * 2) as f32;
                let n = vec3(t.cos() * a.cos(), t.sin(), t.cos() * a.sin());
                let rough = if self.kind == 2. {
                    1. + 0.125
                        * ((n.x * 9. + p.z).sin()
                            + (11. * n.z + p.x).cos()
                            + (n.y * 8. + p.y).sin())
                } else {
                    1.
                };
                self.add(p + n * s * rough, (n / s).normalize(), c);
                if i * j > 0 {
                    let b = k + j * (2 * l + 1) + i;
                    let a = b - l * 2 - 1;
                    self.i.extend([a - 1, a, b, b, b - 1, a - 1]);
                }
            }
        }
    }
    pub fn bead(&mut self, p: Vec3, r: f32, c: u32) {
        self.ball(p, Vec3::splat(r), c, 5)
    }
}
