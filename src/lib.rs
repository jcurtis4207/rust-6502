#[cfg(test)]
mod tests;

pub mod state;
pub mod registers;
pub mod decode;
pub mod instructions;

use std::process;
use std::io::*;
use std::fs::File;
use state::State;
use decode::execute_instruction;

const ROM_START: usize = 0x00A;
const PROGRAM_START: usize = 0x400;
const EXIT_ADDRESS: u16 = 0x3381;

fn reset(state: &mut State) {
    state.write_memory(0xFFFC, PROGRAM_START as u8);
    state.write_memory(0xFFFD, (PROGRAM_START >> 8) as u8);
    // set BRK vector - 0xFFFA
    state.write_memory(0xFFFE, 0xFA);
    state.write_memory(0xFFFF, 0xFF);
    state.write_memory(0xFFFA, 0xFF);
    // initialize registers
    state.registers.pc = state.read_memory_word(0xFFFC);
    state.registers.sp = 0xFF;
}

fn read_rom(file_path: &str, state: &mut State) {
    let mut fd: File = File::open(file_path).unwrap();
    // HACK: read file into a buffer, then copy that buffer into ram
    let mut buffer = [0xFF; 0x10000 - ROM_START];
    fd.read(&mut buffer).unwrap();
    state.ram[ROM_START..].clone_from_slice(&buffer[..]);
}

pub fn run() {
    let mut state: State = State::new();
    reset(&mut state);
    read_rom("test_roms/function_test.bin", &mut state);

    loop {
        execute_instruction(state.fetch_instruction(), &mut state);

        if state.registers.pc == EXIT_ADDRESS {
            println!("Test completed successfully!");
            process::exit(0);
        }
    }
}
