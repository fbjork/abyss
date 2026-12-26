use crate::mesh::*;
use glam::{vec3 as v, *};
use std::f32::consts::TAU;
const DARK: u32 = 0x16202a;
const STEEL: u32 = 0x526069;
const GOLD: u32 = 0xffaa19;
const BONE: u32 = 0xd5d5be;
const RUST: u32 = 0xd66020;
const LAMP: u32 = 0xffca76;
const BLUE: u32 = 0x85faff;
pub fn tile(x: i32, z: i32) -> Vec3 {
    v(
        0.8 * x as f32 - 0.6 * z as f32,
        0.,
        0.6 * x as f32 + 0.8 * z as f32,
    )
}
fn coral(m: &mut Mesh, p: Vec3, a: f32, r: f32, h: u32) {
    let b = p + v(a.sin(), a.cos(), m.rand() * 0.44 - 0.22) * r;
    m.pipe(
        p,
        b,
        r * 0.083,
        r * 0.055,
        if h < 3 { 0xee4536 } else { 0xb12822 },
        5,
    );
    if h > 0 {
        for sign in [-1., 1.] {
            let t = a * 0.78 + sign * (0.18 + m.rand() * 0.64);
            coral(m, b, t, r * 0.77, h - 1)
        }
    }
}
fn station(m: &mut Mesh) {
    m.kind = 3.;
    m.origin = v(-8.2, 0., -4.);
    for (y, h, r, c) in [
        (-1., 6., 3.6, BONE),
        (0.12, 0.52, 3.65, DARK),
        (0.55, 0.66, 3.63, RUST),
        (3.88, 0.17, 3.67, STEEL),
        (4.25, 0.5, 3.68, DARK),
        (4.8, 0.35, 3.7, STEEL),
    ] {
        m.pipe(v(0., y, 0.), v(0., y + h, 0.), r, r, c, 80)
    }
    for i in 0..40 {
        let t = i as f32 * TAU / 40.;
        let n = v(t.sin(), 0., t.cos());
        let p = n * 3.65;
        if i % 5 == 0 {
            m.tube(p, p + Vec3::Y * 5., 0.053, STEEL)
        }
        for y in [1.28, 3.75, 4.4] {
            m.bead(p + Vec3::Y * y, 0.053, DARK)
        }
        m.tube(
            n * 3.87 + Vec3::Y * 4.7,
            n * 3.87 + Vec3::Y * 5.7,
            0.031,
            GOLD,
        );
        let t = t + TAU / 40.;
        for y in [5.2, 5.7] {
            m.tube(
                n * 3.87 + Vec3::Y * y,
                v(t.sin() * 3.87, y, t.cos() * 3.87),
                0.034,
                GOLD,
            )
        }
    }
    m.yaw = 0.22;
    for (z, x, y, c) in [
        (3.44, 1.87, 0.85, STEEL),
        (3.55, 1.78, 0.77, DARK),
        (3.62, 1.65, 0.63, 0x09576c),
    ] {
        m.block(v(0., 2.19, z), v(x, y, 0.09), c)
    }
    for x in [-1.36, -0.7, 0., 0.86, 1.4] {
        m.block(v(x, 2.19, 3.78), v(0.041, 0.68, 0.045), DARK);
        m.block(v(x + 0.17, 2., 3.74), v(0.12, 0.08, 0.02), BLUE)
    }
    // Instrument banks behind the observation port.
    for i in 0..9 {
        let x = -1.48 + i as f32 * 0.362;
        m.block(v(x, 1.81, 3.759), v(0.143, 0.099, 0.012), STEEL);
        for j in 0..4 {
            m.block(
                v(x - 0.09 + j as f32 * 0.056, 1.817, 3.776),
                v(0.013, 0.014, 0.008),
                if i % 3 == 0 { LAMP } else { BLUE },
            );
        }
        m.block(v(x, 2.57, 3.734), v(0.128, 0.014, 0.019), LAMP);
        m.block(v(x, 2.38, 3.733), v(0.136, 0.095, 0.018), 0x178fa4);
    }
    m.yaw = 1.;
    for (x, y, w, h) in [
        (-0.46, 2.55, 0.34, 0.68),
        (0.43, 3.08, 0.36, 0.14),
        (0.62, 2.57, 0.13, 0.6),
    ] {
        m.block(v(x, y, 3.61), v(w, h, 0.05), DARK)
    }
    m.block(v(-0.46, 2.55, 3.68), v(0.109, 0.42, 0.02), BONE);
    m.origin = Vec3::ZERO;
    m.yaw = 0.;
    for j in 0..3 {
        let mut a = v(-5. + j as f32 * 0.24, 2., -2.);
        for i in 0..21 {
            let t = i as f32 * 0.05;
            let b = v(
                -5. + j as f32 * 0.24 - 3. * t * t,
                0.2 + 1.8 * (-18. * t).exp(),
                -2. + 6. * t,
            );
            m.tube(a, b, 0.112, DARK);
            if i % 3 == 1 {
                m.tube(a, a.lerp(b, 0.28), 0.14, STEEL)
            }
            a = b
        }
    }
    // Umbilicals and valves leading into the raised conduit.
    for k in 0..5 {
        let h = k as f32 * 0.153;
        let mut prev = v(-6., 3.94 + h, -5.);
        for j in 1..24 {
            let u = j as f32 / 23.;
            let end = v(
                -6. + u * 7.,
                4.11 + h - 0.88 * (u * 3.14).sin() - 2.1 * u.powi(6),
                -5. - u * 3.99 + h,
            );
            m.tube(prev, end, 0.073, if k == 0 { RUST } else { DARK });
            if j % 6 == 0 {
                m.tube(prev, prev.lerp(end, 0.31), 0.096, STEEL)
            }
            prev = end;
        }
    }
    m.yaw = 0.21;
    m.origin = v(0., 0., -9.);
    for i in -8..4 {
        let a = v(i as f32 * 1.6, 2.1, 0.);
        if i % 3 == 0 {
            m.pipe(a, a + Vec3::X * 0.25, 1.58, 1.58, DARK, 48);
        }
        let b = a + v(1.59, 0., 0.);
        m.pipe(a, b, 1.48, 1.48, 0xadbeb5, 48);
        m.pipe(a, a + Vec3::X * 0.14, 1.54, 1.54, STEEL, 48);
        m.block(a + v(0.8, -0.31, 1.47), v(0.79, 0.14, 0.04), RUST);
        m.block(a + v(0.8, 0.32, 1.466), v(0.31, 0.161, 0.05), DARK);
        if i % 2 != 0 {
            m.block(a + v(0.8, 0.32, 1.524), v(0.22, 0.079, 0.05), LAMP);
        }
        m.tube(a + v(0., 0.83, 1.27), b + v(0., 0.83, 1.27), 0.042, DARK);
        m.block(a - Vec3::Y * 1.6, v(0.16, 0.8, 1.), DARK)
    }
    m.origin = v(6.94, 2.34, -4.9);
    m.yaw = -0.52;
    // Ribbed open pressure lock
    for i in 0..64 {
        let t = i as f32 * TAU / 64.;
        let n = v(t.sin(), t.cos(), 0.);
        let b = v((t + 0.0982).sin(), (t + 0.0982).cos(), 0.);
        let z = m.rand() * 0.21 + if i % 9 == 1 { 0.42 } else { 0. };
        for (r, c) in [(2.43, STEEL), (3., if i % 8 == 0 { STEEL } else { BONE })] {
            m.quad(
                (n + b) * r * 0.5 + Vec3::Z * (z - 2.),
                (b - n) * r * if r > 2.8 { -0.501 } else { 0.501 },
                Vec3::Z * 2.,
                c,
            );
        }
        m.quad(
            (n + b) * 1.36 + Vec3::Z * z,
            (b - n) * 1.5,
            (n + b) * 0.146,
            if i % 4 == 0 { STEEL } else { BONE },
        );
        for (r, d, c) in [
            (2.44, -1.2, DARK),
            (2.4, -0.5, STEEL),
            (2.53, 0.23, DARK),
            (2.82, 0.26, RUST),
            (3., 0.24, STEEL),
        ] {
            m.tube(n * r + Vec3::Z * d, b * r + Vec3::Z * d, 0.088, c)
        }
        m.bead(n * 2.68 + Vec3::Z * 0.29, 0.056, DARK);
        if i % 8 == 0 {
            m.tube(
                n * 2.3 - Vec3::Z * 0.8,
                b * 2.3 - Vec3::Z * 0.8,
                0.061,
                LAMP,
            )
        }
    }
    for i in 0..11 {
        m.block(
            v(-2.5 + i as f32 * 0.5, 0., -3.86),
            v(0.22, 2.4, 0.1),
            0x162635,
        );
    }
    for x in [-1.3, 1.3] {
        m.block(v(x, 0.3, -3.65), v(0.033, 0.58, 0.05), LAMP)
    }
    m.block(v(0., 0., -4.), v(3., 3., 0.1), DARK);
    for i in 0..12 {
        m.block(
            v(0., -2.22, i as f32 * 0.39 - 2.),
            v(1.28, 0.1, 0.18),
            STEEL,
        )
    }
    for x in [-1.36, 1.36] {
        for z in [0., 1., 2.] {
            m.tube(v(x, -2.3, z), v(x, -1.5, z), 0.04, GOLD)
        }
        m.tube(v(x, -1.5, 0.), v(x, -1.5, 2.), 0.04, GOLD)
    }
    // Buckled plating, loose grating and torn ramp panels.
    for i in 0..28 {
        let f = i as f32;
        let z = 2.55 + 1.35 * (f * 12.1).sin();
        let x = if i % 2 == 0 { 1. } else { -1. } * (1.46 + 0.68 * (f * 3.96).cos());
        let axis = v(0.31 * f.sin(), 0.09 * (f * 1.47).cos(), 0.41 * f.cos());
        let center = v(x, -2.25 + 0.068 * f.sin(), z);
        let width = v(-axis.z, 0., axis.x) * 0.44;
        m.quad(center, axis, width, if i % 4 == 0 { BONE } else { STEEL });
        m.tube(center + width - axis, center + width + axis, 0.034, DARK);
    }
    for i in 0..6 {
        let p = v(2.45 - i as f32 * 0.31, -1.08 - i as f32 * 0.14, 0.51);
        m.tube(p, p + v(-0.26, 0.16, 1.73), 0.078, STEEL);
        m.quad(
            p + v(-0.13, 0.08, 0.86),
            v(-0.13, 0.08, 0.86),
            v(0.149, 0.071, 0.),
            if i == 2 { RUST } else { BONE },
        );
    }
    m.origin = Vec3::ZERO;
    m.yaw = 0.;
}
pub const CRATES: [(i32, i32); 3] = [(0, 0), (4, 3), (-3, -4)];
pub fn landscape() -> Mesh {
    let mut m = Mesh::default();
    m.kind = 1.;
    m.quad(Vec3::ZERO, Vec3::Z * 65., Vec3::X * 65., 0xa2a592);
    station(&mut m);
    for (x, z) in CRATES {
        m.origin = tile(x, z);
        m.yaw = -0.6435;
        m.block(v(0., 0.56, 0.), v(0.85, 0.53, 0.59), 0x667264);
        for s in [-1., 1.] {
            for y in [0.1, 1.04] {
                m.block(v(0., y, s * 0.6), v(0.86, 0.047, 0.04), DARK);
                m.block(v(s * 0.85, y, 0.), v(0.04, 0.047, 0.6), DARK)
            }
            for x in [-0.74, -0.48, 0.48, 0.74] {
                m.block(v(x, 0.57, s * 0.61), v(0.052, 0.56, 0.05), STEEL);
                m.block(v(x, 1.1, 0.), v(0.052, 0.035, 0.62), DARK);
                m.block(v(x, 0.82, s * 0.67), v(0.036, 0.085, 0.016), GOLD)
            }
            for x in [-0.68, 0.68] {
                m.block(v(x, 0.61, s * 0.61), v(0.062, 0.41, 0.024), DARK);
                m.block(v(x, 1.15, s * 0.47), v(0.072, 0.029, 0.087), STEEL);
                m.bead(v(x, 1.174, s * 0.47), 0.031, BONE);
            }
            m.block(v(0., 1.108, s * 0.47), v(0.32, 0.024, 0.019), STEEL);
            m.block(v(0., 0.68, s * 0.6), v(0.27, 0.085, 0.02), DARK);
            m.block(v(s * 0.87, 0.6, 0.), v(0.019, 0.29, 0.36), DARK);
        }
    }
    m.origin = Vec3::ZERO;
    m.yaw = 0.;
    for (x, z, r) in [
        (-8.1, 4., 1.6),
        (-9., 2., 1.4),
        (-5., 6.5, 1.3),
        (7., 5.6, 2.),
        (9., 3., 1.5),
        (4.4, 1.6, 1.),
        (-1.42, -4.8, 0.98),
        (4., -6., 1.),
        (-4., -5., 1.2),
        (11., 0., 2.),
        (-11., 6., 2.),
        (3.45, 7.5, 1.2),
    ] {
        let p = v(x, 0., z);
        m.kind = 2.;
        for i in 0..50 {
            let d = v(m.rand() - 0.5, 0., m.rand() - 0.5) * r * 2.4;
            let s = r / (1. + i as f32 * 0.34);
            m.ball(
                p + d * 0.85,
                v(s, s * 0.67, s * 0.84),
                [0x494937, 0x394444, 0x70604b, 0x425953][i % 4],
                if i < 5 { 19 } else { 7 },
            )
        }
        m.kind = 4.;
        if r > 1. {
            for j in 0..4 {
                coral(
                    &mut m,
                    p + v(j as f32 * 0.5 - 0.8, 0.25, 0.),
                    j as f32 * 0.68 - 1.,
                    r * 0.34,
                    7,
                )
            }
            for _ in 0..14 {
                let a = p + v(m.rand() * 1.2 - 0.55, 0., 0.82);
                let b = a + v(m.rand() * 0.6 - 0.3, 0.52 + m.rand() * 1.22, 0.2);
                m.pipe(a, b, 0.064, 0.125, 0xf49a18, 10);
                m.pipe(b, b + Vec3::Y * 0.016, 0.09, 0.09, 0x50291a, 10)
            }
        }
    }
    for (x, z) in [
        (-5.64, -1.12),
        (-8., 1.7),
        (4.21, -5.75),
        (7.4, 4.48),
        (-4.35, 6.48),
    ] {
        for j in 0..5 {
            coral(
                &mut m,
                v(x + j as f32 * 0.17, 0., z),
                j as f32 * 0.51 - 1.,
                0.55,
                7,
            )
        }
    }
    // Additional sponge clusters in front of the right reef.
    for j in 0..14 {
        let base = v(
            5.7 + 0.97 * (j as f32 * 2.3).sin(),
            0.,
            6.26 + (j as f32 * 1.32).sin() * 0.48,
        );
        let tip = base + v(0.46 * (j as f32).cos(), 1.14 + m.rand() * 1.21, 0.18);
        m.pipe(base, tip, 0.071, 0.123, 0xe49a24, 14);
        m.pipe(
            tip,
            tip + (tip - base).normalize() * 0.018,
            0.088,
            0.088,
            0x4c2d17,
            14,
        );
    }
    m.kind = 2.;
    for _ in 0..4100 {
        let p = v(m.rand() * 26. - 13., 0., m.rand() * 17. - 9.);
        let r = 0.015 + m.rand().powi(6) * (0.06 + 0.11 * (p.length() / 10.).powi(3));
        m.ball(
            p,
            v(r, r * 0.52, r * 0.8),
            if r > 0.05 { 0x454943 } else { 0xcebe93 },
            2,
        )
    }
    m
}
pub use crate::diver::{lamp, DIR};
pub(super) fn actors(game: &crate::Game) -> Mesh {
    let t = game.time;
    let positions = game.squad.map(|u| u.pos);
    let mut m = Mesh {
        v: Vec::with_capacity(92000),
        i: Vec::with_capacity(350000),
        ..Default::default()
    };
    for (i, p) in positions.into_iter().enumerate() {
        m.origin = p;
        let (yaw, elevation) = if game.aim && game.active == i {
            let (yaw, pitch) = crate::diver::angles(p, i, t, game.target());
            (yaw, pitch + 0.085 * game.kick())
        } else {
            (DIR[i], 0.)
        };
        m.yaw = yaw;
        crate::diver::build(
            &mut m,
            i,
            t,
            !game.path.is_empty() && game.active == i,
            elevation,
        );

        for j in 0..23 {
            let y = (t * 0.7 + m.rand() * 4.).rem_euclid(4.);
            let r = 0.009 + m.rand() * 0.024;
            if game.aim && game.active == i {
                continue;
            }
            m.bead(
                v(
                    (j as f32 + y * 4.).sin() * 0.14,
                    [1.72, 1.59, 1.34, 1.65][i] + y,
                    -0.2 - y * 0.11,
                ),
                r,
                0x9adddf,
            )
        }
    }
    if game.hp > 0 {
        m.origin = game.target() + v(0.25, 0.18, -0.13) * game.impact();
        m.yaw = -1.02;
        m.kind = 5.;
        m.ball(Vec3::ZERO, v(0.59, 0.475, 1.23), 0x424873, 22);
        for i in 0..10 {
            let z = i as f32 * 0.176 - 0.92;
            let scale = (1. - z * z / 1.51).sqrt();
            let mut a = v(0.59, 0.0, z);
            for j in 0..23 {
                let q = TAU * j as f32 / 22.;
                let b = v(
                    q.cos() * 0.608 * scale,
                    q.sin() * 0.49 * scale,
                    z + 0.048 * (q * 3. + t).sin(),
                );
                if j > 0 {
                    m.tube(a, b, 0.012, 0xff7247)
                }
                a = b
            }
        }
        m.ball(v(0., 0., 0.98), v(0.52, 0.46, 0.54), 0x665993, 14);
        for s in [-1., 1.] {
            let eye = v(s * 0.418, 0.07, 1.21);
            m.bead(eye, 0.183, 0x273849);
            m.bead(eye + v(s * 0.048, 0., 0.064), 0.144, 0xf2b548);
            m.bead(eye + v(s * 0.085, 0., 0.095), 0.122, 0x031726);
            m.bead(eye + v(s * 0.129, 0.05, 0.193), 0.034, BLUE)
        }
        for side in [-1., 1.] {
            for j in 0..36 {
                let z = j as f32 * 0.054 - 1.14;
                let radius = 0.585 * (1. - z * z / 1.52).sqrt();
                let edge = v(side * (radius + 0.13), 0.08 * (z * 8. + t * 4.).sin(), z);
                m.pipe(
                    v(side * radius * 0.78, 0., z),
                    edge,
                    0.039,
                    0.019,
                    0x925598,
                    6,
                );
                m.bead(edge, 0.018, 0xeca88c)
            }
        }
        for i in 0..8 {
            let a = i as f32 * 0.785;
            let mut p = v(0., 0., 1.);
            for j in 1..22 {
                let u = j as f32 / 21.;
                let b = v(
                    a.cos() * (0.3 + 0.73 * u) + 0.18 * (u * 7. + t + a).sin(),
                    a.sin() * (0.31 + u * 0.36) - u * 1.22,
                    1. + u * 1.35 + 0.19 * (a + t + u * 4.).cos(),
                );
                m.pipe(p, b, 0.106 - 0.092 * u, 0.1 - 0.092 * u, 0x9973a1, 8);
                p = b
            }
        }
    }
    m.origin = Vec3::ZERO;
    m.yaw = 0.;
    m.kind = 0.;
    for i in 0..75 {
        let p = v(
            (m.rand() * 23. + t * 0.72).rem_euclid(23.) - 11.5,
            1. + m.rand() * 1.65 + 0.14 * (t + i as f32).sin(),
            if i < 36 {
                m.rand() * 2. - 7.
            } else {
                m.rand() * 2. + 2.
            },
        );
        if p.x.abs() < 4. && p.z > 0. {
            continue;
        }
        m.ball(p, v(0.143, 0.04, 0.035), 0xb5d8d6, 4);
        m.pipe(
            p - Vec3::X * 0.11,
            p + v(-0.19, 0., 0.04 * (t * 11. + i as f32).sin()),
            0.01,
            0.051,
            STEEL,
            4,
        )
    }
    for _ in 0..1150 {
        let p = v(
            m.rand() * 28. - 14. + 0.26 * t.sin(),
            m.rand() * 7.,
            m.rand() * 18. - 10.,
        );
        let r = 0.004 + m.rand() * 0.011;
        m.quad(p, Vec3::X * r, Vec3::Y * r, 0x85b9bc)
    }
    m
}
