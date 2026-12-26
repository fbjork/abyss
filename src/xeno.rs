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

// Sweep a continuous skin along interpolated joints. Transport the cross section
// through bends so the pigment and folds move with the limb.
fn tissue(m: &mut Mesh, points: &[(Vec3, f32)], axis: Vec3, flatten: f32, hide: u32, belly: u32) {
    const N: usize = 14;
    let start = m.v.len();
    let rows = (points.len() - 1) * 4;
    let sample = |u: f32| {
        let f = u.clamp(0., rows as f32) / 4.;
        let j = (f as usize).min(points.len() - 2);
        let get = |i: usize| {
            let (p, r) = points[i.min(points.len() - 1)];
            p.extend(r)
        };
        let (a, b, c, d) = (get(j.saturating_sub(1)), get(j), get(j + 1), get(j + 2));
        let k = f - j as f32;
        b + 0.5 * k * ((c - a) + k * ((2. * a - 5. * b + 4. * c - d) + k * (3. * (b - c) + d - a)))
    };
    let mut x = axis;
    for row in 0..=rows {
        let u = row as f32;
        let p = sample(u);
        let tangent = (sample(u + 0.1) - sample(u - 0.1))
            .truncate()
            .normalize_or_zero();
        let y = tangent
            .cross(x)
            .try_normalize()
            .unwrap_or_else(|| tangent.any_orthonormal_vector());
        x = y.cross(tangent);
        for j in 0..N {
            let a = TAU * j as f32 / N as f32;
            let ripple = (a * 3. + u * 0.44).sin();
            let dir = x * a.cos() + y * (a.sin() * flatten);
            let point = p.truncate() + dir * p.w.max(0.001) * (1. + 0.042 * ripple);
            let spot = (a * 5. + u * 0.7).cos() * (u * 1.7 + a).sin();
            m.add(point, dir, hide);
            let v = m.v.last_mut().unwrap();
            // Bind the pattern to the cross section, independent of pose.
            v.skin = vec2(0.18 * (a + 0.7).cos(), u * 0.046 + 0.055 * a.sin());
            v.c = v.c.lerp(
                crate::mesh::rgb(belly),
                (0.12 + 0.41 * dir.z + 0.26 * ripple).clamp(0., 1.),
            ) * (0.84 + 0.15 * ripple - 0.48 * spot.max(0.));
            if row > 0 {
                let b = (start + row * N + j) as u32;
                let c = (start + row * N + (j + 1) % N) as u32;
                let n = N as u32;
                m.i.extend([b - n, c - n, b, b, c - n, c]);
            }
        }
    }
    for row in 0..=rows {
        for j in 0..N {
            let at = |r: usize, i: usize| m.v[start + r * N + i % N].p;
            let around = at(row, j + 1) - at(row, j + N - 1);
            let along = at((row + 1).min(rows), j) - at(row.saturating_sub(1), j);
            m.v[start + row * N + j].n = around.cross(along).normalize_or_zero();
        }
    }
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

// A breathing collar of gill petals surrounds a radial mouth.
pub fn siren(m: &mut Mesh, t: f32) {
    let breath = (t * 1.34).sin();
    m.ball(Vec3::ZERO, v(0.64, 0.69, 0.55), VOID, 24);
    for i in 0..23 {
        let a = i as f32 * TAU / 23.;
        let d = radial(a);
        let side = Z.cross(d);
        let sway = (t * 1.6 + 4. * a).sin();
        let end = d * (1.34 + 0.18 * (7. * a).sin() + 0.09 * breath) + side * 0.16 * sway
            - Z * (0.61 + 0.25 * sway);
        tissue(
            m,
            &[
                (d * 0.36, 0.089),
                (d * 0.68, 0.18),
                (d * 0.98 - Z * 0.27, 0.196),
                (end, 0.008),
            ],
            side,
            0.39,
            0x872646,
            0xe77652,
        );
    }
    for i in 0..13 {
        let a = i as f32 * TAU / 13. + breath * 0.045;
        let d = radial(a);
        let s = Z.cross(d);
        let pull = 0.09 * (3. * a + t * 1.7).sin();
        let jaw = d * (0.69 + pull) + s * 0.09 + Z * 0.51;
        tissue(
            m,
            &[
                (d * 0.34 - Z * 0.44, 0.11),
                (d * 0.59, 0.21),
                (jaw, 0.19),
                (d * (0.49 + pull) + Z * 0.89, 0.12),
                (d * 0.42 + Z * 0.9, 0.015),
            ],
            s,
            0.89,
            0x73273f,
            0xcb6952,
        );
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
        let a = i as f32 * TAU / 48. - breath * 0.07;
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
            m.pipe(p, q, r, r * 0.94, 0x70223d, 8);
            if j % 2 == 0 {
                m.pipe(p, p + s * r * 1.9 - Z * r * 1.3, r * 0.68, 0.002, RIDGE, 5);
            }
            let phase = (u - breath * 0.071 + a).rem_euclid(1.);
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
// Three rippling fins around a flexible spindle.
pub fn knifefin(m: &mut Mesh, t: f32) {
    tissue(
        m,
        &[
            (-Z * 1.34, 0.012),
            (-Z * 0.84, 0.13),
            (-Z * 0.27, 0.31),
            (Z * 0.31, 0.36),
            (Z * 0.59, 0.16),
        ],
        Y,
        0.88,
        0x205575,
        0x71cfc3,
    );
    for i in 0..3 {
        let a = i as f32 * TAU / 3. + 0.21 * (t * 1.6).sin();
        let d = radial(a);
        let s = Z.cross(d);
        let wave = (a + t * 3.).sin();
        tissue(
            m,
            &[
                (d * 0.15, 0.41),
                (d * 0.44, 0.55),
                (d * 0.82 + s * wave * 0.1 - Z * 0.13, 0.41),
                (d * 1.09 + s * wave * 0.21 - Z * 0.39, 0.23),
                (d * 1.25 + s * wave * 0.35 - Z * 0.97, 0.001),
            ],
            Z,
            0.19,
            0x317f8a,
            0x96e8bd,
        );
        for j in 0..6 {
            let k = j as f32 * 0.1;
            let p = d * (0.39 + k) + s * wave * k * 0.31 - Z * 0.39;
            tissue(
                m,
                &[
                    (p, 0.053),
                    (p - Z * 0.34, 0.047),
                    (
                        p - Z * (0.87 - k) + s * 0.18 * (t * 3. + k * 5.).sin(),
                        0.002,
                    ),
                ],
                d,
                0.48,
                0x23536c,
                0x83d2ab,
            );
        }
    }
    face(m, Z * 0.51, 1.32, false, t, ICE);
}
// Soft lobes and trailing feelers hang from a pulsing bell.
pub fn husk(m: &mut Mesh, t: f32) {
    let breath = (t * 1.64).sin();
    tissue(
        m,
        &[
            (-Y * 0.74, 0.18),
            (-Y * 0.44, 0.64),
            (Y * 0.08, 0.77 + 0.07 * breath),
            (Y * 0.61, 0.61),
            (Y * 0.93, 0.31),
            (Y, 0.001),
        ],
        Vec3::X,
        0.96,
        0x80416d,
        0xd39a91,
    );
    for i in 0..15 {
        let a = i as f32 * TAU / 15.;
        let d = v(a.sin(), 0., a.cos());
        let side = Y.cross(d);
        let p = d * (0.71 + 0.062 * breath);
        tissue(
            m,
            &[
                (Y * 0.99, 0.04),
                (Y * 0.62 + d * 0.52, 0.142),
                (p, 0.21),
                (p - Y * 0.36, 0.15),
                (p * 1.19 - Y * 0.57, 0.034),
            ],
            side,
            0.83,
            0x723962,
            0xe999a1,
        );
        let root = p - Y * 0.41;
        tissue(
            m,
            &[
                (root, 0.062),
                (root - Y * 0.24 + side * 0.07, 0.044),
                (root - Y * 0.49 + d * 0.14, 0.027),
                (
                    root - Y * (0.72 + 0.1 * a.cos()) + side * (a + 2. * t).sin() * 0.22,
                    0.003,
                ),
            ],
            side,
            0.8,
            0x5c2554,
            0xdc6d99,
        );
    }
    face(m, Z * 0.79 + Y * 0.11, 1.49, true, t, ARC);
    eye(m, Z * 1.12 + Y * 0.41, 0.097, 0., t + 2., ARC);
}
// Local origin at sternum height. The same muzzle drives the bolt and barrel.
pub fn muzzle(heavy: bool, kick: f32) -> Vec3 {
    v(-0.31, 0.11, if heavy { 1.64 } else { 1.37 }) - Z * kick
}
pub fn gunner(m: &mut Mesh, heavy: bool, t: f32, stride: Vec3, kick: f32) {
    let x = Vec3::X;
    let glow = if heavy { 0xff155a } else { 0x84ff29 };
    let hide = if heavy { 0xa34538 } else { 0x285954 };
    let belly = if heavy { 0xf4a55e } else { 0x9cc590 };
    let armor = if heavy { 0x643542 } else { 0x344644 };
    let phase = t * if heavy { 1.65 } else { 2.65 };
    let inhale = phase.sin();
    let bulk = if heavy { 1.27 } else { 0.9 };
    let chest = Y * (0.022 * inhale + stride.y * 0.24) + Z * if heavy { 0.07 } else { 0. };
    let gun = muzzle(heavy, kick);
    let head = chest
        + if heavy {
            v(0., 0.432, 0.225)
        } else {
            v(0., 0.56, 0.115)
        };
    tissue(
        m,
        &[
            (v(0., -0.48, 0.), 0.045),
            (v(0., -0.33, 0.), 0.235 * bulk),
            (v(0., -0.14, -0.025), if heavy { 0.33 } else { 0.152 }),
            (chest, 0.30 * bulk + 0.018 * inhale),
            (chest + v(0., 0.19, -0.056), 0.36 * bulk),
            (chest + v(0., 0.31, -0.1), if heavy { 0.37 } else { 0.18 }),
            (head - Y * 0.1, 0.16 * bulk),
            (head, 0.05),
        ],
        x,
        0.75,
        hide,
        belly,
    );
    for side in [-1., 1.] {
        let hip = v(side * 0.155 * bulk, -0.30, 0.);
        let foot = v(side * 0.28 * bulk, -1.16, -side * 0.12)
            + side * v(stride.x, 0., stride.z)
            + Y * (side * stride.y).max(0.);
        let knee = hip.lerp(foot, 0.44) + v(side * 0.09, 0., 0.21);
        let heel = knee.lerp(foot, 0.68) - Z * 0.24;
        tissue(
            m,
            &[
                (hip + Y * 0.1, 0.07),
                (hip, 0.16),
                (hip.lerp(knee, 0.44), 0.164 * bulk),
                (knee, 0.106 * bulk),
                (knee.lerp(heel, 0.42), 0.113 * bulk),
                (heel, 0.069 * bulk),
                (foot + Y * 0.075, 0.071),
                (foot + Z * 0.075, 0.086),
                (foot + Z * 0.18, 0.014),
            ],
            x,
            0.92,
            hide,
            belly,
        );
        for j in -1..=1 {
            let toe = foot + v(j as f32 * 0.118, -0.035, 0.235);
            tissue(
                m,
                &[
                    (foot, 0.055),
                    (toe - Y * 0.006, 0.036),
                    (toe + v(j as f32 * 0.017, -0.034, 0.109), 0.001),
                ],
                x,
                0.71,
                belly,
                FANG,
            );
        }
        let shoulder = chest + v(side * 0.34 * bulk, 0.17, 0.);
        let elbow = v(side * 0.475 * bulk, -0.13, 0.2);
        let hand = gun + v(0., -0.11, if side < 0. { -1.08 } else { -0.58 });
        tissue(
            m,
            &[
                (chest + Y * 0.165, 0.13),
                (shoulder, 0.176 * bulk),
                (shoulder.lerp(elbow, 0.54), 0.126 * bulk),
                (elbow, 0.078 * bulk),
                (elbow.lerp(hand, 0.32), 0.11 * bulk),
                (hand.lerp(elbow, 0.17), 0.062),
                (hand, 0.084),
                (hand + Z * 0.094, 0.039),
            ],
            Z,
            0.88,
            hide,
            belly,
        );
        for j in 0..3 {
            let p = hand + Z * j as f32 * 0.044;
            tissue(
                m,
                &[
                    (p, 0.031),
                    (p + v(side * 0.11, 0.052, 0.), 0.025),
                    (p + v(side * 0.09, 0.16, 0.), 0.01),
                ],
                Z,
                1.,
                belly,
                FANG,
            );
        }
        if heavy {
            // Thick asymmetric folds merge into a mantle of breathing pustules.
            let hump = shoulder + v(-side * 0.072, 0.084, -0.166);
            m.ball(hump, v(0.343, 0.297 + 0.016 * inhale, 0.36), hide, 13);
            for j in 0..37 {
                let a = j as f32 * 2.39996 + side;
                let h = j as f32 / 37.;
                let d = (1. - h * h).sqrt();
                let p = hump + v(a.cos() * d, h, a.sin() * d) * v(0.316, 0.286, 0.348);
                let r = (0.057 + 0.025 * (a * 7.).cos()) * (1. + 0.12 * (phase + a).sin());
                m.ball(
                    p,
                    v(r, r * 1.28, r),
                    if j % 4 == 0 { 0xe98c40 } else { 0x863332 },
                    6,
                );
            }
            for j in 0..4 {
                let p = hump + v(side * 0.22, 0.18 - j as f32 * 0.096, 0.09);
                tissue(
                    m,
                    &[
                        (p, 0.096),
                        (p + v(side * 0.155, 0.064, -0.13), 0.068),
                        (p + v(side * 0.24, 0.21, -0.26), 0.002),
                    ],
                    Z,
                    0.84,
                    0xbd734e,
                    0xebbe83,
                );
            }
        } else {
            // A loose fan of striped respiratory lobes streams off each shoulder.
            for j in 0..7 {
                let f = j as f32 / 6.;
                let p = shoulder + v(-side * 0.095, 0.05, -0.16 * f);
                let d = v(side * (0.26 + 0.28 * f), 0.51 - 0.67 * f, -0.29);
                let bend = (phase + side + 4. * f).sin();
                tissue(
                    m,
                    &[
                        (p, 0.048),
                        (p + d * 0.46, 0.102),
                        (p + d * 0.81 + Y * 0.05 * bend, 0.067),
                        (p + d + v(0., 0.092 * bend, -0.22), 0.003),
                    ],
                    v(side * (0.52 - 0.72 * f), -0.52, 0.),
                    0.26,
                    0x629463,
                    0xf4c674,
                );
            }
            for j in 0..3 {
                let p = shoulder + v(side * 0.073, 0., -0.107 * j as f32);
                let w = side * (phase + j as f32).sin();
                tissue(
                    m,
                    &[
                        (p, 0.035),
                        (p + v(side * 0.26, 0.12, -0.17), 0.028),
                        (p + v(side * 0.44, -0.16, -0.25), 0.019),
                        (p + v(side * 0.47 + 0.1 * w, -0.55, -0.41), 0.011),
                        (p + v(side * 0.33 + 0.17 * w, -0.73, -0.55), 0.002),
                    ],
                    Z,
                    1.,
                    0xaf803d,
                    belly,
                );
            }
        }
    }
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
        tissue(
            m,
            &[(base, 0.057), (top, 0.055), (tip, 0.002)],
            x,
            0.46,
            hide,
            belly,
        );
    }
    let kind = m.kind;
    m.kind += 0.3;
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
    m.kind = kind;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skin_tracks_joints_and_weapon_is_separate() {
        for heavy in [true, false] {
            let build = |time, stride| {
                let mut mesh = Mesh {
                    kind: 5.,
                    ..Default::default()
                };
                gunner(&mut mesh, heavy, time, stride, 0.);
                assert_eq!(mesh.kind, 5.);
                assert!(mesh.v.iter().any(|v| v.kind > 5.15));
                assert!(mesh
                    .v
                    .iter()
                    .all(|v| v.p.is_finite() && v.skin.is_finite() && v.n.is_finite()));
                mesh
            };
            let idle = build(0., Vec3::ZERO);
            let moving = build(1.2, v(0.13, -0.14, 0.23));
            assert!(
                idle.v
                    .iter()
                    .zip(&moving.v)
                    .filter(|(a, b)| a.skin == b.skin && a.p.distance(b.p) > 0.02)
                    .count()
                    > 300
            );
        }
    }
}
