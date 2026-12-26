use crate::mesh::Mesh;
use glam::{vec3 as v, *};
use std::f32::consts::TAU;
const Z: Vec3 = Vec3::Z;
const Y: Vec3 = Vec3::Y;
const VOID: u32 = 0x080519;
const SHELL: u32 = 0x22303e;
const RIDGE: u32 = 0x53566b;
const FANG: u32 = 0xa6b3bb;
const FIRE: u32 = 0xff280d;
const ICE: u32 = 0x52fcff;
const ARC: u32 = 0xe770ff;
fn radial(a: f32) -> Vec3 {
    v(a.cos(), a.sin(), 0.)
}

// A folded chitin blade with a raised spine and a translucent cutting edge.
fn blade(m: &mut Mesh, root: Vec3, mid: Vec3, tip: Vec3, width: Vec3, c: u32) {
    let normal = (tip - root).cross(width).normalize_or_zero();
    let spine = mid + normal * width.length() * 0.62;
    let rim = [root, mid - width, tip, mid + width, root];
    for j in 0..4 {
        let n = (rim[j] - spine)
            .cross(rim[j + 1] - spine)
            .normalize_or_zero();
        let k = m.v.len() as u32;
        m.add(spine, n, RIDGE);
        m.add(rim[j], n, if j == 2 { c } else { SHELL });
        m.add(rim[j + 1], n, if j == 1 { c } else { VOID });
        m.i.extend([k, k + 1, k + 2]);
    }
    m.pipe(mid - width, tip, width.length() * 0.064, 0.002, c, 5);
}
// Deep sockets and slitted pupils. The lids close over each eye in a short pulse.
fn eye(m: &mut Mesh, p: Vec3, r: f32, tilt: f32, t: f32, iris: u32) {
    let first = m.v.len();
    let open = 1. - 0.94 * ((t * 1.37).cos().max(0.)).powi(96);
    m.ball(p, v(1.18, 0.75, 0.63) * r, 0x100d1a, 9);
    let lens = p + Z * r * 0.45;
    m.ball(lens, v(1., 0.61 * open, 0.51) * r, 0x050817, 10);
    m.ball(
        lens + Z * r * 0.33,
        v(0.49, 0.385 * open, 0.24) * r,
        iris,
        9,
    );
    m.ball(
        lens + Z * r * 0.55,
        v(0.14, 0.395 * open, 0.13) * r,
        0x070311,
        7,
    );
    m.bead(
        lens + v(-0.28, 0.21 * open, 0.57) * r,
        r * 0.116 * open,
        0xfffffa,
    );
    for s in [-1., 1.] {
        let pt = |j: f32| {
            let a = j * TAU / 20.;
            p + v(1.07 * a.cos(), s * 0.57 * a.sin(), 0.5 * a.sin()) * r
        };
        for j in 0..10 {
            m.tube(
                pt(j as f32),
                pt((j + 1) as f32),
                r * if s > 0. { 0.21 } else { 0.12 },
                RIDGE,
            );
        }
    }
    let yaw = Quat::from_rotation_y(m.yaw);
    let q = yaw * Quat::from_rotation_z(tilt) * yaw.inverse();
    let origin = m.origin + yaw * p;
    for v in &mut m.v[first..] {
        v.p = origin + q * (v.p - origin);
        v.n = q * v.n;
    }
}

