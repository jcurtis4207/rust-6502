# 6502 Emulator

This is a basic emulator for the 6502 CPU, using only the original opcodes.

This is my first rust project, and is port of my existing 6502 Emulator (written in C).

#

## Functionality

Currently, the emulator can read in a binary file and execute it.
The file must be specified inside `main.rs` function, as well as the addresses for ROM_START, PROGRAM_START, and EXIT_ADDRESS. These can be found in the listing file:

```
Wrote binary from address $000a through $3618.
Total size 13839 bytes.
Program start address is at $0400 (1024).
```

## Usage

The repository's default configuration is to run the functional test from [Klaus2m5](https://github.com/Klaus2m5/6502_65C02_functional_tests). The included version has decimal mode disabled. To run the functional test use `cargo run`.

The repo also includes unit tests for all instructions and some basic memory functions.To run the unit tests use `cargo test`.
