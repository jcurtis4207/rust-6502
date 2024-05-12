use crate::registers::*;
use crate::memory::*;

fn get_group_one_operand(address_mode: u8, registers: &mut Registers, ram: &[u8]) -> u8 {
    let operand: u8 = match address_mode {
        0b000 => get_indexed_indirect_value(registers.x, registers, ram),
        0b001 => get_zero_page_value(registers, ram),
        0b010 => get_immediate_value(registers, ram),
        0b011 => get_absolute_value(registers, ram),
        0b100 => get_indirect_indexed_value(registers.y, registers, ram),
        0b101 => get_zero_indexed_value(registers.x, registers, ram),
        0b110 => get_absolute_indexed_value(registers.y, registers, ram),
        0b111 => get_absolute_indexed_value(registers.x, registers, ram),
        _ => panic!("Invalid group 1 addressing mode: {address_mode:b}")
    };
    operand
}

pub fn lda(address_mode: u8, registers: &mut Registers, ram: &[u8]) {
    registers.a = get_group_one_operand(address_mode, registers, ram);
    registers.set_z(registers.a == 0);
    registers.set_n((registers.a & NEGATIVE_BIT) > 0);
}
