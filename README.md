# Mycelium Treaty

An offline desktop strategy simulation of underground symbiosis. Guide connections between plant roots and fungal networks, manage nutrient shortages and quarantine blight across seasonal cycles.

![Observatory gameplay](docs/observatory.png)

[Blight inspector](docs/blight-inspector.png)

## Getting started

Install Rust through rustup and a GPU driver supporting the platform's Bevy renderer. The repository pins Rust 1.100.1 and Bevy 0.20.1. The lockfile records the complete dependency resolution.

```sh
cargo run --locked --release --bin mycelium-treaty
```

On Linux install the development packages for ALSA, X11, Wayland and xkbcommon. The CI workflow lists the Ubuntu package names. Run from the repository root when developing.

See [controls](docs/controls.md) for interaction details. Press H for telemetry and D for diagnostics. Sound is optional and starts muted.

## Headless simulation

```sh
cargo run --release --locked --bin mycelium-headless -- --seed 42 --scenario 0 --population 5000 --ticks 1000 --json report.json --csv report.csv --save world.myt
cargo run --release --locked --bin mycelium-headless -- --replay world.myt --ticks 0
```

Scenario indices follow the library order First Connections, The Thaw, Dry Season, Silent Blight, Fractured Forest, Deep Roots and Sandbox. `--season-length` controls ticks per season. The command reports elapsed time and mean tick duration. The desktop uses a 20 Hz fixed timestep with 1×, 2× and 5× playback.

## Architecture

```text
Input → intervention queue → single-threaded Bevy ECS schedule
                                  │
                          authoritative world
                           ↙       ↓       ↘
                      save     telemetry    render snapshot
                                              ↓
                                      batched mesh + UI
```

The simulation crate depends only on Bevy ECS and the standard library. It runs without a window or graphics device. Stable organism IDs identify saved entities and graph edges. Bevy entity IDs remain internal. The desktop owns the wall-clock accumulator and submits fixed ticks. Rendering never advances authoritative state directly.

### Ecological model

This is a stylized strategy model, with no claim of biological forecasting accuracy. Root systems produce carbon, soil replenishes minerals and water, and decomposers release minerals. Seasonal production and water demand vary. Organisms have role-specific capacities and maintenance needs. Healthy organisms can bud in spring and autumn by splitting existing reserves.

Each tick applies interventions, advances the clock, produces resources, calculates demands, proposes transfers, resolves them against available reserves and capacity, commits transfers, updates blight and health, and processes growth. A rotating stable ordering distributes competing requests. Transfers lose a fraction in transit. The ledger accounts for initial reserves, production, consumption and loss. Quarantine blocks both transmission and beneficial transport.

### Determinism

All authoritative resource and health calculations use integers. The schedule explicitly uses Bevy's single-threaded executor and chained systems. Organisms are processed in stable ID order, edges have deterministic insertion order, and spatial buckets use ordered maps. SplitMix64 initializes the world with wrapping integer operations. Its state is saved. The canonical encoding uses little-endian 64-bit fields and an FNV-1a fingerprint. The fingerprint detects accidental differences and is not a cryptographic signature.

### Persistence

Version one saves begin with the ASCII magic `MYCELIUM1`, followed by seed, initial population, RNG state, tick, season length, scenario, next ID, organism records, edges, nutrient ledger, pending commands and recorded interventions. A trailing 64-bit checksum covers the preceding bytes. Loading validates bounds and conservation, then rebuilds derived spatial indexes. History and visual animation are not authoritative and are rebuilt during subsequent play. Replay recreates the initial world and applies recorded commands at their original ticks.

### Validation

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release
```

Tests cover RNG fixtures, conservation, replay, save continuation, quarantine, network changes, seasonal transitions and a 10,000-tick run. The checked-in fixture is in `crates/simulation/tests/fixtures`. To update a golden fixture after an intentional model change, review the changed behavior, generate the new hash with the headless command and update the associated test with the reason for the change.

### Performance

See the [measured benchmarks](docs/benchmarks.md). Use the headless command in release mode to measure your machine. The simulation targets 5,000 organisms at 20 Hz and desktop rendering targets 60 FPS. Actual performance depends on hardware, population and interventions. The renderer batches network geometry into one mesh and limits rebuild frequency. Telemetry history and event logs are bounded.

### Distribution

Run `python3 scripts/package.py` on each target OS after installing the native toolchain. It builds a release, stages assets and creates a platform archive under `dist`. macOS receives an application bundle. Builds are unsigned and may require platform signing for public distribution.

The [butler installation guide](https://itch.io/docs/butler/installing.html) and [upload guide](https://itch.io/docs/butler/pushing.html) describe itch.io publishing. The included publish script requires explicit authorization through `MYCELIUM_PUBLISH_AUTHORIZED=yes` and an authenticated butler installation. No upload is performed automatically.

Original identity artwork is in `assets/branding`. Seasonal audio is generated by `scripts/generate_audio.py`. The cover and icon are generated by `scripts/generate_art.py` and rendered from SVG with ImageMagick.

### Accessibility and limitations

The interface provides keyboard focus, visible selection, scalable UI, high-contrast text, optional motion and sound, and numerical telemetry. Screen-reader behavior has not been verified across platforms. The simulation uses a simplified soil grid and fictional ecological parameters. Platform releases require native build and smoke tests.

Scenario configurations can be shared with the headless tool. Export with
`--export-config scenario.txt` and import with `--config scenario.txt`.
Explicit command-line values override the imported configuration.
