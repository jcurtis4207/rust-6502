use crate::registers::*;
use crate::state::State;

fn set_z_flag(operand: u8, state: &mut State) {
    state.registers.set_z(operand == 0);
}

fn set_n_flag(operand: u8, state: &mut State) {
    state.registers.set_n((operand & NEGATIVE_BIT) > 0);
}

fn compare(m: u8, n: u8, state: &mut State) {
    let result: u8 = m.wrapping_sub(n);
    state.registers.set_c(m >= n);
    state.registers.set_z(m == n);
    set_n_flag(result, state);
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
        _ => panic!("Invalid group 1 addressing mode: {address_mode:b}"),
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
    compare(state.registers.a, operand, state);
}

fn execute_adc(operand: u8, state: &mut State) {
    let input: u8 = state.registers.a;
    let sum: u16 = input as u16 + operand as u16 + state.registers.get_c() as u16;
    state.registers.a = sum as u8;
    state.registers.set_c(sum > 0xFF);
    set_z_flag(state.registers.a, state);
    set_n_flag(state.registers.a, state);
    state
        .registers
        .set_v(((input as u16 ^ sum) & (operand as u16 ^ sum) & 0x80) != 0);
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
        _ => panic!("Invalid addressing mode for STA: {address_mode:b}"),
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
        _ => panic!("Invalid group 2/3 addressing mode: {address_mode:b}"),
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
        _ => panic!("Invalid group 2/3 addressing mode: {address_mode:b}"),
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
    let value: u8 = state.read_memory(address).wrapping_add(1);
    state.write_memory(address, value);
    set_z_flag(value, state);
    set_n_flag(value, state);
}

pub fn dec(address_mode: u8, state: &mut State) {
    check_address_mode(address_mode, 0b000);
    let address: u16 = get_group_two_three_address(address_mode, state.registers.x, state);
    let value: u8 = state.read_memory(address).wrapping_sub(1);
    state.write_memory(address, value);
    set_z_flag(value, state);
    set_n_flag(value, state);
}

/* Group Three */
pub fn bit(address_mode: u8, state: &mut State) {
    let operand: u8 = match address_mode {
        0b001 => state.get_zero_page_value(),
        0b011 => state.get_absolute_value(),
        _ => panic!("Invalid address mode for BIT: {address_mode:b}"),
    };
    let result: u8 = state.registers.a & operand;
    set_z_flag(result, state);
    set_n_flag(operand, state);
    state.registers.set_v((operand & OVERFLOW_BIT) > 0);
}

fn execute_jump(indirect: bool, state: &mut State) {
    if indirect {
        let address: u16 = state.get_absolute_address();
        if address % 0x100 == 0xFF {
            let address_hi: u16 = address & 0xFF00;
            state.registers.pc = state
                .get_word_from_bytes(state.read_memory(address), state.read_memory(address_hi));
        } else {
            state.registers.pc = state.read_memory_word(address);
        }
    } else {
        state.registers.pc = state.get_absolute_address();
    }
}

pub fn jmp(address_mode: u8, state: &mut State) {
    if address_mode != 0b011 {
        panic!("Invalid address mode for JMP: {address_mode:b}");
    }
    execute_jump(true, state);
}

pub fn jmp_abs(address_mode: u8, state: &mut State) {
    if address_mode != 0b011 {
        panic!("Invalid address mode for JMP: {address_mode:b}");
    }
    execute_jump(false, state);
}

pub fn sty(address_mode: u8, state: &mut State) {
    check_address_mode(address_mode, 0b000);
    check_address_mode(address_mode, 0b111);
    let address: u16 = get_group_two_three_address(address_mode, state.registers.x, state);
    state.write_memory(address, state.registers.y);
}

pub fn ldy(address_mode: u8, state: &mut State) {
    check_address_mode(address_mode, 0b010);
    state.registers.y = get_group_two_three_operand(address_mode, state.registers.x, state);
    set_z_flag(state.registers.y, state);
    set_n_flag(state.registers.y, state);
}

pub fn cpy(address_mode: u8, state: &mut State) {
    if address_mode != 0b000 && address_mode != 0b001 && address_mode != 0b011 {
        panic!("Invalid address mode for CPY: {address_mode:b}");
    }
    let operand: u8 = get_group_two_three_operand(address_mode, 0, state);
    compare(state.registers.y, operand, state);
}

pub fn cpx(address_mode: u8, state: &mut State) {
    if address_mode != 0b000 && address_mode != 0b001 && address_mode != 0b011 {
        panic!("Invalid address mode for CPX: {address_mode:b}");
    }
    let operand: u8 = get_group_two_three_operand(address_mode, 0, state);
    compare(state.registers.x, operand, state);
}

/* Stack */
pub fn pha(state: &mut State) {
    state.push_byte_to_stack(state.registers.a);
}

pub fn pla(state: &mut State) {
    state.registers.a = state.pop_byte_from_stack();
    set_z_flag(state.registers.a, state);
    set_n_flag(state.registers.a, state);
}

