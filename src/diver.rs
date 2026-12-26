// Local coordinates in metres. +Z follows the rifle and +Y points up.
use crate::mesh::Mesh;
use glam::{vec3 as v, *};
const SEAL: u32 = 0x11181d;
const SUIT: u32 = 0x2d363a;
const SHELL: u32 = 0x48545b;
const TRIM: u32 = 0x829199;
const BRASS: u32 = 0xe99a22;
const PAINT: u32 = 0xffb728;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
pub const DIR: [f32; 4] = [2.04, 1.89, 2.71, 1.91];

pub fn chest(i: usize, t: f32) -> Vec3 {
    let breathing = (t * 1.75 + i as f32 * 1.4).sin() * 0.013;
    v(0., [0.92, 0.79, 0.543, 0.85][i] + breathing, 0.)
}
// The stock is offset from the spine. Compensate for parallax at short range.
fn stock() -> Vec3 {
    v(-0.175, 0.627, 0.23)
}
pub fn angles(p: Vec3, i: usize, t: f32, target: Vec3) -> (f32, f32) {
    let delta = target - p - chest(i, t);
    let flat = delta.xz().length().max(stock().x.abs());
    let yaw = delta.x.atan2(delta.z) - (stock().x / flat).asin();
    let range = (flat * flat - stock().x.powi(2)).sqrt() - stock().z;
    (yaw, (delta.y - stock().y).atan2(range))
}
pub fn muzzle(p: Vec3, i: usize, t: f32, target: Vec3) -> Vec3 {
    let (yaw, pitch) = angles(p, i, t, target);
    p + Quat::from_rotation_y(yaw)
        * (chest(i, t) + stock() + Quat::from_rotation_x(-pitch) * Z * 1.23)
}
pub fn lamp(
    p: Vec3,
    i: usize,
    t: f32,
    target: Option<Vec3>,
    gait: crate::motion::Gait,
) -> (Vec3, Vec3) {
    let q = Quat::from_rotation_y(
        target.map_or(gait.yaw + gait.twist + gait.look, |a| angles(p, i, t, a).0),
    );
    let body = if target.is_some() {
        q
    } else {
        Quat::from_rotation_y(gait.yaw + gait.twist)
    };
    let pos =
        p + body * (gait.offset(chest(i, t)) + v(0., 0.794, 0.222)) + q * v(-0.146, 0.063, 0.216);
    (
        pos,
        target.map_or_else(
            || q * v(0., [-0.22, -0.29, -0.09, -0.18][i], 1.).normalize(),
            |a| (a - pos).normalize(),
        ),
    )
}

