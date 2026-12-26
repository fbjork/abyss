# ABYSS · The Ninth Bell

An alien mimics the voice of Vega’s missing sister to lure a repair crew out of cover. Lead four divers through the attacks, rescue trapped crews and use recovered alloy to expand Nereid Base. The game uses Rust and wgpu with Metal on macOS.

![Start screen](title.png)

## Run on macOS

Install Apple's command line tools with `xcode-select --install` if needed. Install a current stable Rust toolchain from [rustup](https://rustup.rs/). In Terminal, change to the extracted directory containing Cargo.toml and run

```sh
cargo run --locked --release
```

The first build downloads dependencies. The program prints adapter details to Terminal. The macOS build requests only Metal through wgpu. WGSL shaders translate to Metal Shading Language at runtime. The compiled executable is `target/release/abyss` and needs no external asset files.

## Title screen

Earth turns beneath four pulsing signals marking fictional alien bases in the Atlantic. The markers are part of the title display. Choose a mission on the trench chart. The game opens with *Signal*, a 48-second original theme. Press **M** or click the waveform to toggle the music. It fades out when you enter the campaign. The game runs silently if no output device is available.

## Campaign

Choose **New Campaign** or press N. Click a difficulty or use the number keys. Enter selects Normal. Your choice carries through retries and saves. Earlier checkpoints use Normal and unlock research for sites already cleared.

| Key | Difficulty | Enemy health | Air |
| --- | --- | --- | --- |
| 1 | Easy | 1 HP less per alien | One extra turn |
| 2 | Normal | Standard | Standard |
| 3 | Hard | 1 HP more per alien | Standard |

![New campaign difficulty](difficulty.png)

Select Relay 07 on the trench chart, read Vega’s message and deploy. The map unlocks Keel Wreck and Glass Vents after the first dive. Recover both leads and either build sonar or study Passive Sonar to find the last site. Select any completed site to reread its crew log.

![Trench chart](chart.png)

### Captures and research

Open **Research** from the chart or base, or press **L** there or after a victory. The lab has 28 projects in four trees. Use **Tab**, the arrow keys or the tabs at the top to change trees. Follow the arrows from left to right. Click a gold project or press its number **1–7** to study it immediately. Cyan means active. A numbered requirement points to the prerequisite in the same tree.

**Xenology** uses alloy and samples automatically recovered on successful dives. Specimens cost 15 alloy each and weapons cost 25. Aborted and failed dives yield no samples. Research never consumes the sample.

![Xenology](lab.png)

**Divers, Arsenal and Systems** share a budget of research points (RP). You start with 6 RP and earn 6 per victory. Earlier saves keep existing research and receive credit for completed sites. The first project costs 1 RP. Each path then costs 2, 3 and 4 RP. With 24 RP before the finale you can complete one full tree for 19 RP or mix paths. The last project on each path also requires a recovered sample.

| Tree | Starting project | Upper path | Lower path |
| --- | --- | --- | --- |
| Xenology | Siren Gills | Knifefin Senses → Warden Tendons → Arc Rifle | Husk Plates → Reaver Carapace → Void Lance |
| Divers | Dive Drills | Kick Training → Rescue Drills → Adrenal Surge | Trauma Care → Field Triage → Tissue Repair |
| Arsenal | Fast Loader | Hollow Point → Barbed Shaft → Coil Recovery | Arc Weave → Impact Gel → Decoy Buoys |
| Systems | Fuel Cells | Ore Refining → Salvage Drones → Passive Sonar | CO2 Scrubber → Bubble Trap → Pulse Jammer |

For a rescue-focused start, spend the first 6 RP on Dive Drills, Trauma Care and Field Triage. Every diver starts with an extra action point per turn and an extra hit point. Reaching a new pod heals each survivor by one hit point.

![Diver training](dive-lab-1.png)
![Arsenal](dive-lab-2.png)
![Base systems](dive-lab-3.png)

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

