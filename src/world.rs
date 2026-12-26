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
    // Auxiliary tower rises above the pressure corridor.
    m.origin = v(2.87, 0., -9.82);
    m.yaw = -0.63;
    for (y, h, r, c) in [
        (0., 5.24, 1.66, BONE),
        (3.02, 0.26, 1.68, RUST),
        (3.36, 0.07, 1.69, STEEL),
        (4.83, 0.13, 1.71, DARK),
        (5., 0.18, 1.74, STEEL),
        (5.18, 0.37, 1.53, DARK),
    ] {
        m.pipe(Vec3::Y * y, Vec3::Y * (y + h), r, r, c, 48);
    }
    for i in 0..32 {
        let a = i as f32 * TAU / 32.;
        let n = v(a.sin(), 0., a.cos());
        m.bead(n * 1.69 + Vec3::Y * 4.9, 0.044, STEEL);
        if i % 8 == 4 {
            m.tube(
                n * 1.67 + Vec3::Y * 2.,
                n * 1.67 + Vec3::Y * 5.,
                0.082,
                DARK,
            );
        }
    }
    for (x, y, w, h) in [
        (-0.47, 4.1, 0.074, 0.47),
        (-0.117, 4.1, 0.074, 0.47),
        (-0.29, 4.5, 0.18, 0.07),
        (-0.29, 3.7, 0.18, 0.07),
        (0.29, 4.5, 0.23, 0.07),
        (0.42, 4.1, 0.085, 0.47),
    ] {
        let a = x / 1.66_f32;
        m.quad(
            v(a.sin() * 1.67, y, a.cos() * 1.67),
            v(a.cos(), 0., -a.sin()) * w,
            Vec3::Y * h,
            DARK,
        );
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
        // Split armour and exposed hydraulic lines.
        if (4..14).contains(&i) || (47..61).contains(&i) {
            let reach = 0.28 + 0.54 * (i as f32 * 13.4).cos().abs();
            let root = n * 2.81 + Vec3::Z * 0.19;
            let torn = (b - n) * 0.94 + n * ((i as f32 * 3.76).sin() * 0.38) + Vec3::Z * reach;
            m.quad(
                root + torn * 0.5,
                torn * 0.5,
                (b - n) * 1.25,
                if i % 3 == 0 { RUST } else { STEEL },
            );
            m.tube(root, root + torn, 0.022, BONE);
            if i % 4 == 0 {
                let mut last = root;
                for j in 1..=18 {
                    let u = j as f32 / 18.;
                    let end = root
                        + v(
                            0.28 * (u * 6.).sin(),
                            -u * (0.5 + reach),
                            0.49 * u + 0.26 * (u * 4.).sin(),
                        );
                    m.tube(last, end, 0.023, DARK);
                    last = end;
                }
            }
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
            v(0.22, (6.8 - (-2.5 + i as f32 * 0.5).powi(2)).sqrt(), 0.1),
            0x162635,
        );
    }
    for x in [-1.3, 1.3] {
        m.block(v(x, 0.3, -3.65), v(0.033, 0.58, 0.05), LAMP)
    }
    m.pipe(v(0., 0., -4.), v(0., 0., -3.98), 2.6, 2.6, DARK, 48);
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
        (17., -4., 4.),
        (19., -9., 6.),
        (22., 0., 5.),
    ] {
        let p = v(x, 0., z);
        m.kind = 2.;
        for i in 0..50 {
            let d = v(m.rand() - 0.5, 0., m.rand() - 0.5) * r * 2.4;
            let s = r / (1. + i as f32 * 0.34);
            m.ball(
                p + d * if x > 15. { 0.3 } else { 0.85 },
                v(s, s * 0.67, s * 0.84),
                [0x494937, 0x394444, 0x70604b, 0x425953][i % 4],
                if i < 5 { 19 } else { 7 },
            )
        }
        m.kind = 4.;
        if r > 1. && r < 3. {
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
                let b = a + v(m.rand() * 0.85 - 0.42, 0.31 + m.rand() * 1.42, 0.2);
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
    // Low blade clusters break the transition between rock and sand.
    for center in [
        v(4.6, 0., 1.7),
        v(-4.7, 0., 5.),
        v(6., 0., 5.),
        v(-2., 0., -4.8),
        v(3.5, 0., -6.),
    ] {
        for _ in 0..42 {
            let root = center + v(m.rand() - 0.5, 0., m.rand() - 0.5) * 3.;
            for _ in 0..9 {
                let height = 0.12 + 0.38 * m.rand();
                let tip = root + v(m.rand() - 0.5, 1., m.rand() - 0.5) * height;
                m.pipe(
                    root,
                    tip,
                    0.019,
                    0.001,
                    if height > 0.37 { 0x95812e } else { 0x456639 },
                    4,
                );
            }
        }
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
        v: Vec::with_capacity(176000),
        i: Vec::with_capacity(780000),
        ..Default::default()
    };
    if let Some(d) = game.dive {
        equipment(&mut m, d, t);
    }
    for (i, p) in positions.into_iter().enumerate() {
        m.origin = p;
        if game.squad[i].life == 0 {
            // A lost diver settles on the seabed with the lamp out.
            let start = m.v.len();
            m.yaw = DIR[i];
            crate::diver::build(&mut m, i, 0., false, 0.);
            let roll = Quat::from_rotation_y(DIR[i])
                * Quat::from_rotation_x(1.5)
                * Quat::from_rotation_y(-DIR[i]);
            for vtx in &mut m.v[start..] {
                vtx.p = p + Vec3::Y * 0.36 + roll * (vtx.p - p - Vec3::Y * 0.8);
                vtx.n = roll * vtx.n;
                vtx.c *= 0.54;
            }
            continue;
        }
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

        m.kind = 8.4;
        for j in 0..29 {
            let y = (t * 0.7 + m.rand() * 4.).rem_euclid(4.);
            let r = 0.009 + m.rand() * 0.024;
            let close = game.aim && game.active == i;
            if close && (y > 0.72 || j % 2 == 0) {
                continue;
            }
            m.bead(
                v(
                    (j as f32 + y * 4.).sin() * 0.14,
                    [1.72, 1.59, 1.34, 1.65][i] + y,
                    if close {
                        0.19 + y * 0.21
                    } else {
                        -0.2 - y * 0.11
                    },
                ),
                if close { r * 0.48 } else { r },
                0x9adddf,
            )
        }
    }
    use crate::hostile::Species::*;
    for (i, a) in game.aliens.iter().enumerate() {
        if a.hp == 0 {
            continue;
        }
        let hit = i == game.lock && game.impact() > 0.;
        m.origin = a.center(t)
            + if hit {
                v(0.25, 0.18, -0.13) * game.impact()
            } else {
                Vec3::ZERO
            };
        m.kind = if hit { 4.9 } else { 5. };
        m.yaw = a.yaw;
        match a.kind {
            Siren => cuttlefish(&mut m, t),
            Knifefin => knifefin(&mut m, t),
            Husk => husk(&mut m, t),
        }
    }
    if let Some(s) = game.strike {
        attack(&mut m, game, s);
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
        if p.x.abs() < 4. && p.z > 0. || game.aim && p.distance(game.squad[game.active].pos) < 3.1 {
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
    m.kind = 8.3;
    for _ in 0..3400 {
        let p = v(
            m.rand() * 28. - 14. + 0.26 * t.sin(),
            m.rand() * 7.,
            m.rand() * 18. - 10.,
        );
        let r = 0.003 + m.rand() * 0.009;
        m.quad(p, v(0.55, 0., 0.835) * r, Vec3::Y * r, 0x85b9bc);
        let start = m.v.len() - 4;
        for (vertex, uv) in
            m.v[start..]
                .iter_mut()
                .zip([(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)])
        {
            vertex.n = v(uv.0, uv.1, 0.);
        }
    }
    m
}
// Sweep a tapered mantle, with a travelling wave along the two fin margins.
fn cuttlefish(m: &mut Mesh, t: f32) {
    let skin = |a: f32, u: f32| {
        let r = (1. - u * u).max(0.).sqrt() * (1. + 0.18 * u);
        let fin = a.cos().abs().powi(18);
        let wave = (10. * u + 4. * t).sin();
        v(
            a.cos() * r * (0.68 + fin * (0.39 + 0.08 * wave)),
            0.55 * r * a.sin() + 0.18 * fin * r * wave - 0.28 * u + 0.11 * u * u,
            u * 1.47 - 0.35,
        )
    };
    let start = m.v.len() as u32;
    for j in 0..=80 {
        let u = j as f32 / 40. - 1.;
        for i in 0..=80 {
            let a = TAU * i as f32 / 80.;
            let n = (skin(a + 0.01, u) - skin(a - 0.01, u))
                .cross(skin(a, u + 0.001) - skin(a, u - 0.001))
                .normalize_or_zero();
            m.add(
                skin(a, u),
                n,
                if a.sin().abs() < 0.27 {
                    0x746088
                } else {
                    0x334260
                },
            );
            let k = start + j * 81 + i;
            if i * j > 0 {
                m.i.extend([k - 82, k - 81, k, k, k - 1, k - 82]);
            }
        }
    }
    for j in 0..11 {
        let point = |i: f32| {
            let a = TAU * i / 60.;
            let u = -0.91 + j as f32 * 0.161 + 0.103 * a.sin() + 0.023 * (a * 5. + t).cos();
            skin(a, u)
        };
        for i in 0..60 {
            let a = point(i as f32);
            let b = point(i as f32 + 1.);
            m.tube(a, b, 0.012 + 0.009 * (a.x * 6. + t).sin(), 0xff7135);
            if i % 3 == 0 {
                m.bead(a + Vec3::Z * 0.045, 0.014, 0xff8e43);
            }
        }
    }
    let head = v(0., -0.16, 0.87);
    m.ball(head, v(0.61, 0.48, 0.53), 0x45405c, 22);
    for s in [-1., 1.] {
        let eye = head + v(0.48 * s, 0.062, 0.192);
        let axis = v(0.77 * s, 0.10, 0.63);
        m.ball(eye, Vec3::splat(0.224), 0x23233e, 14);
        for (d, r, c) in [
            (0.082, 0.173, 0xff7732),
            (0.12, 0.142, 0x7bfaff),
            (0.14, 0.132, 0x102436),
        ] {
            m.ball(eye + axis * d, Vec3::splat(r), c, 12);
        }
        m.bead(eye + axis * 0.255 + Vec3::Y * 0.052, 0.044, BLUE);
        for i in 0..15 {
            let a = i as f32 * 0.19;
            m.bead(
                head + v(s * 0.52 * a.cos(), 0.44 * a.sin(), 0.248),
                0.046,
                0xff6932,
            );
        }
    }
    for i in 0..10 {
        let a = i as f32 * TAU / 10.;
        let arm = |u: f32| {
            let bend = u * 6. + t * 1.35 + a * 2.;
            head + v(
                a.cos() * (0.34 + 1.22 * u) + 0.26 * u * bend.sin(),
                a.sin() * (0.29 + 0.58 * u) - u * (1.23 + 0.34 * a.sin()) + 0.35 * u * bend.cos(),
                0.23 + u * (1.47 + 0.46 * (3. * a).sin()) + 0.41 * u * (bend + a).sin(),
            )
        };
        for j in 0..36 {
            let u = j as f32 / 36.;
            let p = arm(u);
            let q = arm(u + 1. / 36.);
            let r = 0.114 * (1. - u) + 0.009;
            m.pipe(p, q, r, r - 0.0028, 0x735c81, 10);
            let edge = v(a.cos(), a.sin(), 0.);
            if j % 3 == 0 {
                m.bead(p + edge * r, r * 0.21, 0xff8144);
            }
            if j < 24 && j % 2 == 0 {
                m.bead(p - edge * r, r * 0.39, 0xd3ae92);
            }
        }
    }
}

// Each obstacle occupies one cell in the same rotated grid used by pathfinding.
fn equipment(m: &mut Mesh, d: crate::campaign::Dive, t: f32) {
    let site = &crate::campaign::SITES[d.site];
    m.yaw = -0.6435;
    for &(x, z) in site.blocked {
        m.origin = tile(x, z);
        m.kind = 3.;
        match d.site {
            1 => {
                m.block(v(0., 0.37, 0.), v(0.47, 0.38, 0.41), RUST);
                for s in [-1., 1.] {
                    m.block(v(0.36 * s, 0.42, 0.), v(0.045, 0.42, 0.44), STEEL);
                    let a = v(0., 0.81, 0.21 * s);
                    m.tube(a - Vec3::X * 0.48, a + Vec3::X * 0.48, 0.083, DARK);
                }
            }
            2 => {
                for j in 0..6 {
                    let a = j as f32 * 2.4;
                    let root = v(a.sin(), 0., a.cos()) * 0.29;
                    let tip = root + Vec3::Y * (0.64 + 0.35 * a.cos());
                    m.kind = 2.;
                    m.pipe(root, tip, 0.21, 0.094, STEEL, 8);
                    m.kind = 3.;
                    m.tube(tip, tip + Vec3::Y * 0.02, 0.078, LAMP);
                    m.kind = 8.4;
                    let y = (t * 0.53 + a).fract();
                    m.bead(tip + v(0.06 * (t + a).sin(), y, 0.), 0.031, BLUE);
                }
            }
            _ => {
                let a = Vec3::Y;
                m.pipe(Vec3::ZERO, a, 0.45, 0.33, DARK, 20);
                for h in [0.18, 0.33, 0.48, 0.63, 0.78, 0.93] {
                    m.pipe(a * h, a * (h + 0.055), 0.45, 0.45, STEEL, 24);
                }
                m.pipe(a, a * 1.04, 0.27, 0.28, BLUE, 20);
            }
        }
    }
    for (i, &(x, z)) in site.points.iter().enumerate() {
        if d.found & (1 << i) != 0 {
            continue;
        }
        m.origin = tile(x, z);
        m.kind = 3.;
        m.pipe(Vec3::ZERO, Vec3::Y * 0.09, 0.32, 0.29, DARK, 16);
        m.ball(v(0., 0.32, 0.), v(0.28, 0.37, 0.28), GOLD, 8);
        m.pipe(Vec3::Y * 0.23, Vec3::Y * 0.5, 0.286, 0.286, DARK, 16);
        m.pipe(Vec3::Y * 0.3, Vec3::Y * 0.42, 0.29, 0.29, BLUE, 16);
        m.bead(Vec3::Y * 0.69, 0.074, LAMP);
        m.pipe(Vec3::Y * 0.09, Vec3::Y * 0.13, 0.22, 0.22, LAMP, 16);
    }
    m.kind = 0.;
    m.origin = Vec3::ZERO;
    m.yaw = 0.;
}

// The knifefin's swept wings ripple from root to tip. Its ventral blades
// fold forward during a charge.
fn knifefin(m: &mut Mesh, t: f32) {
    let glow = 0x62faff;
    let skin = 0x164a57;
    m.ball(Vec3::ZERO, v(0.33, 0.27, 0.83), skin, 12);
    for side in [-1., 1.] {
        let wing = |u: f32, b: f32| {
            let y = 0.44 * u * (t * 4. - 3. * u - b).sin();
            v(
                side * (0.16 + 1.21 * u),
                y + 0.11 * (b * 3.14).sin() * (1. - u),
                0.59 - u * 1.1 - b * (1. - u) * 1.22,
            )
        };
        for j in 0..16 {
            let u = j as f32 / 16.;
            let end = u + 1. / 16.;
            for k in 0..7 {
                let b = k as f32 / 7.;
                let p = wing(u, b);
                let q = wing(end, b);
                let r = wing(end, b + 1. / 7.);
                let s = wing(u, b + 1. / 7.);
                let n = (q - p).cross(s - p).normalize_or_zero() * side;
                let start = m.v.len() as u32;
                for vert in [p, q, r, s] {
                    m.add(vert, n, if k == 0 { 0x48b9ce } else { skin });
                }
                m.i.extend([start, start + 1, start + 2, start, start + 2, start + 3]);
                if j % 4 == 0 {
                    m.tube(p, s, 0.012, glow);
                }
            }
            m.pipe(
                wing(u, 0.),
                wing(end, 0.),
                0.046 * (1. - u),
                0.046 * (1. - end),
                glow,
                7,
            );
        }
        for j in 0..3 {
            m.bead(v(0.215 * side, 0.064, 0.61 - j as f32 * 0.145), 0.056, glow);
        }
        m.pipe(
            v(0.17 * side, -0.1, 0.31),
            v(0.32 * side, -0.31, 1.18),
            0.105,
            0.004,
            0xd4eef2,
            8,
        );
    }
    let mut last = v(0., 0., -0.58);
    for i in 1..=18 {
        let f = i as f32 / 18.;
        let p = v(
            0.21 * f * (t * 5. - 6. * f).sin(),
            0.14 * f,
            -0.58 - 1.19 * f,
        );
        m.pipe(
            last,
            p,
            0.113 - 0.1 * f,
            0.107 - 0.1 * f,
            if i % 4 == 0 { glow } else { skin },
            7,
        );
        last = p;
    }
}

// Heavy, segmented pressure shell with paired arc emitters.
fn husk(m: &mut Mesh, t: f32) {
    let plate = 0x55436b;
    let inner = 0x952b87;
    let glow = 0xe28dff;
    m.ball(Vec3::ZERO, v(0.57, 0.53, 0.54), inner, 10);
    for j in 0..5 {
        let u = j as f32 * 0.22;
        m.ball(
            v(0., 0.12 - u * 0.16, 0.31 - u),
            v(0.62 - u * 0.24, 0.51 - u * 0.24, 0.225),
            plate,
            8,
        );
        m.bead(v(0., 0.64 - u * 0.4, 0.32 - u), 0.046, glow);
    }
    for side in [-1., 1.] {
        for i in 0..3 {
            let z = i as f32 * 0.37 - 0.44;
            let knee = v(side * (0.8 + 0.08 * (t * 4. + i as f32).sin()), -0.32, z);
            m.pipe(v(0.27 * side, -0.15, z), knee, 0.137, 0.092, plate, 8);
            m.pipe(knee, v(side * 0.49, -0.94, z + 0.2), 0.1, 0.005, inner, 8);
            m.bead(knee, 0.102, glow);
        }
        let claw = v(side * 0.71, 0.14 * (t * 2.).sin(), 0.67);
        m.pipe(v(side * 0.41, 0.04, 0.14), claw, 0.163, 0.196, plate, 10);
        m.ball(claw, v(0.21, 0.27, 0.27), plate, 9);
        for s in [-1., 1.] {
            m.pipe(
                claw + Vec3::Y * s * 0.147,
                claw + v(-side * 0.12, s * 0.074, 0.49),
                0.13,
                0.009,
                inner,
                8,
            );
        }
        m.bead(claw + Vec3::Z * 0.26, 0.098, glow);
    }
    m.ball(v(0., 0.12, 0.53), v(0.35, 0.14, 0.092), DARK, 9);
    m.ball(v(0., 0.12, 0.59), v(0.274, 0.067, 0.08), glow, 8);
}

fn attack(m: &mut Mesh, g: &crate::Game, s: crate::hostile::Strike) {
    use crate::hostile::*;
    m.origin = Vec3::ZERO;
    m.yaw = 0.;
    m.kind = 8.;
    let a = g.aliens[s.attacker];
    let from = a.center(g.time);
    let dest = g.squad[s.victim].pos + Vec3::Y * 1.08;
    let color = a.kind.color();
    let f = ((s.time - MOVE) / (HIT - MOVE)).clamp(0., 1.);
    if s.damage == 0 && !s.cover {
        return;
    }
    if s.time < HIT {
        if s.time < MOVE {
            m.bead(
                from + (dest - from).normalize_or_zero() * 0.58,
                0.06 + 0.1 * s.time,
                color,
            );
        } else {
            let tip = from.lerp(dest, f);
            m.pipe(
                from.lerp(dest, (f - 0.38).max(0.)),
                tip,
                0.008,
                0.063,
                color,
                9,
            );
            m.bead(tip, 0.096, color);
        }
    } else {
        let dt = s.time - HIT;
        for j in 0..21 {
            let angle = j as f32 * 2.4;
            let dir = v(angle.sin(), (j as f32 - 10.) * 0.11, angle.cos());
            m.tube(
                dest + dir * dt,
                dest + dir * dt * 1.6,
                0.022 * (1. - dt * 1.8),
                color,
            );
        }
    }
}