fn leg(m: &mut Mesh, hip: Vec3, knee: Vec3, foot: Vec3) {
    m.pipe(hip, knee, 0.142, 0.104, SUIT, 14);
    m.pipe(knee, foot, 0.097, 0.082, SEAL, 12);
    // Segmented neoprene, cinch straps and shin guard.
    for (a, b, r) in [(0.1, 0.39, 0.14), (0.45, 0.51, 0.134), (0.69, 0.75, 0.122)] {
        m.pipe(
            hip.lerp(knee, a),
            hip.lerp(knee, b),
            r,
            r - 0.006,
            if a < 0.4 { SUIT } else { SEAL },
            12,
        );
    }
    for (a, b, r, c) in [
        (0.21, 0.65, 0.112, SHELL),
        (0.24, 0.30, 0.116, SEAL),
        (0.56, 0.64, 0.114, SEAL),
        (0.74, 0.87, 0.097, SUIT),
    ] {
        m.pipe(knee.lerp(foot, a), knee.lerp(foot, b), r, r - 0.007, c, 12);
    }
    m.bead(knee, 0.12, SEAL);
    m.ball(knee + Z * 0.068, v(0.103, 0.124, 0.083), SHELL, 6);
    m.ball(foot, v(0.102, 0.117, 0.126), SUIT, 6);
    m.ball(foot + v(0., -0.045, 0.078), v(0.109, 0.084, 0.196), SEAL, 7);
    m.block(foot + v(0., -0.107, 0.062), v(0.098, 0.027, 0.165), SEAL);
    for j in 0..5 {
        m.block(
            foot + v(0., -0.137, -0.07 + 0.063 * j as f32),
            v(0.101, 0.013, 0.021),
            SUIT,
        )
    }
}
fn arm(m: &mut Mesh, s: f32, pitch: Quat) {
    let a = v(0.277 * s, 0.534, 0.112);
    let b = if s < 0. {
        v(-0.368, 0.259, 0.199)
    } else {
        v(0.215, 0.319, 0.422)
    };
    let hand = if s < 0. {
        v(-0.18, 0.494, 0.455)
    } else {
        v(-0.129, 0.520, 0.774)
    };
    let hand = stock() + pitch * (hand - stock());
    m.pipe(a, b, 0.116, 0.09, SUIT, 14);
    m.bead(b, 0.094, SEAL);
    m.pipe(b, hand, 0.093, 0.064, SUIT, 14);
    m.pipe(
        b.lerp(hand, 0.18),
        b.lerp(hand, 0.68),
        0.098,
        0.083,
        SHELL,
        12,
    );
    for f in [0.22, 0.64, 0.78] {
        m.tube(
            b.lerp(hand, f),
            b.lerp(hand, f + 0.09),
            0.101 - f * 0.022,
            SEAL,
        )
    }
    m.ball(a, v(0.147, 0.147, 0.156), SEAL, 8);
    m.ball(
        a + v(s * 0.031, 0.031, 0.),
        v(0.134, 0.137, 0.162),
        SHELL,
        18,
    );
    m.tube(a.lerp(b, 0.51), a.lerp(b, 0.61), 0.117, BRASS);
    for j in 0..3 {
        let p = a + v(s * 0.162, 0.066 - 0.03 * j as f32, -0.036);
        m.tube(p, p + Z * 0.074, 0.008, if j == 0 { PAINT } else { TRIM })
    }
    m.ball(hand, v(0.079, 0.075, 0.091), SEAL, 6);
    for j in 0..4 {
        let p = hand + v(-0.048 * s, 0.025, j as f32 * 0.03 - 0.045);
        m.tube(p, p + Y * 0.049, 0.016, SUIT)
    }
}
fn rifle(m: &mut Mesh) {
    let a = v(-0.175, 0.576, 0.23);
    for i in 0..14 {
        let p = a + Z * (0.17 + i as f32 * 0.025);
        m.block(p + Y * 0.071, v(0.058, 0.007, 0.007), SHELL);
        m.block(
            p - X * 0.059,
            v(0.006, 0.035, 0.007),
            if i % 6 == 0 { BRASS } else { SUIT },
        );
    }
    for i in 0..8 {
        let p = a + Y * 0.099 + Z * (0.18 + i as f32 * 0.021);
        m.pipe(
            p,
            p + Z * 0.01,
            0.042,
            0.042,
            if i == 1 { BRASS } else { SEAL },
            18,
        );
    }
    m.block(a + Z * 0.117, v(0.048, 0.071, 0.156), SUIT);
    m.block(a + Z * 0.344, v(0.059, 0.069, 0.163), SEAL);
    m.block(a + Z * 0.472, v(0.046, 0.042, 0.152), SHELL);
    m.tube(a + Z * 0.26, a + v(0., -0.177, 0.19), 0.04, SEAL);
    m.tube(a + Z * 0.38, a + v(0., -0.194, 0.41), 0.048, SHELL);
    m.tube(a + Z * 0.46, a + Z * 1.013, 0.039, SEAL);
    for j in 0..6 {
        let p = a + Z * (0.63 + j as f32 * 0.028);
        m.tube(p, p + Z * 0.018, 0.046, if j == 0 { BRASS } else { SHELL })
    }
    m.tube(
        a + Y * 0.051 + Z * 0.45,
        a + Y * 0.051 + Z * 1.18,
        0.014,
        TRIM,
    );
    m.pipe(
        a + Y * 0.051 + Z * 1.07,
        a + Y * 0.051 + Z * 1.23,
        0.042,
        0.001,
        TRIM,
        5,
    );
    m.tube(
        a + Y * 0.099 + Z * 0.18,
        a + Y * 0.099 + Z * 0.39,
        0.038,
        SHELL,
    );
    m.tube(
        a + Y * 0.099 + Z * 0.352,
        a + Y * 0.099 + Z * 0.41,
        0.053,
        SEAL,
    );
}
fn pack(m: &mut Mesh, s: f32) {
    let a = v(s * 0.127, 0.092, -0.327);
    let b = a + v(0., 0.543, 0.121);
    m.ball(a, v(0.121, 0.136, 0.122), SEAL, 12);
    m.pipe(a, b, 0.12, 0.12, PAINT, 20);
    m.ball(b, Vec3::splat(0.119), PAINT, 16);
    let axis = (b - a).normalize();
    for (u, r, c) in [
        (0.09, 0.057, BRASS),
        (0.106, 0.052, SEAL),
        (0.12, 0.046, TRIM),
        (0.135, 0.05, SHELL),
    ] {
        m.pipe(b + axis * u, b + axis * (u + 0.015), r, r, c, 24);
    }
    // Pressure relief valve with a slotted cap.
    let tap = b + Y * 0.14 - X * s * 0.039;
    m.pipe(tap, tap - X * s * 0.045, 0.042, 0.042, BRASS, 16);
    m.pipe(
        tap - X * s * 0.045,
        tap - X * s * 0.053,
        0.031,
        0.031,
        SEAL,
        16,
    );
    // Stencilled cylinder number on a tangent plane.
    let out = v(0.69 * s, 0.16, -0.71).normalize();
    let across = axis.cross(out);
    let label = a.lerp(b, 0.887) + out * 0.121;
    for (x, y, w, h) in [
        (-0.039, 0., 0.005, 0.026),
        (-0.012, 0., 0.005, 0.026),
        (-0.026, 0.022, 0.016, 0.005),
        (-0.026, -0.022, 0.016, 0.005),
        (0.021, 0.022, 0.016, 0.005),
        (0.032, 0., 0.005, 0.026),
    ] {
        m.quad(label + across * x + axis * y, across * w, axis * h, SEAL);
    }
    for (f, r, c, h) in [
        (0., 0.124, SUIT, 0.073),
        (0.164, 0.127, SEAL, 0.081),
        (0.196, 0.13, SHELL, 0.013),
        (0.703, 0.127, SEAL, 0.083),
        (0.74, 0.13, SHELL, 0.018),
        (0.957, 0.121, BRASS, 0.026),
    ] {
        m.pipe(a.lerp(b, f), a.lerp(b, f + h), r, r, c, 18)
    }
    m.tube(b + Y * 0.1, b + Y * 0.163, 0.038, TRIM);
    m.tube(b + Y * 0.14, b + Y * 0.14 + X * s * 0.086, 0.031, SEAL);
    let mut last = b + Y * 0.14;
    for j in 1..=52 {
        let f = j as f32 / 52.;
        let p = b
            + Y * 0.14
            + v(
                s * (0.185 * (f * 3.14).sin() + 0.076 * f),
                0.132 * (6.28 * f).sin() - 0.14 * f,
                0.553 * f,
            );
        m.pipe(last, p, 0.026, 0.026, SEAL, 12);
        m.pipe(
            last,
            last.lerp(p, 0.43),
            0.029,
            0.029,
            if j < 5 || j > 48 { BRASS } else { SUIT },
            12,
        );
        last = p;
    }
    // Regulator, pressure gauge and side-mounted canister.
    let r = a + v(0.133 * s, 0.126, 0.127);
    m.tube(r, r + v(0., 0.306, 0.068), 0.059, SHELL);
    m.tube(r, r + Y * 0.06, 0.063, SEAL);
    m.bead(r + Y * 0.326 + Z * 0.066, 0.044, BRASS);
    m.block(
        a + v(0.001, 0.245, -0.066),
        v(0.058, 0.062, 0.014),
        0x313632,
    );
    for j in 0..3 {
        m.block(
            a + v(0., 0.219 + j as f32 * 0.025, -0.083),
            v(0.031, 0.005, 0.004),
            PAINT,
        )
    }
}
pub fn build(m: &mut Mesh, i: usize, t: f32, gait: crate::motion::Gait, elevation: f32) {
    m.kind = 6.;
    let root = gait.offset(chest(i, t));
    for s in [-1., 1.] {
        let hip = root + X * s * 0.144;
        let foot = gait.foot(s, [0.228, 0.327, 0.4, 0.31][i]);
        let span = foot - hip;
        let forward = v(0., span.z, -span.y).normalize_or_zero();
        let knee = hip
            + span * 0.5
            + forward
                * (0.454f32.powi(2) - span.length_squared() * 0.25)
                    .max(0.002)
                    .sqrt();
        let knee = if i == 2 {
            let rest = if s > 0. {
                v(0.224, 0.141, 0.012)
            } else {
                v(-0.2, 0.555, 0.449)
            };
            rest.lerp(knee, gait.weight)
        } else {
            knee
        };
        leg(m, hip, knee, foot);
    }
    let hips = m.yaw;
    m.yaw += gait.twist;
    let origin = m.origin;
    m.origin += Quat::from_rotation_y(m.yaw) * root;
    m.ball(Vec3::ZERO, v(0.278, 0.181, 0.204), SUIT, 9);
    m.ball(v(0., 0.332, 0.068), v(0.311, 0.37, 0.229), SUIT, 11);
    m.ball(v(0., 0.384, 0.128), v(0.286, 0.254, 0.213), SHELL, 10);
    m.block(v(0., 0.315, -0.137), v(0.238, 0.288, 0.073), SEAL);
    for s in [-1., 1.] {
        pack(m, s);
        arm(m, s, Quat::from_rotation_x(-elevation));
        for j in 0..3 {
            let p = v(s * 0.263, 0.053, -0.132 + 0.139 * j as f32);
            m.block(p, v(0.065, 0.092, 0.061), 0x363f3c);
            m.block(p + Y * 0.045, v(0.071, 0.033, 0.064), SHELL);
            m.block(p + X * s * 0.073, v(0.008, 0.021, 0.016), TRIM);
        }
    }
    let start = m.v.len();
    rifle(m);
    let body = Quat::from_rotation_y(m.yaw);
    let pivot = m.origin + body * stock();
    let lift = body * Quat::from_rotation_x(-elevation) * body.inverse();
    for vertex in &mut m.v[start..] {
        vertex.p = pivot + lift * (vertex.p - pivot);
        vertex.n = lift * vertex.n;
    }
    let helmet = m.v.len();
    let head = v(0., 0.794, 0.222);
    m.pipe(head - Y * 0.2, head - Y * 0.134, 0.231, 0.21, SEAL, 20);
    m.pipe(head - Y * 0.153, head - Y * 0.127, 0.224, 0.221, TRIM, 20);
    m.ball(head, v(0.226, 0.225, 0.242), SUIT, 28);
    // The rear shell, locking collar and service panel are visible in shoulder view.
    for (z, r, c) in [
        (-0.054, 0.224, SEAL),
        (-0.044, 0.225, SHELL),
        (-0.029, 0.228, SEAL),
    ] {
        m.pipe(head + Z * z, head + Z * (z + 0.009), r, r, c, 32);
    }
    m.block(head - Z * 0.231, v(0.092, 0.048, 0.014), SEAL);
    m.block(head - Z * 0.247, v(0.079, 0.037, 0.004), SHELL);
    for j in 0..5 {
        m.block(
            head + v(-0.052 + j as f32 * 0.026, 0., -0.252),
            v(0.006, 0.019, 0.003),
            if j == i { 0x85ffff } else { SEAL },
        );
    }
    for s in [-1., 1.] {
        let mut last = head + v(s * 0.12, -0.105, -0.179);
        for j in 1..18 {
            let theta = -0.55 + j as f32 * 0.127;
            let q = head + v(0.12 * s, theta.sin() * 0.193, -theta.cos() * 0.207);
            m.tube(last, q, 0.009, if j == 13 { PAINT } else { SHELL });
            last = q;
        }
    }
    m.ball(head + Z * 0.086, v(0.217, 0.198, 0.213), TRIM, 13);
    m.kind = 7.;
    m.ball(head + Z * 0.102, v(0.209, 0.181, 0.206), 0x09222a, 14);
    m.kind = 6.;
    for s in [-1., 1.] {
        let side = head + X * s * 0.198;
        for i in 0..12 {
            let a = i as f32 * std::f32::consts::TAU / 12.;
            let radial = Y * a.cos() + Z * a.sin();
            let p = side + radial * 0.072 + X * s * 0.049;
            m.pipe(
                p,
                p + X * s * 0.01,
                0.009,
                0.008,
                if i % 3 == 0 { BRASS } else { SEAL },
                6,
            );
        }
        for i in 0..7 {
            let a = i as f32 * 0.32 - 0.5;
            let radial = Y * a.sin() - Z * a.cos();
            let p = head + X * s * 0.12 + radial * 0.207;
            m.pipe(p, p + radial * 0.012, 0.006, 0.006, TRIM, 6);
        }
        for (z, r, c) in [
            (-0.015, 0.229, TRIM),
            (0.009, 0.232, SEAL),
            (0.021, 0.231, BRASS),
            (0.029, 0.229, TRIM),
        ] {
            if s < 0. {
                m.pipe(head + Z * z, head + Z * (z + 0.009), r, r, c, 44);
            }
        }
        // Guard over the comms unit.
        let cap = side + X * s * 0.079;
        m.pipe(cap, cap + X * s * 0.005, 0.028, 0.028, BRASS, 18);
        for j in -2..=2 {
            m.block(
                cap + X * s * 0.006 + Y * j as f32 * 0.008,
                v(0.002, 0.002, 0.016),
                SEAL,
            );
        }
        for (f, r, c) in [
            (0., 0.103, SEAL),
            (0.031, 0.085, SHELL),
            (0.046, 0.056, TRIM),
            (0.054, 0.036, SEAL),
        ] {
            m.pipe(side + X * s * f, side + X * s * (f + 0.021), r, r, c, 14)
        }
    }
    let lamp = v(-0.146, 0.857, 0.438);
    m.tube(lamp - Z * 0.176, lamp, 0.063, SEAL);
    m.tube(lamp - Z * 0.04, lamp, 0.065, TRIM);
    m.bead(lamp, 0.048, 0xffffff);
    if gait.look != 0. {
        let pivot = m.origin + body * head;
        let look = Quat::from_rotation_y(gait.look);
        for vertex in &mut m.v[helmet..] {
            vertex.p = pivot + look * (vertex.p - pivot);
            vertex.n = look * vertex.n;
        }
    }
    m.yaw = hips;
    m.origin = origin;
    m.kind = 0.;
}
