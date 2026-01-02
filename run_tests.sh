#!/bin/bash

# Run with scenario A
cargo run --release -- --scenario "narrow" --interval 2.0
cargo run --release -- --scenario "narrow" --interval 1.0
cargo run --release -- --scenario "narrow" --interval 0.5
cargo run --release -- --scenario "narrow" --interval 0.25
cargo run --release -- --scenario "narrow" --interval 0.167
cargo run --release -- --scenario "narrow" --interval 0.125
# cargo run --release -- --scenario "narrow" --interval 0.100

# cargo run --release -- --scenario "corridor" --interval 4.0
# cargo run --release -- --scenario "corridor" --interval 2.0
# cargo run --release -- --scenario "corridor" --interval 1.0
# cargo run --release -- --scenario "corridor" --interval 0.5
# cargo run --release -- --scenario "corridor" --interval 0.333
# cargo run --release -- --scenario "corridor" --interval 0.250
# cargo run --release -- --scenario "corridor" --interval 0.200