fn face(m: &mut Mesh, p: Vec3, size: f32, heavy: bool, t: f32, glow: u32) {
    let first = m.v.len();
    let bone = if heavy { 0xbb8c83 } else { 0x88b7ae };
    let skin = if heavy { 0x784558 } else { 0x407974 };
    let at = |x, y, z| p + size * v(x, y, z);
    let gape = 0.032 * (1. + (t * 2.8).sin());
    m.ball(p, v(0.254, 0.318, 0.26) * size, skin, 17);
    m.ball(at(0., 0.13, -0.11), v(0.27, 0.236, 0.34) * size, skin, 13);
    m.ball(
        at(0., -0.171, 0.184),
        v(0.145, 0.098 + gape, 0.104) * size,
        0x200c18,
        10,
    );
    m.ball(
        at(0., -0.254 - gape, 0.168),
        v(0.136, 0.077, 0.123) * size,
        skin,
        9,
    );
    for side in [-1., 1.] {
        let pt = |x: f32, y, z| at(side * x, y, z);
        m.ball(
            pt(0.181, -0.069, 0.123),
            v(0.088, 0.146, 0.11) * size,
            skin,
            10,
        );
        eye(
            m,
            pt(0.128, 0.032, 0.213),
            0.085 * size,
            side * 0.58,
            t + 1.,
            glow,
        );
        if heavy {
            eye(
                m,
                pt(0.185, 0.149, 0.146),
                0.044 * size,
                side * 0.73,
                t + 1.1,
                glow,
            );
        }
        // Follow the curve of the skull from the inner brow to the swept-back temple.
        for j in 0..5 {
            let h = j as f32 * 0.039;
            let ridge = |k: usize| {
                let a = k as f32 * 0.15;
                let y = 0.049 + h + 0.096 * a.sin() + 0.01 * (3. * a).sin();
                let radius = (1. - (y / 0.371).powi(2)).max(0.1).sqrt();
                pt(
                    0.028 + 0.257 * a.sin() * radius,
                    y,
                    0.283 * a.cos() * radius - 0.015,
                )
            };
            for k in 0..13 {
                let w = if j == 0 { 0.037 } else { 0.015 };
                let radius = |k: usize| size * w * (1. - 0.055 * k as f32);
                m.pipe(
                    ridge(k),
                    ridge(k + 1),
                    radius(k),
                    radius(k + 1),
                    if j == 0 { bone } else { skin },
                    7,
                );
            }
        }
        // Grooves along the jaw, with a darker membrane behind them.
        for j in 0..5 {
            let h = j as f32 * 0.027;
            let a = pt(0.247, -0.012 - h, 0.142 - h * 0.4);
            let b = pt(0.208, -0.062 - h, 0.215);
            let c = pt(0.126, -0.097 - h, 0.253);
            m.pipe(a, b, 0.017 * size, 0.013 * size, skin, 6);
            m.pipe(b, c, 0.013 * size, 0.006 * size, bone, 6);
        }
        m.ball(
            pt(0.038, -0.079, 0.25),
            v(0.017, 0.031, 0.018) * size,
            VOID,
            6,
        );
        let joint = pt(0.158 + gape, -0.231, 0.289);
        m.pipe(
            pt(0.208, -0.083, 0.141),
            joint,
            0.053 * size,
            0.037 * size,
            skin,
            10,
        );
        m.pipe(
            joint,
            pt(0.074, -0.351 - gape, 0.36),
            0.037 * size,
            0.002 * size,
            bone,
            9,
        );
        for j in 0..4 {
            let a = 0.016 + j as f32 * 0.029;
            let z = 0.292 - a * a * 2.;
            m.pipe(
                pt(a, -0.105, z),
                pt(
                    a * 0.92,
                    -0.15 - a * 0.44 - (j % 2) as f32 * 0.034,
                    z + 0.026,
                ),
                size * 0.019,
                size * 0.001,
                FANG,
                7,
            );
            m.pipe(
                pt(a, -0.244 - gape, z),
                pt(a * 1.07, -0.205 - gape + 0.018 * (j % 2) as f32, z + 0.018),
                size * 0.014,
                size * 0.001,
                FANG,
                6,
            );
        }
    }
    // Break up the sheen with mottling fixed in skull space.
    let yaw = Quat::from_rotation_y(m.yaw);
    for vert in &mut m.v[first..] {
        if vert.c.max_element() < 0.98 {
            let local = (yaw.inverse() * (vert.p - m.origin) - p) / size;
            let striae = (local.y * 112. + (local.z * 42.).sin() * 2. + local.x.abs() * 35.).sin();
            let spots = (local.x * 83.).cos() * (local.y * 55. + local.z * 72.).sin();
            vert.c *= 0.84 + 0.13 * striae + 0.25 * spots;
        }
    }
}

