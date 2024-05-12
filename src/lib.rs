#[cfg(test)]
mod tests;

use instructions::*;
pub mod instructions;
use state::State;
pub mod state;
pub mod registers;

const ROM_START: u16 = 0xA000;

fn reset(state: &mut State) {
    // set init vector to rom address - 0xA000
    state.write_memory(0xFFFC, ROM_START as u8);
    state.write_memory(0xFFFD, (ROM_START >> 8) as u8);
    // set BRK vector - 0xFFFA
    state.write_memory(0xFFFE, 0xFA);
    state.write_memory(0xFFFF, 0xFF);
    state.write_memory(0xFFFA, 0xFF);
    // initialize registers
    state.registers.pc = state.read_memory_word(0xFFFC);
    state.registers.sp = 0xFF;
}

pub fn run() {
    let mut state: State = State::new();
    reset(&mut state);
}
