# skrs-os

A hobby x86_64 operating system written in Rust, built from scratch. This is a work in progress — features will be added incrementally.

## Current state

- Bare-metal kernel entry (`#![no_std]`, `#![no_main]`)
- Prints "Hello World!" to the VGA text buffer at `0xb8000`

## Prerequisites

- Rust nightly (managed via `rust-toolchain.toml`)
- [`bootimage`](https://github.com/rust-osdev/bootimage): `cargo install bootimage`
- [QEMU](https://www.qemu.org/): `brew install qemu` (macOS)

## Run

```sh
cargo run
```

This builds a bootable disk image via `bootimage` and launches it in QEMU.

## License

MIT
