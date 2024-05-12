use super::*;
use super::super::instructions::*;

#[test]
fn test_bit() {
    let mut state: State = State::new();
    // Absolute Zero Flag: BIT 0x045B = 0xCC & 0x33 = Z
    state.registers.pc = 0x300;
    state.registers.a = 0xCC;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    bit(0b011, &mut state);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute Overflow Flag: BIT 0x045B = 0x33 & 0x59 = V
    state.registers.pc = 0x300;
    state.registers.a = 0x33;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x59);
    bit(0b011, &mut state);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute Negative Flag: BIT 0x045B = 0x33 & 0x99 = N
    state.registers.pc = 0x300;
    state.registers.a = 0x33;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x99);
    bit(0b011, &mut state);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero Zero Flag: BIT 0x08 = 0xCC & 0x33 = Z
    state.registers.pc = 0x300;
    state.registers.a = 0xCC;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x33);
    bit(0b001, &mut state);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero Overflow Flag: BIT 0x08 = 0x33 & 0x59 = V
    state.registers.pc = 0x300;
    state.registers.a = 0x33;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x59);
    bit(0b001, &mut state);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero Negative Flag: BIT 0x08 = 0x33 & 0x99 = N
    state.registers.pc = 0x300;
    state.registers.a = 0x33;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x99);
    bit(0b001, &mut state);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
}

#[test]
fn test_jmp() {
    let mut state: State = State::new();
    // Absolute: JMP 0x045B
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    jmp_abs(0b011, &mut state);
    assert!(state.registers.pc == 0x045B);
    // Indirect: JMP (0x045B) = JMP 0x1234
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x34);
    state.write_memory(0x045C, 0x12);
    jmp(0b011, &mut state);
    assert!(state.registers.pc == 0x1234);
    // Page cross bug: JMP (0x04FF) = JMP
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0xFF);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x0400, 0x56);
    state.write_memory(0x04FF, 0x34);
    state.write_memory(0x0500, 0x12);
    jmp(0b011, &mut state);
    assert!(state.registers.pc == 0x5634);
}

#[test]
fn test_sty() {
    let mut state: State = State::new();
    // Absolute: STY $045B = 0x33
    state.registers.pc = 0x300;
    state.registers.y = 0x33;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    sty(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x33);
    clear_registers(&mut state);
    // Zero: STY $08 = 0x11
    state.registers.pc = 0x300;
    state.registers.y = 0x11;
    state.write_memory(0x300, 0x08);
    sty(0b001, &mut state);
    assert!(state.read_memory(0x08) == 0x11);
    clear_registers(&mut state);
    // Zero,Y: STY $(08 +2) = 0x34
    state.registers.pc = 0x300;
    state.registers.y = 0x34;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    sty(0b101, &mut state);
    assert!(state.read_memory(0x0A) == 0x34);
    clear_registers(&mut state);
}

#[test]
fn test_ldy() {
    let mut state: State = State::new();
    // Immediate no flags: LDY #0x6C
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x6C);
    ldy(0b000, &mut state);
    assert!(state.registers.y == 0x6C);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Immediate Negative flag: LDY #0xF9
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0xF9);
    ldy(0b000, &mut state);
    assert!(state.registers.y == 0xF9);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Immediate Zero flag: LDY #0x00
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x00);
    ldy(0b000, &mut state);
    assert!(state.registers.y == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute: LDY $045B = 0x33
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    ldy(0b011, &mut state);
    assert!(state.registers.y == 0x33);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,Y: LDY $045B (+2)= 0x44
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x44);
    ldy(0b111, &mut state);
    assert!(state.registers.y == 0x44);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero: LDY $08 = 0x11
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x11);
    ldy(0b001, &mut state);
    assert!(state.registers.y == 0x11);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero,X: LDY $(08 +2) = 0x34
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0x34);
    ldy(0b101, &mut state);
    assert!(state.registers.y == 0x34);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero,X Wrap: LDY $(FF +2) = $(01) = 0x34
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0xFF);
    state.write_memory(0x01, 0x34);
    ldy(0b101, &mut state);
    assert!(state.registers.y == 0x34);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_cpy() {
    let mut state: State = State::new();
    // Immediate: 01 ? FF = ()
    state.registers.pc = 0x300;
    state.registers.y = 0x01;
    state.write_memory(0x300, 0xFF);
    cpy(0b000, &mut state);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Immediate: 7F ? 80 = N
    state.registers.pc = 0x300;
    state.registers.y = 0x7F;
    state.write_memory(0x300, 0x80);
    cpy(0b000, &mut state);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Immediate: AA ? 99 = C
    state.registers.pc = 0x300;
    state.registers.y = 0xAA;
    state.write_memory(0x300, 0x99);
    cpy(0b000, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Immediate: AA ? AA = Z,C
    state.registers.pc = 0x300;
    state.registers.y = 0xAA;
    state.write_memory(0x300, 0xAA);
    cpy(0b000, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute: CPY $045B = 0x33 >
    state.registers.pc = 0x300;
    state.registers.y = 0xAA;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    cpy(0b011, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero: CPY $08 = 0xAA =
    state.registers.pc = 0x300;
    state.registers.y = 0xAA;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0xAA);
    cpy(0b001, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_cpx() {
    let mut state: State = State::new();
    // Immediate: 01 ? FF = ()
    state.registers.pc = 0x300;
    state.registers.x = 0x01;
    state.write_memory(0x300, 0xFF);
    cpx(0b000, &mut state);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Immediate: 7F ? 80 = N
    state.registers.pc = 0x300;
    state.registers.x = 0x7F;
    state.write_memory(0x300, 0x80);
    cpx(0b000, &mut state);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Immediate: AA ? 99 = C
    state.registers.pc = 0x300;
    state.registers.x = 0xAA;
    state.write_memory(0x300, 0x99);
    cpx(0b000, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Immediate: AA ? AA = Z,C
    state.registers.pc = 0x300;
    state.registers.x = 0xAA;
    state.write_memory(0x300, 0xAA);
    cpx(0b000, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute: CPX $045B = 0x33 >
    state.registers.pc = 0x300;
    state.registers.x = 0xAA;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    cpx(0b011, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero: CPX $08 = 0xAA =
    state.registers.pc = 0x300;
    state.registers.x = 0xAA;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0xAA);
    cpx(0b001, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}
