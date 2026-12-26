# ABYSS · The Ninth Bell

Vega hears a familiar lullaby on a flooded relay. Lead four divers through a short rescue campaign, follow two leads in either order and use recovered alloy to expand Nereid Base. The game uses Rust and wgpu with Metal on macOS.

![Start screen](title.png)

## Run on macOS

Install Apple's command line tools with `xcode-select --install` if needed. Install a current stable Rust toolchain from [rustup](https://rustup.rs/). In Terminal, change to the extracted directory containing Cargo.toml and run

```sh
cargo run --locked --release
```

The first build downloads dependencies. The program prints adapter details to Terminal. The macOS build requests only Metal through wgpu. WGSL shaders translate to Metal Shading Language at runtime. The compiled executable is `target/release/abyss` and needs no external asset files.

## Campaign

Choose **New Campaign** or press Enter. Select Relay 07 on the trench chart, read Vega’s message and deploy. The map unlocks Keel Wreck and Glass Vents after the first dive. Recover both leads and build sonar to find the last site. Select any completed site to reread its crew log.

![Trench chart](chart.png)

At Nereid Base, click an empty bay sharing an edge with a connected room, then select a module. You start with 70 alloy and two free power. Each module is unique and uses one power except the reactor. Click an installed room to recycle it for a full refund. The remaining base must stay connected and powered.

| Module | Alloy | Effect |
| --- | ---: | --- |
| Air plant | 35 | One extra turn per dive |
| Armory | 45 | Harpoons cost 3 AP instead of 4 |
| Salvage bay | 30 | Each remaining win pays 65 alloy instead of 45 |
| Sonar | 50 | Reveals the final site after both leads |
| Reactor | 40 | Adds three power |

![Base construction](base.png)

The game saves a single checkpoint in `~/.abyss-campaign` when you start a campaign, change the base or finish a mission. Continue restores the base and completed missions. Closing the game during a dive discards that dive. New Campaign asks before replacing a checkpoint.

## Diving

Move onto every gold diamond and defeat the guardian before your air runs out. Walking through a marker counts. Air is shared across the squad and measured in turns. Switch divers to spend everyone's AP before ending a turn. The last dive has one turn of air without the air plant. Losing or aborting costs no alloy.

![Tactical camera](relay.png)

| Input | Action |
| --- | --- |
| Enter on title | Continue or start |
| Tab / Enter on map | Select the next site / deploy |
| B on map / M at base | Open base / return to map |
| Esc on map / title | Return to title / quit |
| --- | --- |
| Right drag | Orbit and tilt |
| Q / E | Rotate |
| Scroll | Zoom |
| A or click the alien | Aim over the selected diver’s shoulder |
| Left click, F or Enter while aiming | Fire one harpoon at the locked alien |
| Tab or Next | Cycle Vega → Reef → Lin → Sato in either view |
| A or Esc while aiming | Return to the tactical camera |
| Hover, then left click a reachable tile | Preview a route, then move the selected diver |
| Space or End Turn | Spend one turn of air and restore AP |
| H | Toggle the overlay and movement controls |
| R | Restart the current dive |
| Esc in tactical view | Pause, resume or abort to map |

Each diver has 12 AP per turn. Walking costs 1 AP per tile and shooting costs 4 AP. The central seven-by-seven movement area has blocked cells and entry paths for the three supporting divers. A red preview exceeds the current diver’s AP. Wait until a move or shot finishes before changing divers.

![Shoulder camera](aim.png)

The reticle tracks the alien automatically. Four hits defeat the guardian. Try firing three shots as Vega, then press Tab and fire as Reef. Damage is applied when the harpoon arrives. The four missions share the station and reef environment. Obstacle layouts, guardian positions, objectives, lighting and air budgets vary. Shots are guaranteed hits. There are no cover checks, friendly fire or enemy attacks.

## Reproduce the preview

```sh
cargo test --locked
cargo run --locked --release -- --campaign-preview
cargo run --locked --release -- --capture
cargo run --locked --release -- --aim
cargo run --locked --release -- --aim-preview
cargo run --locked --release -- --combat-tour
cargo run --locked --release -- --retina
cargo run --locked --release -- --tour
```

The campaign preview writes title.png, chart.png, base.png and dive*.png without touching your checkpoint. The standalone capture modes bypass the campaign for the original combat demo. Use `--aim` to write aim.png, or `--aim-preview` for all four shoulder cameras. The `--combat-tour` option renders an 84-frame encounter. To encode it at 12 fps, run

```sh
ffmpeg -framerate 12 -i combat/%03d.png -c:v libx264 -crf 16 -pix_fmt yuv420p -movflags +faststart combat.mp4
```

Capture overwrites relay.png with a 1920 × 1080 offscreen frame. The `--retina` option writes a 2560 × 1440 frame to retina.png using the same size as a 1280 × 720 window at 2× display scale. Tour renders a six-second scripted camera orbit and movement sequence as 144 PNG files into tour/. To encode with FFmpeg, run

```sh
ffmpeg -framerate 24 -i tour/%03d.png -c:v libx264 -crf 17 -pix_fmt yuv420p -movflags +faststart ABYSS.mp4
```

These modes use the same scene, renderer and shaders as the window. They advance time deterministically, so playback speed is independent of rendering performance.

## Implementation and verification

- `src/campaign.rs` manages checkpoints, progression, room placement and mission outcomes. `src/campaign/display.rs` draws menus and handles their hit targets.
- `src/combat.rs` handles squad selection, shoulder framing, projectile timing, recoil and impacts.
- `src/main.rs` handles input, camera projection, picking, pathfinding and movement.
- `src/mesh.rs` and `src/world.rs` build the static reef and station and animate the divers, tentacles, particles and fish.
- `src/diver.rs` builds each articulated diver and positions their helmet lamp. `src/materials.rs` packs the embedded [Poly Haven maps](assets/README.md) into a mipmapped texture array.
- The renderer requests the adapter’s texture resolution limits and scales the drawable only if a physical dimension exceeds the hardware limit. It uses 4× multisampling when supported.
- `src/gpu.rs` runs a 2048² directional shadow pass followed by a 16-bit floating-point scene pass. `src/ocean.wgsl` handles surface variation, caustics, depth fog, approximate light scattering and beam effects.
- `src/finish.wgsl` uses the resolved scene color and view depth for contact shading, glow, filmic tone mapping and grain. The path is drawn in the world. The vector interface from `src/hud.rs` is composited after tone mapping.

The preview was rendered on Linux using Mesa llvmpipe. The source passed an Apple Silicon cargo check and tests covering Metal shader translation, camera picking, geometry, Retina sizing, squad movement, weapon alignment and combat. Linking, interactive input and GPU performance on macOS remain unverified. Models and materials are stylized. At low camera angles foreground scenery can obscure units. The shadows and light scattering are approximations.
