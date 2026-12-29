# Headless measurements

Measured on the local Apple Silicon arm64 macOS host with Rust 1.100.1, release optimization, seed 42 and First Connections. Timing includes simulation ticks and canonical hashing, excluding initialization and report export. The game capture was running during measurement, so results may vary.

| Initial population | Ticks | Mean ms per tick |
| -----------------: | ----: | ---------------: |
|              1,000 |   100 |            0.718 |
|              5,000 |   100 |            3.760 |
|             10,000 |    50 |            7.737 |
|             25,000 |    20 |           20.531 |

All four runs reported zero conservation errors. These short runs do not establish sustained rendering FPS. The desktop 60 FPS target requires testing on representative GPUs.

Reproduce with `cargo run --release --bin mycelium-headless -- --seed 42 --scenario 0 --population 5000 --ticks 100`.