pub fn php(state: &mut State) {
    // B & unused are set in memory
    state.push_byte_to_stack(state.registers.flags | UNUSED_BIT | BREAK_BIT);
}

pub fn plp(state: &mut State) {
    state.registers.flags = state.pop_byte_from_stack();
    state.registers.set_b(false);
    state.registers.set_unused(false);
}

/* Flags */
pub fn clc(state: &mut State) {
    state.registers.set_c(false);
}

pub fn sec(state: &mut State) {
    state.registers.set_c(true);
}

pub fn cli(state: &mut State) {
    state.registers.set_i(false);
}

pub fn sei(state: &mut State) {
    state.registers.set_i(true);
}

pub fn clv(state: &mut State) {
    state.registers.set_v(false);
}

pub fn cld(state: &mut State) {
    state.registers.set_d(false);
}

pub fn sed(state: &mut State) {
    state.registers.set_d(true);
}

/* Branching */
fn branch(flag: bool, set: bool, state: &mut State) {
    let offset: i8 = state.fetch_instruction() as i8;
    if flag == set {
        state.registers.pc = state.registers.pc.wrapping_add_signed(offset as i16);
    }
}

pub fn beq(state: &mut State) {
    branch(state.registers.get_z(), true, state);
}

pub fn bne(state: &mut State) {
    branch(state.registers.get_z(), false, state);
}

pub fn bcs(state: &mut State) {
    branch(state.registers.get_c(), true, state);
}

pub fn bcc(state: &mut State) {
    branch(state.registers.get_c(), false, state);
}

pub fn bvs(state: &mut State) {
    branch(state.registers.get_v(), true, state);
}

pub fn bvc(state: &mut State) {
    branch(state.registers.get_v(), false, state);
}

pub fn bmi(state: &mut State) {
    branch(state.registers.get_n(), true, state);
}

pub fn bpl(state: &mut State) {
    branch(state.registers.get_n(), false, state);
}

/* Subroutines */
pub fn jsr(state: &mut State) {
    let address: u16 = state.get_absolute_address();
    // pc-1 is pushed onto the stack
    state.registers.pc -= 1;
    state.push_pc_to_stack();
    state.registers.pc = address;
}

pub fn rts(state: &mut State) {
    // pc-1 was pushed, so popped pc must be incremented
    state.pop_pc_from_stack();
    state.registers.pc += 1;
}

pub fn brk(state: &mut State) {
    // https://www.c64-wiki.com/wiki/BRK
    // PC+1 is pushed onto the stack
    state.registers.pc += 1;
    state.push_pc_to_stack();
    // B and Unused are set in memory
    state.push_byte_to_stack(state.registers.flags | UNUSED_BIT | BREAK_BIT);
    state.registers.set_b(true);
    state.registers.set_i(true);
    state.registers.pc = state.read_memory_word(0xFFFE);
}

pub fn rti(state: &mut State) {
    state.registers.flags = state.pop_byte_from_stack();
    state.registers.set_b(false);
    state.registers.set_unused(false);
    state.pop_pc_from_stack();
}

/* Other */
pub fn inx(state: &mut State) {
    state.registers.x = state.registers.x.wrapping_add(1);
    set_z_flag(state.registers.x, state);
    set_n_flag(state.registers.x, state);
}

pub fn iny(state: &mut State) {
    state.registers.y = state.registers.y.wrapping_add(1);
    set_z_flag(state.registers.y, state);
    set_n_flag(state.registers.y, state);
}

pub fn dex(state: &mut State) {
    state.registers.x = state.registers.x.wrapping_sub(1);
    set_z_flag(state.registers.x, state);
    set_n_flag(state.registers.x, state);
}

pub fn dey(state: &mut State) {
    state.registers.y = state.registers.y.wrapping_sub(1);
    set_z_flag(state.registers.y, state);
    set_n_flag(state.registers.y, state);
}

pub fn tax(state: &mut State) {
    state.registers.x = state.registers.a;
    set_z_flag(state.registers.x, state);
    set_n_flag(state.registers.x, state);
}

pub fn tay(state: &mut State) {
    state.registers.y = state.registers.a;
    set_z_flag(state.registers.y, state);
    set_n_flag(state.registers.y, state);
}

pub fn tsx(state: &mut State) {
    state.registers.x = state.registers.sp;
    set_z_flag(state.registers.x, state);
    set_n_flag(state.registers.x, state);
}

pub fn txa(state: &mut State) {
    state.registers.a = state.registers.x;
    set_z_flag(state.registers.a, state);
    set_n_flag(state.registers.a, state);
}

pub fn txs(state: &mut State) {
    state.registers.sp = state.registers.x;
}

pub fn tya(state: &mut State) {
    state.registers.a = state.registers.y;
    set_z_flag(state.registers.a, state);
    set_n_flag(state.registers.a, state);
}

pub fn nop() {
    return;
}
