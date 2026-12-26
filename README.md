# ABYSS · Relay 07

A Rust 3D graphics demo of a dive team approaching a flooded station. All geometry is procedural. The reference image and the included screenshot are never loaded by the renderer.

![Relay 07 tactical view](relay.png)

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
| Hover, then left click a reachable tile | Preview a route, then move Vega |
| Space or End Turn | Restore 12 movement points after movement finishes |
| H | Toggle the overlay and movement controls |
| R | Reset the scene and camera |
| Esc | Quit |

Vega spends one point per step. Red previews exceed the remaining allowance. The central grid supports movement inside a seven-by-seven area with blocked cells. The three other divers and the creature are animated scenery. The objective and health bar are illustrative. There is no combat or mission progression.

## Reproduce the preview

```sh
cargo test --locked
cargo run --locked --release -- --capture
cargo run --locked --release -- --retina
cargo run --locked --release -- --tour
```

Capture overwrites relay.png with a 1920 × 1080 offscreen frame. The `--retina` option writes a 2560 × 1440 frame to retina.png using the same size as a 1280 × 720 window at 2× display scale. Tour renders a six-second scripted camera orbit and movement sequence as 144 PNG files into tour/. To encode with FFmpeg, run

```sh
ffmpeg -framerate 24 -i tour/%03d.png -c:v libx264 -crf 17 -pix_fmt yuv420p -movflags +faststart ABYSS.mp4
```

These modes use the same scene, renderer and shaders as the window. They advance time deterministically, so playback speed is independent of rendering performance.

## Implementation and verification

- `src/main.rs` handles input, camera projection, picking, pathfinding and movement.
- `src/mesh.rs` and `src/world.rs` build the static reef and station and animate the divers, tentacles, particles and fish.
- `src/diver.rs` builds each articulated diver and positions their helmet lamp. `src/materials.rs` packs the embedded [Poly Haven maps](assets/README.md) into a mipmapped texture array.
- The renderer requests the adapter’s texture resolution limits and scales the drawable only if a physical dimension exceeds the hardware limit. It uses 4× multisampling when supported.
- `src/gpu.rs` runs a 2048² directional shadow pass followed by a shaded scene pass. `src/ocean.wgsl` handles surface variation, caustics, depth fog, approximate light scattering and beam effects.
- `src/hud.rs` draws the path and a vector interface.

The preview was rendered on Linux using Mesa llvmpipe. The source passed an Apple Silicon cargo check and tests covering Metal shader translation, camera picking, geometry, Retina sizing and movement. Linking, interactive input and GPU performance on macOS remain unverified. Models and materials are stylized. At low camera angles foreground scenery can obscure units. The shadows and light scattering are approximations.
