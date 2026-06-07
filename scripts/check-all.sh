#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

cargo fmt --all --manifest-path "$ROOT/commerce-workspace/Cargo.toml"
cargo fmt --all --manifest-path "$ROOT/audit-workspace/Cargo.toml"

cargo check --workspace --manifest-path "$ROOT/commerce-workspace/Cargo.toml"
cargo check --workspace --manifest-path "$ROOT/audit-workspace/Cargo.toml"