// Three counter-rotating ranks surround a suspended incandescent cleft.
pub fn siren(m: &mut Mesh, t: f32) {
    let breath = (t * 1.34).sin();
    m.ball(Vec3::ZERO, v(0.64, 0.69, 0.55), VOID, 24);
    for i in 0..27 {
        let a = i as f32 * 2.39996 + t * 0.035;
        let d = radial(a);
        let side = Z.cross(d);
        let f = (i % 3) as f32;
        let length = 1.02 + 0.27 * f + 0.19 * (a * 7. + t).cos();
        let mid = d * (0.75 + f * 0.076) + side * 0.26 - Z * 0.33;
        let end = d * length - side * (0.23 + 0.21 * (a + t).sin()) - Z * (0.32 + 0.55 * f);
        blade(
            m,
            d * 0.28 + Z * 0.11,
            mid,
            end,
            side * 0.175,
            if i % 4 == 0 { FIRE } else { FANG },
        );
        for j in 0..4 {
            let f = j as f32 * 0.18;
            let base = mid.lerp(end, f);
            m.pipe(
                base,
                base + d * 0.19 - Z * 0.21,
                0.045 * (1. - f),
                0.001,
                RIDGE,
                5,
            );
        }
    }
    for i in 0..13 {
        let a = i as f32 * TAU / 13. + t * 0.057;
        let d = radial(a);
        let s = Z.cross(d);
        let pull = 0.09 * (3. * a + t * 1.7).sin();
        let jaw = d * (0.69 + pull) + s * 0.09 + Z * 0.51;
        blade(
            m,
            d * 0.34 - Z * 0.44,
            jaw,
            d * (0.49 + pull) + Z * 0.94,
            s * 0.19,
            RIDGE,
        );
        m.pipe(jaw, jaw + d * 0.35 - Z * 0.45, 0.074, 0.004, SHELL, 7);
        for j in 0..6 {
            let f = j as f32 / 6.;
            let e = radial(a + f * 0.46 - 0.2);
            let p = e * (0.52 + pull * 0.6) + Z * (0.74 + pull);
            let q =
                e * (0.27 + 0.08 * (a * 6. + f * 17.).cos() + 0.035 * breath) + Z * (0.91 + pull);
            let joint = p.lerp(q, 0.52) + Z * 0.069;
            m.pipe(p, joint, 0.035, 0.016, RIDGE, 7);
            m.pipe(joint, q, 0.017, 0.001, FANG, 6);
            m.bead(p + e * 0.042, 0.019, FIRE);
        }
    }
    for i in 0..48 {
        let a = i as f32 * TAU / 48. - t * 0.2;
        let d = radial(a);
        let p = d * (0.32 + 0.03 * (a * 6.).sin()) + Z * 0.58;
        m.pipe(
            p,
            d * 0.19 + Z * 0.61,
            0.022,
            0.002,
            if i % 3 == 0 { FIRE } else { 0x8e161c },
            6,
        );
    }
    m.ball(Z * 0.57, v(0.185, 0.26, 0.14), VOID, 18);
    m.ball(Z * 0.71, v(0.036 + 0.014 * breath, 0.231, 0.038), FIRE, 14);
    m.ball(Z * 0.744, v(0.009, 0.164, 0.01), 0xffefa2, 9);
    for s in [-1., 1.] {
        for i in 0..3 {
            let a = 0.36 + i as f32 * 0.4;
            let p = v(s * 0.68 * a.sin(), 0.68 * a.cos(), 0.84);
            m.ball(p - Z * 0.14, v(0.21, 0.19, 0.25), 0x69354a, 9);
            eye(
                m,
                p,
                0.145 - i as f32 * 0.019,
                -s * a,
                t + 0.8 + a * 0.24,
                0xff691c,
            );
        }
    }
    // Long jointed filaments flex independently, with light travelling from root to tip.
    for i in 0..11 {
        let a = i as f32 * TAU / 11.;
        let d = radial(a);
        let s = Z.cross(d);
        let point = |u: f32| {
            let k = 5. * u + a * 3. + t;
            d * (0.59 + u * (0.93 + 0.32 * (a * 3.).sin())) + s * (0.44 * u * k.sin())
                - Y * (1.08 * u * u)
                + Z * (0.26 + u * (0.92 * k.cos() - 0.48))
        };
        for j in 0..32 {
            let u = j as f32 / 32.;
            let p = point(u);
            let q = point(u + 1. / 32.);
            let r = 0.067 * (1. - u) + 0.007;
            m.pipe(p, q, r, r * 0.94, SHELL, 8);
            if j % 2 == 0 {
                m.pipe(p, p + s * r * 1.9 - Z * r * 1.3, r * 0.68, 0.002, RIDGE, 5);
            }
            let phase = (u - t * 0.21 + a).rem_euclid(1.);
            m.pipe(
                p + Z * r,
                q + Z * r,
                r * 0.17,
                r * 0.17,
                if phase < 0.17 { FIRE } else { 0x922127 },
                5,
            );
        }
    }
}
// A broken triangular aperture. Three disconnected scythes orbit its throat.
pub fn knifefin(m: &mut Mesh, t: f32) {
    for i in 0..3 {
        let a = i as f32 * TAU / 3. + t * 0.42;
        let d = radial(a);
        let s = Z.cross(d);
        let f = (t * 3. + a).sin();
        let tip = d * (1.08 + 0.12 * f) - s * 0.31 - Z * 0.49;
        blade(
            m,
            s * 0.28 + Z * 0.48,
            d * 0.63 + s * 0.31,
            tip,
            s * 0.29,
            ICE,
        );
        for j in 0..6 {
            let k = j as f32 * 0.105;
            let p = d * (0.44 + k) + s * (0.18 - 0.36 * k);
            blade(
                m,
                p - Z * 0.41,
                p + Z * (0.13 - k * 0.7),
                p + Z * (1.06 - k * 1.89) + s * 0.13,
                d * 0.065,
                if j % 2 == 0 { ICE } else { FANG },
            );
        }
        let p = d * 0.22 + Z * 0.29;
        m.pipe(p, p - Z * 1.34 + 0.13 * s, 0.135, 0.001, SHELL, 8);
        m.pipe(
            p,
            radial(a + TAU / 3.) * 0.22 + Z * 0.29,
            0.022,
            0.006,
            ICE,
            7,
        );
    }
    face(m, Z * 0.51, 1.32, false, t, ICE);
}
// Offset spinning shell fragments, held around a stack of luminous orifices.
pub fn husk(m: &mut Mesh, t: f32) {
    m.ball(Vec3::ZERO, v(0.47, 0.74, 0.48), VOID, 12);
    for i in 0..5 {
        let f = i as f32 - 2.;
        let r = 0.64 - f * f * 0.068;
        let h = Y * (f * 0.34 + 0.039 * (t * 3. + f).sin());
        for j in 0..9 {
            let a = j as f32 * TAU / 9. + t * 0.35 * f.cos() + f * 0.38;
            let d = v(a.sin(), 0., a.cos());
            let s = Y.cross(d);
            let p = h + d * r;
            blade(
                m,
                h + d * 0.21 - Y * 0.22,
                p + s * 0.14,
                p + d * 0.23 + Y * (0.53 + 0.13 * f),
                s * 0.23,
                ARC,
            );
            m.pipe(p - Y * 0.06, p + s * 0.24 - Y * 0.06, 0.022, 0.011, ARC, 6);
        }
    }
    face(m, Z * 0.73 + Y * 0.11, 1.49, true, t, ARC);
    eye(m, Z * 1.06 + Y * 0.41, 0.097, 0., t + 2., ARC);
}
// Local origin at sternum height. The same muzzle drives the bolt and barrel.
pub fn muzzle(heavy: bool, kick: f32) -> Vec3 {
    v(-0.31, 0.11, if heavy { 1.64 } else { 1.37 }) - Z * kick
}
pub fn gunner(m: &mut Mesh, heavy: bool, t: f32, stride: Vec3, kick: f32) {
    let x = Vec3::X;
    let glow = if heavy { 0xff155a } else { 0x84ff29 };
    let hide = if heavy { 0x602038 } else { 0x206765 };
    let armor = if heavy { 0x693c54 } else { 0x457774 };
    let sway = 0.025 * (t * 2.4).sin() + stride.y * 0.24;
    let chest = Y * sway;
    let gun = muzzle(heavy, kick);
    m.ball(
        chest,
        v(if heavy { 0.4 } else { 0.28 }, 0.43, 0.23),
        hide,
        12,
    );
    m.ball(v(0., -0.34, 0.), v(0.26, 0.16, 0.19), VOID, 9);
    for side in [-1., 1.] {
        let hip = v(side * 0.17, -0.31, 0.);
        let foot = v(side * 0.26, -1.16, -side * 0.12)
            + side * v(stride.x, 0., stride.z)
            + Y * (side * stride.y).max(0.);
        let knee = hip.lerp(foot, 0.4) + v(side * 0.08, 0., 0.24);
        let ankle = knee.lerp(foot, 0.65) - Z * 0.27;
        m.pipe(hip, knee, 0.148, 0.094, hide, 10);
        m.ball(knee, v(0.11, 0.12, 0.12), armor, 8);
        m.pipe(knee, ankle, 0.088, 0.063, SHELL, 9);
        m.pipe(ankle, foot, 0.068, 0.072, hide, 8);
        m.ball(foot, v(0.105, 0.08, 0.155), SHELL, 9);
        for j in -1..=1 {
            m.pipe(
                foot,
                foot + v(j as f32 * 0.112, -0.063, 0.24),
                0.05,
                0.005,
                FANG,
                6,
            );
        }
        let shoulder = chest + v(side * 0.35, 0.17, 0.);
        let elbow = v(side * 0.48, -0.15, 0.21);
        let hand = gun + v(0., -0.11, if side < 0. { -1.08 } else { -0.58 });
        m.pipe(shoulder, elbow, 0.105, 0.07, hide, 10);
        m.pipe(elbow, hand, 0.098, 0.062, armor, 9);
        m.ball(hand, Vec3::splat(0.093), VOID, 8);
        for j in 0..3 {
            let p = hand + Z * j as f32 * 0.041;
            m.pipe(p, p + v(side * 0.093, 0.14, 0.), 0.024, 0.012, FANG, 5);
        }
        m.ball(
            shoulder,
            Vec3::splat(if heavy { 0.24 } else { 0.15 }),
            armor,
            10,
        );
        for j in 0..4 {
            let root = chest - Y * j as f32 * 0.094;
            let edge = root + v(side * (0.32 - 0.03 * j as f32), 0.11, 0.);
            m.pipe(root + Z * 0.23, edge, 0.047, 0.064, armor, 9);
            m.bead(root + Z * 0.247, 0.025, glow);
            let base = shoulder - Z * j as f32 * 0.064;
            blade(
                m,
                base,
                base + v(side * 0.12, 0.17, 0.),
                base + v(
                    side * (0.31 + j as f32 * 0.065),
                    if heavy { 0.49 } else { 0.16 },
                    -0.27,
                ),
                Z * 0.079,
                armor,
            );
        }
    }
    let head = chest + v(0., 0.52, 0.1);
    face(
        m,
        head,
        if heavy { 1.09 } else { 1. },
        heavy,
        t,
        if heavy { 0xff5a32 } else { 0x41caff },
    );
    for j in -3..=3 {
        let s = j as f32 / 3.;
        let base = head + v(s * 0.14, 0.16, -0.16);
        let top = head + v(s * 0.24, 0.31, -0.14);
        let tip = if heavy {
            head + v(s * 0.31, 0.65 - s.abs() * 0.21, -0.39)
        } else {
            head + v(s * 0.58, 0.31 + s.abs() * 0.09, -0.39)
        };
        blade(m, base, top, tip, x * 0.067, armor);
    }
    m.block(gun - Z * 0.8, v(0.102, 0.136, 0.403), SHELL);
    m.pipe(gun - Z * 0.71, gun, 0.107, 0.061, glow, 12);
    for j in 0..6 {
        let p = gun - Z * (0.28 + j as f32 * 0.066);
        m.pipe(p, p + Z * 0.038, 0.13, 0.13, armor, 12);
    }
    for side in [-1., 1.] {
        let p = gun + if heavy { Y } else { x } * side * 0.11;
        m.pipe(p - Z * 0.47, p + Z * 0.09, 0.078, 0.028, SHELL, 9);
        m.tube(p - Z * 0.34, p + Z * 0.08, 0.016, glow);
    }
}
