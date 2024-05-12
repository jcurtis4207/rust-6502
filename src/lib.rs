#[cfg(test)]
mod tests;

use registers::Registers;
pub mod registers;
use instructions::*;
pub mod instructions;
use memory::*;
pub mod memory;

const MAX_MEM: u32 = 65536;
const ROM_START: u16 = 0xA000;

fn reset(registers: &mut Registers, ram: &mut [u8]) {
    // set init vector to rom address - 0xA000
    write_memory(0xFFFC, ROM_START as u8, ram);
    write_memory(0xFFFD, (ROM_START >> 8) as u8, ram);
    // set BRK vector - 0xFFFA
    write_memory(0xFFFE, 0xFA, ram);
    write_memory(0xFFFF, 0xFF, ram);
    write_memory(0xFFFA, 0xFF, ram);
    // initialize registers
    registers.pc = read_memory_word(0xFFFC, ram);
    registers.sp = 0xFF;
}

pub fn run() {
    let mut ram: [u8; MAX_MEM as usize] = [0; MAX_MEM as usize];
    let mut registers: Registers = Registers{ a: 0, x: 0, y: 0, sp: 0, pc: 0, flags: 0 };
    reset(&mut registers, &mut ram);
}
