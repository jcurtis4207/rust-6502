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
