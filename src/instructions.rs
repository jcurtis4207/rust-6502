use crate::state::State;
use crate::registers::*;

fn get_group_one_operand(address_mode: u8, state: &mut State) -> u8 {
    let operand: u8 = match address_mode {
        0b000 => state.get_indexed_indirect_value(state.registers.x),
        0b001 => state.get_zero_page_value(),
        0b010 => state.get_immediate_value(),
        0b011 => state.get_absolute_value(),
        0b100 => state.get_indirect_indexed_value(state.registers.y),
        0b101 => state.get_zero_indexed_value(state.registers.x),
        0b110 => state.get_absolute_indexed_value(state.registers.y),
        0b111 => state.get_absolute_indexed_value(state.registers.x),
        _ => panic!("Invalid group 1 addressing mode: {address_mode:b}")
    };
    operand

}

pub fn lda(address_mode: u8, state: &mut State) {
    state.registers.a = get_group_one_operand(address_mode, state);
    state.registers.set_z(state.registers.a == 0);
    state.registers.set_n((state.registers.a & NEGATIVE_BIT) > 0);
}

pub fn ora(address_mode: u8, state: &mut State) {
    state.registers.a = state.registers.a | get_group_one_operand(address_mode, state);
    state.registers.set_z(state.registers.a == 0);
    state.registers.set_n((state.registers.a & NEGATIVE_BIT) > 0);
}

pub fn and(address_mode: u8, state: &mut State) {
    state.registers.a = state.registers.a & get_group_one_operand(address_mode, state);
    state.registers.set_z(state.registers.a == 0);
    state.registers.set_n((state.registers.a & NEGATIVE_BIT) > 0);
}

pub fn eor(address_mode: u8, state: &mut State) {
    state.registers.a = state.registers.a ^ get_group_one_operand(address_mode, state);
    state.registers.set_z(state.registers.a == 0);
    state.registers.set_n((state.registers.a & NEGATIVE_BIT) > 0);
}

pub fn cmp(address_mode: u8, state: &mut State) {
    let operand: u8 = get_group_one_operand(address_mode, state);
    let (result, _) = state.registers.a.overflowing_sub(operand);
    state.registers.set_c(state.registers.a >= operand);
    state.registers.set_z(state.registers.a == operand);
    state.registers.set_n((result & NEGATIVE_BIT) > 0);
}

fn execute_adc(operand: u8, state: &mut State) {
    let input: u8 = state.registers.a;
    let sum: u16 = input as u16 + operand as u16 + state.registers.get_c() as u16;
    state.registers.a = sum as u8;
    state.registers.set_c(sum > 0xFF);
    state.registers.set_z(state.registers.a == 0);
    state.registers.set_n((state.registers.a & NEGATIVE_BIT) > 0);
    state.registers.set_v(((input as u16 ^ sum) & (operand as u16 ^ sum) & 0x80) != 0);
}

pub fn adc(address_mode: u8, state: &mut State) {
    execute_adc(get_group_one_operand(address_mode, state), state);
}

pub fn sbc(address_mode: u8, state: &mut State) {
    execute_adc(get_group_one_operand(address_mode, state) ^ 0xFF, state);
}

pub fn sta(address_mode: u8, state: &mut State) {
     let address: u16 = match address_mode {
        0b000 => state.get_indexed_indirect_address(state.registers.x),
        0b001 => state.get_zero_page_address(),
        0b011 => state.get_absolute_address(),
        0b100 => state.get_indirect_indexed_address(state.registers.y),
        0b101 => state.get_zero_indexed_address(state.registers.x),
        0b110 => state.get_absoluted_indexed_address(state.registers.y),
        0b111 => state.get_absoluted_indexed_address(state.registers.x),
        _ => panic!("Invalid addressing mode for STA: {address_mode:b}")
    };
    state.write_memory(address, state.registers.a);
}