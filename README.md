# ABYSS · Relay 07

A Rust 3D graphics demo of a dive team approaching a flooded station. All geometry is procedural. The reference image and the included screenshots are never loaded by the renderer.

![Relay 07 tactical view](relay.png)

![Over-the-shoulder aim](aim.png)

## Run on macOS

Install Apple's command line tools with `xcode-select --install` if needed. Install a current stable Rust toolchain from [rustup](https://rustup.rs/). In Terminal, change to the extracted directory containing Cargo.toml and run

```sh
cargo run --locked --release
```

The first build downloads dependencies. The program prints adapter details to Terminal. The macOS build requests only Metal through wgpu. WGSL shaders translate to Metal Shading Language at runtime. The compiled executable is `target/release/abyss` and needs no external asset files.

| Input | Action |
| --- | --- |
| Right drag | Orbit and tilt |
| Q / E | Rotate |
| Scroll | Zoom |
| A or click the alien | Aim over the selected diver’s shoulder |
| Left click, F or Enter while aiming | Fire one harpoon at the locked alien |
| Tab or Next | Cycle Vega → Reef → Lin → Sato in either view |
| A or Esc while aiming | Return to the tactical camera |
| Hover, then left click a reachable tile | Preview a route, then move the selected diver |
| Space or End Turn | Restore all four divers to 12 action points |
| H | Toggle the overlay and movement controls |
| R | Reset the scene and camera |
| Esc in tactical view | Quit |

Each diver has 12 AP per turn. Walking costs 1 AP per tile and shooting costs 4 AP. The central seven-by-seven movement area has blocked cells and entry paths for the three supporting divers. A red preview exceeds the current diver’s AP. Wait until a move or shot finishes before changing divers.

The reticle tracks the alien automatically. Four hits clear the encounter. Try firing three shots as Vega, then press Tab and fire as Reef. Damage is applied when the harpoon arrives. This demo uses guaranteed hits, with no cover checks, friendly fire, enemy attacks or campaign progression. Press R to replay.

## Reproduce the preview

```sh
cargo test --locked
cargo run --locked --release -- --capture
cargo run --locked --release -- --aim
cargo run --locked --release -- --aim-preview
cargo run --locked --release -- --combat-tour
cargo run --locked --release -- --retina
cargo run --locked --release -- --tour
```

Use `--aim` to write aim.png, or `--aim-preview` for all four shoulder cameras. The `--combat-tour` option renders a 84-frame encounter. To encode it at 12 fps, run

```sh
ffmpeg -framerate 12 -i combat/%03d.png -c:v libx264 -crf 16 -pix_fmt yuv420p -movflags +faststart combat.mp4
```

Capture overwrites relay.png with a 1920 × 1080 offscreen frame. The `--retina` option writes a 2560 × 1440 frame to retina.png using the same size as a 1280 × 720 window at 2× display scale. Tour renders a six-second scripted camera orbit and movement sequence as 144 PNG files into tour/. To encode with FFmpeg, run

```sh
ffmpeg -framerate 24 -i tour/%03d.png -c:v libx264 -crf 17 -pix_fmt yuv420p -movflags +faststart ABYSS.mp4
```

These modes use the same scene, renderer and shaders as the window. They advance time deterministically, so playback speed is independent of rendering performance.

## Implementation and verification

- `src/combat.rs` handles squad selection, shoulder framing, projectile timing, recoil and impacts.
- `src/main.rs` handles input, camera projection, picking, pathfinding and movement.
- `src/mesh.rs` and `src/world.rs` build the static reef and station and animate the divers, tentacles, particles and fish.
- `src/diver.rs` builds each articulated diver and positions their helmet lamp. `src/materials.rs` packs the embedded [Poly Haven maps](assets/README.md) into a mipmapped texture array.
- The renderer requests the adapter’s texture resolution limits and scales the drawable only if a physical dimension exceeds the hardware limit. It uses 4× multisampling when supported.
- `src/gpu.rs` runs a 2048² directional shadow pass followed by a 16-bit floating-point scene pass. `src/ocean.wgsl` handles surface variation, caustics, depth fog, approximate light scattering and beam effects.
- `src/finish.wgsl` uses the resolved scene color and view depth for contact shading, glow, filmic tone mapping and grain. The path is drawn in the world. The vector interface from `src/hud.rs` is composited after tone mapping.

The preview was rendered on Linux using Mesa llvmpipe. The source passed an Apple Silicon cargo check and tests covering Metal shader translation, camera picking, geometry, Retina sizing, squad movement, weapon alignment and combat. Linking, interactive input and GPU performance on macOS remain unverified. Models and materials are stylized. At low camera angles foreground scenery can obscure units. The shadows and light scattering are approximations.
