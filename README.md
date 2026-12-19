# Privacy Accounting Engine

[![CI](https://github.com/MonikaDvorackova/privacy-accounting-engine/actions/workflows/ci.yml/badge.svg)](https://github.com/MonikaDvorackova/privacy-accounting-engine/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/License-MIT-lightgrey.svg)](LICENSE)

## Overview

Dependency-free Rust reference implementation for composing a Gaussian mechanism using Renyi-DP bounds and converting to an (epsilon, delta) bound over a finite order grid.

## Quickstart

```sh
cargo run --release
```

## Verification

```sh
cargo test --all-targets
```

## Scope and limitations

Reference Gaussian mechanism accountant; no validated subsampling accounting.

## Portfolio

Part of the [engineering prototype collection](https://github.com/MonikaDvorackova/MonikaDvorackova/blob/main/ENGINEERING.md).
