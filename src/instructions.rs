use crate::state::State;
use crate::registers::*;

fn set_z_flag(operand: u8, state: &mut State) {
    state.registers.set_z(operand == 0);
}

fn set_n_flag(operand: u8, state: &mut State) {
    state.registers.set_n((operand & NEGATIVE_BIT) > 0);
}

/* Group One */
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
    set_z_flag(state.registers.a, state);
    set_n_flag(state.registers.a, state);
}

pub fn ora(address_mode: u8, state: &mut State) {
    state.registers.a = state.registers.a | get_group_one_operand(address_mode, state);
    set_z_flag(state.registers.a, state);
    set_n_flag(state.registers.a, state);
}

pub fn and(address_mode: u8, state: &mut State) {
    state.registers.a = state.registers.a & get_group_one_operand(address_mode, state);
    set_z_flag(state.registers.a, state);
    set_n_flag(state.registers.a, state);
}

pub fn eor(address_mode: u8, state: &mut State) {
    state.registers.a = state.registers.a ^ get_group_one_operand(address_mode, state);
    set_z_flag(state.registers.a, state);
    set_n_flag(state.registers.a, state);
}

pub fn cmp(address_mode: u8, state: &mut State) {
    let operand: u8 = get_group_one_operand(address_mode, state);
    let (result, _) = state.registers.a.overflowing_sub(operand);
    state.registers.set_c(state.registers.a >= operand);
    state.registers.set_z(state.registers.a == operand);
    set_n_flag(result, state);
}

fn execute_adc(operand: u8, state: &mut State) {
    let input: u8 = state.registers.a;
    let sum: u16 = input as u16 + operand as u16 + state.registers.get_c() as u16;
    state.registers.a = sum as u8;
    state.registers.set_c(sum > 0xFF);
    set_z_flag(state.registers.a, state);
    set_n_flag(state.registers.a, state);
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

/* Group Two */
fn get_group_two_three_operand(address_mode: u8, index: u8, state: &mut State) -> u8 {
    let operand: u8 = match address_mode {
        0b000 => state.get_immediate_value(),
        0b001 => state.get_zero_page_value(),
        0b010 => state.registers.a,
        0b011 => state.get_absolute_value(),
        0b101 => state.get_zero_indexed_value(index),
        0b111 => state.get_absolute_indexed_value(index),
        _ =>  panic!("Invalid group 2/3 addressing mode: {address_mode:b}")
    };
    operand
}

fn get_group_two_three_address(address_mode: u8, index: u8, state: &mut State) -> u16 {
    let address: u16 = match address_mode {
        0b000 => state.fetch_instruction() as u16,
        0b001 => state.get_zero_page_address(),
        0b011 => state.get_absolute_address(),
        0b101 => state.get_zero_indexed_address(index),
        0b111 => state.get_absoluted_indexed_address(index),
        _ => panic!("Invalid group 2/3 addressing mode: {address_mode:b}")
    };
    address
}

fn check_address_mode(address_mode: u8, invalid_mode: u8) {
    if address_mode == invalid_mode {
        panic!("Invalid address mode: {address_mode:b}");
    }
}

fn get_shift_args(address_mode: u8, state: &mut State) -> (u8, u16, bool) {
    let use_a_register: bool = address_mode == 0b010;
    let operand: u8;
    let mut address: u16 = 0;
    if use_a_register {
        operand = state.registers.a;
    } else {
        address = get_group_two_three_address(address_mode, state.registers.x, state);
        operand = state.read_memory(address);
    }
    (operand, address, use_a_register)
}

pub fn ldx(address_mode: u8, state: &mut State) {
    check_address_mode(address_mode, 0b010);
    state.registers.x = get_group_two_three_operand(address_mode, state.registers.y, state);
    set_z_flag(state.registers.x, state);
    set_n_flag(state.registers.x, state);
}

pub fn asl(address_mode: u8, state: &mut State) {
    check_address_mode(address_mode, 0b000);
    let (operand, address, use_a_register) = get_shift_args(address_mode, state);
    state.registers.set_c(operand >= 0x80);
    let new_operand: u8 = operand << 1;
    set_z_flag(new_operand, state);
    set_n_flag(new_operand, state);

    if use_a_register {
        state.registers.a = new_operand;
    } else {
        state.write_memory(address, new_operand);
    }
}

pub fn lsr(address_mode: u8, state: &mut State) {
    check_address_mode(address_mode, 0b000);
    let (operand, address, use_a_register) = get_shift_args(address_mode, state);
    state.registers.set_c((operand & 0x01) > 0);
    let new_operand: u8 = operand >> 1;
    set_z_flag(new_operand, state);
    set_n_flag(new_operand, state);

    if use_a_register {
        state.registers.a = new_operand;
    } else {
        state.write_memory(address, new_operand);
    }
}

pub fn rol(address_mode: u8, state: &mut State) {
    check_address_mode(address_mode, 0b000);
    let (operand, address, use_a_register) = get_shift_args(address_mode, state);
    let new_operand: u8 = (operand << 1) | state.registers.get_c() as u8;
    state.registers.set_c(operand >= 0x80);
    set_z_flag(new_operand, state);
    set_n_flag(new_operand, state);

    if use_a_register {
        state.registers.a = new_operand;
    } else {
        state.write_memory(address, new_operand);
    }
}

pub fn ror(address_mode: u8, state: &mut State) {
    check_address_mode(address_mode, 0b000);
    let (operand, address, use_a_register) = get_shift_args(address_mode, state);
    let new_operand: u8 = (operand >> 1) | ((state.registers.get_c() as u8) << 7);
    state.registers.set_c((operand & 0x01) > 0);
    set_z_flag(new_operand, state);
    set_n_flag(new_operand, state);

    if use_a_register {
        state.registers.a = new_operand;
    } else {
        state.write_memory(address, new_operand);
    }
}

pub fn stx(address_mode: u8, state: &mut State) {
    check_address_mode(address_mode, 0b000);
    check_address_mode(address_mode, 0b111);
    let address: u16 = get_group_two_three_address(address_mode, state.registers.y, state);
    state.write_memory(address, state.registers.x);
}

pub fn inc(address_mode: u8, state: &mut State) {
    check_address_mode(address_mode, 0b000);
    let address: u16 = get_group_two_three_address(address_mode, state.registers.x, state);
    let (value, _) = state.read_memory(address).overflowing_add(1);
    state.write_memory(address, value);
    set_z_flag(value, state);
    set_n_flag(value, state);
}

pub fn dec(address_mode: u8, state: &mut State) {
    check_address_mode(address_mode, 0b000);
    let address: u16 = get_group_two_three_address(address_mode, state.registers.x, state);
    let (value, _) = state.read_memory(address).overflowing_sub(1);
    state.write_memory(address, value);
    set_z_flag(value, state);
    set_n_flag(value, state);
}