Reach every gold escape pod and eliminate all attackers before the squad runs out of air. Walking through a pod’s tile rescues the crew. Before upgrades on Normal and Hard, the first three dives have four turns each. The last has three. The air plant adds one turn per dive.

Watch for the Siren’s burning central slit, the Knifefin’s three rippling fins and the Husk’s pulsing bell. Wardens have pale green skin and streaming gills. Reavers have a hunched silhouette and a red mantle covered in growths.

![A Siren returning fire](counter.png)

### Surviving an attack

Each diver starts with **4 HP**. The right panel shows health and remaining AP. At zero HP a diver dies, loses their remaining actions and drops out of the selection order for that dive. A squad wipe fails the mission. The next deployment or retry starts with a full team. Aborting or losing a mission costs no alloy.

A **red exclamation mark** means the alien has a reaction available. The first hit it survives each round makes it move toward a firing position and counterattack the shooter if in range. A Knifefin can instead spend its reaction to intercept a diver passing within three metres. Counterattacks deal one less damage than regular attacks. The camera returns to the tactical view during a reaction.

When you end the turn, each surviving alien moves and attacks once, even if it already countered. Aliens favor nearby and wounded divers. Swimmers can cross low obstacles. Armed bipeds look for clear routes around crates and hazards. A crate or site obstacle between the attacker and diver absorbs one point of ranged damage. This can block a counterattack entirely.

| Attacker | Normal HP | Regular attack | Tactic |
| --- | ---: | --- | --- |
| Siren | 4 | 2 damage within 11.5 m | Fires long-range bolts and seeks open angles |
| Knifefin | 2 | 3 damage within 2.15 m | Rushes divers and ignores cover |
| Husk | 3 | 2 damage within 5 m | Closes in slowly to fire at short range |
| Warden | 2 | 2 damage within 9 m | Flanks with an arc rifle |
| Reaver | 3 | 3 damage within 7 m | Advances with a void lance |

![Warden at Relay 07](dive-warden.png)
![Reaver at Keel Wreck](dive-reaver.png)

Dives have a looping regulator breath, footfalls synchronized to the stride and a harpoon discharge. Moving and attacking aliens have distinct pitches and weapon layers. On a lethal hit the alien cries out, rolls onto the seabed and makes a separate impact sound. The body remains there for the rest of the dive.

![Squad under attack](assault.png)

### Controls

| Input | Action |
| --- | --- |
| Enter on title | Continue or start |
| L on map, base or victory screen | Open research |
| Tab or arrows in lab | Switch trees |
| 1–7 in lab | Study a project in the current tree |
| Tab / Enter on map | Select the next site / deploy |
| B on map / M at base | Open base / return to map |
| Esc on map / title | Return to title / quit |
| Right drag | Orbit and tilt |
| Q / E | Rotate |
| Scroll | Zoom |
| A or click an alien or its label | Aim over the selected diver’s shoulder |
| T | Cycle living targets in either view |
| Left click, F or Enter while aiming | Fire one harpoon at the locked alien |
| Tab or Next | Cycle Vega → Reef → Lin → Sato in either view |
| A or Esc while aiming | Return to the tactical camera |
| Hover, then left click a reachable tile | Preview a route, then move the selected diver |
| Space or End Turn | Resolve enemy actions, spend one turn of air and restore AP |
| H | Toggle the overlay and movement controls |
| R | Restart the current dive |
| Esc in tactical view | Pause, resume or abort to map |

Divers turn their heads and shoulders into bends before their hips follow. They slow down for tight turns, plant their boots in time with distance traveled and keep facing their last direction of travel. Lin stands to walk and kneels again on arrival.

Before upgrades, each surviving diver has 12 AP per turn. Walking costs 1 AP per tile and shooting costs 4 AP. The central seven-by-seven movement area has blocked cells and entry paths for the three supporting divers. An amber path warns of a Knifefin ambush. A red preview exceeds the current diver’s AP. Wait until a move or shot finishes before changing divers.

![Shoulder camera](aim.png)

