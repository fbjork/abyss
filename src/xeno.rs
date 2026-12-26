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
    m.ball(Z * 0.27, v(0.057, 0.057, 0.3), ICE, 10);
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
    for j in 0..3 {
        let p = Z * 0.73 + Y * ((j as f32 - 1.) * 0.32);
        m.ball(p, v(0.24, 0.17, 0.18), VOID, 9);
        m.ball(p + Z * 0.15, v(0.13, 0.043, 0.057), ARC, 8);
        for i in 0..8 {
            let d = radial(i as f32 * TAU / 8.);
            m.pipe(
                p + d * 0.22,
                p + d * 0.14 + Z * 0.37,
                0.044,
                0.004,
                RIDGE,
                6,
            );
        }
    }
}
pub fn portrait(t: f32, aspect: f32) -> Mesh {
    let mut m = Mesh {
        kind: 5.,
        origin: v(0.79 * aspect, 0.04 * t.sin(), 0.),
        yaw: -0.52 + 0.14 * (t * 0.41).sin(),
        ..Default::default()
    };
    siren(&mut m, t);
    m.origin = Vec3::ZERO;
    m.yaw = 0.;
    m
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
    m.ball(head, v(0.19, 0.26, 0.21), VOID, 12);
    for j in -3..=3 {
        let s = j as f32 / 3.;
        let base = head + v(s * 0.12, -0.09, 0.13);
        let top = head + v(s * 0.23, 0.22, 0.077);
        let tip = if heavy {
            head + v(s * 0.26, 0.63 - s.abs() * 0.28, -0.21)
        } else {
            head + v(s * 0.59, 0.24 + s.abs() * 0.07, -0.34)
        };
        blade(m, base, top, tip, x * 0.062, armor);
        m.pipe(
            base + Z * 0.07,
            head + v(s * 0.15, 0.13, 0.20),
            0.006,
            0.018,
            glow,
            6,
        );
        m.pipe(
            base,
            base - Y * (0.25 - s.abs() * 0.10) + Z * 0.1,
            0.039,
            0.002,
            FANG,
            6,
        );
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
