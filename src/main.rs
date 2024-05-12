/*
    -- Helpful Docs --
    http://6502.org/users/obelisk/
    https://llx.com/Neil/a2/opcodes.html
    https://wiki.cdot.senecacollege.ca/wiki/6502_Addressing_Modes
    http://www.emulator101.com/6502-addressing-modes.html
    https://www.righto.com/2012/12/the-6502-overflow-flag-explained.html
    wiki.nesdev.com/w/index.php/Status_flags

    -- Functional tests --
    https://github.com/Klaus2m5/6502_65C02_functional_tests

    The included functional test (created from the above repo) signifies success when the
    program counter reaches address 0x3381 (as can be seen in the included listing file).
*/

fn main() {
    rust_6502::run("test_roms/function_test.bin");
}