Harpoons track the selected target and deal one base damage on impact. Player shots always hit and cannot injure teammates. An alien killed by a shot cannot counter it. Switch shooters with Tab to avoid exposing a wounded diver to a fresh reaction. The four sites share the same station and reef with different hazards and enemy groups.

## Reproduce the preview

```sh
cargo test --locked
cargo run --locked --release -- --campaign-preview
cargo run --locked --release -- --title
cargo run --locked --release -- --intro-tour
cargo run --locked --release -- --assault-tour
cargo run --locked --release -- --capture
cargo run --locked --release -- --aim
cargo run --locked --release -- --aim-preview
cargo run --locked --release -- --combat-tour
cargo run --locked --release -- --retina
cargo run --locked --release -- --tour
```

Use `--title` for a 1080p title frame. The `--intro-tour` option renders the menu and a squad movement example with the in-game audio mixer. Encode the ten-second preview with

```sh
ffmpeg -framerate 12 -i intro/%03d.png -f f32le -ac 2 -ar 48000 -i intro/track.f32 -c:v libx264 -crf 16 -pix_fmt yuv420p -c:a aac -b:a 192k intro.mp4
```

Use the following commands to render a short encounter with sound and encode it in FFmpeg.

```sh
cargo run --locked --release -- --sound-tour
ffmpeg -framerate 10 -i encounter/%03d.png -f f32le -ar 48000 -ac 2 -i encounter/track.f32 -c:v libx264 -crf 15 -pix_fmt yuv420p -c:a aac -b:a 192k Encounter.mp4
```

Use `--species` to compare the five aliens in the same aiming view without the HUD. It writes one `dive-species-NAME.png` per species.

The campaign preview writes title.png, difficulty.png, lab.png, chart.png, base.png, counter.png, assault.png and dive*.png without touching your checkpoint. The assault tour records a shot and the ensuing alien turn from the final dive. Encode it with `ffmpeg -framerate 10 -i assault/%03d.png -c:v libx264 -crf 16 -pix_fmt yuv420p assault.mp4`. The standalone capture modes bypass the campaign for the original combat demo. Use `--aim` to write aim.png, or `--aim-preview` for all four shoulder cameras. The `--combat-tour` option renders an 84-frame encounter. To encode it at 12 fps, run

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
- `src/music.rs` loops the title music and handles fades. `src/xeno.rs` builds and animates all five aliens. `src/motion.rs` controls diver turns, stride and foot placement.
- `src/sound.rs` mixes combat sound effects with breathing. `src/research.rs` maps captures to lab projects.
- `src/hostile.rs` handles alien groups, target selection, movement, cover, reactions and attack timing.
- `src/combat.rs` handles squad selection, shoulder framing, projectile timing, recoil and impacts.
- `src/main.rs` handles input, camera projection, picking, pathfinding and movement.
- `src/mesh.rs` and `src/world.rs` build the static reef and station and animate the divers, tentacles, particles and fish.
- `src/diver.rs` builds each articulated diver and positions their helmet lamp. `src/materials.rs` packs the embedded [Poly Haven maps](assets/README.md) into a mipmapped texture array.
- The renderer requests the adapter’s texture resolution limits and scales the drawable only if a physical dimension exceeds the hardware limit. It uses 4× multisampling when supported.
- `src/gpu.rs` runs a 2048² directional shadow pass followed by a 16-bit floating-point scene pass. `src/ocean.wgsl` handles surface variation, caustics, depth fog, approximate light scattering and beam effects.
- `src/finish.wgsl` uses the resolved scene color and view depth for contact shading, glow, filmic tone mapping and grain. The path is drawn in the world. The vector interface from `src/hud.rs` is composited after tone mapping.

The preview was rendered on Linux using Mesa llvmpipe. The source passed an Apple Silicon cargo check and tests covering Metal shader translation, camera picking, geometry, Retina sizing, squad movement, weapon alignment and combat. Linking, interactive input and GPU performance on macOS remain unverified. Models and materials are stylized. At low camera angles foreground scenery can obscure units. The shadows and light scattering are approximations.
