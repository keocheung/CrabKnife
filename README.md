# CrabKnife

CrabKnife is a minimalist native desktop developer toolbox written in Rust with `gpui` and `gpui-component`.

## Features

- **Regex**: Rust `regex` testing with inline flags (`i`, `m`, `s`), live match & capture group highlights in a line-numbered editor, and match inspector.
- **Hex**: Hexadecimal to string decoding (`UTF-8`, `UTF-16 LE`, `UTF-16 BE`, `GBK`).
- **Base64**: Live two-way Base64 encoding and decoding.
- **Hash**: `MD5`, `SHA-1`, `SHA-256`, `SHA-384`, `SHA-512`, `BLAKE3`, and `CRC32` hashing for text and streaming files with progress, cancellation, and digest verification.
- **Radix**: Two's-complement signed integer conversion (`8`–`128` bit, Big/Little endian) across decimal, hex, octal, and binary.
- **Float**: IEEE 754 floating-point conversion (`f16`, `f32`, `f64`, Big/Little endian).
- **Password**: OS CSPRNG password generator with configurable character sets, length, and count.
- **QR Code**: Vector QR code preview with adjustable error correction (`L`, `M`, `Q`, `H`) and PNG export.
- **Quick Switch**: Press `Cmd+K` (`Ctrl+K`) to jump to any tool.
- **Settings**: Theme mode (`System`, `Light`, `Dark`) and separate UI / editor font family and size controls.

## Run

```bash
cargo run
```

## Check

```bash
cargo fmt --check
cargo check
cargo test
```
