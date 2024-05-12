use super::super::*;

#[test]
fn test_read_memory() {
    let mut state: State = State::new();
    state.write_memory(0x100, 9);
    let a: u8 = state.read_memory(0x100);
    assert_eq!(a, 9);
}

#[test]
fn test_write_memory() {
    let mut state: State = State::new();
    state.write_memory(0x100, 12);
    assert_eq!(state.read_memory(0x100), 12);
}

#[test]
fn test_fetch_instruction() {
    let mut state: State = State::new();
    state.registers.pc = 0x100;
    state.write_memory(0x100, 9);
    let inst: u8 = state.fetch_instruction();
    assert_eq!(inst, 9);
    assert_eq!(state.registers.pc, 0x101);
}

#[test]
fn test_push_stack() {
    let mut state: State = State::new();
    state.registers.sp = 0xFF;
    state.push_byte_to_stack(12);
    assert_eq!(state.registers.sp, 0xFE);
    assert_eq!(state.read_memory(0x1FF), 12);
}

#[test]
fn test_pop_stack() {
    let mut state: State = State::new();
    state.registers.sp = 0xFE;
    state.write_memory(0x1FF, 13);
    let popped: u8 = state.pop_byte_from_stack();
    assert_eq!(state.registers.sp, 0xFF);
    assert_eq!(popped, 13);
}

#[test]
fn test_push_pc() {
    let mut state: State = State::new();
    state.registers.sp = 0xFF;
    state.registers.pc = 0x1234;
    state.push_pc_to_stack();
    assert_eq!(state.read_memory(0x1FF), 0x12);
    assert_eq!(state.read_memory(0x1FE), 0x34);
}

#[test]
fn test_pop_pc() {
    let mut state: State = State::new();
    state.registers.sp = 0xFD;
    state.write_memory(0x1FF, 0x12);
    state.write_memory(0x1FE, 0x34);
    state.pop_pc_from_stack();
    assert_eq!(state.registers.pc, 0x1234);
}

#[test]
fn test_flags() {
    let mut state: State = State::new();
    state.registers.flags = 0b10101010;
    assert_eq!(state.registers.get_c(), false);
    assert_eq!(state.registers.get_z(), true);
    assert_eq!(state.registers.get_i(), false);
    assert_eq!(state.registers.get_d(), true);
    assert_eq!(state.registers.get_b(), false);
    assert_eq!(state.registers.get_v(), false);
    assert_eq!(state.registers.get_n(), true);
    state.registers.set_c(true);
    state.registers.set_z(false);
    state.registers.set_i(true);
    state.registers.set_d(false);
    state.registers.set_b(true);
    state.registers.set_v(true);
    state.registers.set_n(false);
    assert_eq!(state.registers.get_c(), true);
    assert_eq!(state.registers.get_z(), false);
    assert_eq!(state.registers.get_i(), true);
    assert_eq!(state.registers.get_d(), false);
    assert_eq!(state.registers.get_b(), true);
    assert_eq!(state.registers.get_v(), true);
    assert_eq!(state.registers.get_n(), false);
}
