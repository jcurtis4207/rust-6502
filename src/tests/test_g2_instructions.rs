use super::*;
use super::super::instructions::*;

#[test]
fn test_ldx() {
    let mut state: State = State::new();
    // Immediate no flags: LDX #0x6C
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x6C);
    ldx(0b000, &mut state);
    assert!(state.registers.x == 0x6C);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Immediate Negative flag: LDX #0xF9
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0xF9);
    ldx(0b000, &mut state);
    assert!(state.registers.x == 0xF9);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Immediate Zero flag: LDX #0x00
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x00);
    ldx(0b000, &mut state);
    assert!(state.registers.x == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute: LDX $045B = 0x33
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    ldx(0b011, &mut state);
    assert!(state.registers.x == 0x33);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,Y: LDX $045B (+2)= 0x44
    state.registers.pc = 0x300;
    state.registers.y = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x44);
    ldx(0b111, &mut state);
    assert!(state.registers.x == 0x44);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero: LDX $08 = 0x11
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x11);
    ldx(0b001, &mut state);
    assert!(state.registers.x == 0x11);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero,Y: LDX $(08 +2) = 0x34
    state.registers.pc = 0x300;
    state.registers.y = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0x34);
    ldx(0b101, &mut state);
    assert!(state.registers.x == 0x34);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero,Y Wrap: LDX $(FF +2) = $(01) = 0x34
    state.registers.pc = 0x300;
    state.registers.y = 0x02;
    state.write_memory(0x300, 0xFF);
    state.write_memory(0x01, 0x34);
    ldx(0b101, &mut state);
    assert!(state.registers.x == 0x34);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_asl() {
    let mut state: State = State::new();
    // Absolute: ASL $045B = 0x33 << 1 = 0x66
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    asl(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x66);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute Carry flag: ASL $045B = 0x88 << 1 = 0x10,C
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x88);
    asl(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x10);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute Zero Flag: ASL $045B = 0x80 << 1 = 0x00,Z,C
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x80);
    asl(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x00);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute Negative Flag: ASL $045B = 0x42 << 1 = 0x84,N
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x42);
    asl(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x84);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Accumulator: ASL A = 0x33 << 1 = 0x66
    state.registers.pc = 0x300;
    state.registers.a = 0x33;
    asl(0b010, &mut state);
    assert!(state.registers.a == 0x66);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,X: ASL $045B (+2)= 0x44 << 1 = 0x88,N
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x44);
    asl(0b111, &mut state);
    assert!(state.read_memory(0x045D) == 0x88);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero: ASL $08 = 0x11 << 1 = 0x22
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x11);
    asl(0b001, &mut state);
    assert!(state.read_memory(0x08) == 0x22);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero,X: ASL $(08 +2) = 0x34 << 1 = 0x68
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0x34);
    asl(0b101, &mut state);
    assert!(state.read_memory(0x0A) == 0x68);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_lsr() {
    let mut state: State = State::new();
    // Absolute: LSR $045B = 0x66 >> 1 = 0x33
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x66);
    lsr(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x33);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute Carry flag: LSR $045B = 0x99 >> 1 = 0x4C,C
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x99);
    lsr(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x4C);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute Zero Flag: LSR $045B = 0x01 >> 1 = 0x00,Z,C
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x01);
    lsr(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x00);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Accumulator: LSR A = 0x33 >> 1 = 0x19
    state.registers.pc = 0x300;
    state.registers.a = 0x33;
    lsr(0b010, &mut state);
    assert!(state.registers.a == 0x19);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,X: LSR $045B (+2)= 0x44 >> 1 = 0x22
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x44);
    lsr(0b111, &mut state);
    assert!(state.read_memory(0x045D) == 0x22);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero: LSR $08 = 0x78 >> 1 = 0x3C
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x78);
    lsr(0b001, &mut state);
    assert!(state.read_memory(0x08) == 0x3C);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero,X: LSR $(08 +2) = 0x34 >> 1 = 0x1A
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0x34);
    lsr(0b101, &mut state);
    assert!(state.read_memory(0x0A) == 0x1A);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_rol() {
    let mut state: State = State::new();
    // Absolute: ROL $045B = 0x33,1 << 1 = 0x67
    state.registers.pc = 0x300;
    state.registers.set_c(true);
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    rol(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x67);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute Carry flag: ROL $045B = 0x88 << 1 = 0x10,C
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x88);
    rol(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x10);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute Zero Flag: ROL $045B = 0x80 << 1 = 0x00,Z,C
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x80);
    rol(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x00);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute Negative Flag: ROL $045B = 0x42 << 1 = 0x84,N
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x42);
    rol(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x84);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Accumulator: ROL A = 0x33 << 1 = 0x66
    state.registers.pc = 0x300;
    state.registers.a = 0x33;
    rol(0b010, &mut state);
    assert!(state.registers.a == 0x66);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,X: ROL $045B (+2)= 0x44 << 1 = 0x88,N
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x44);
    rol(0b111, &mut state);
    assert!(state.read_memory(0x045D) == 0x88);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero: ROL $08 = 0x11,1 << 1 = 0x23
    state.registers.pc = 0x300;
    state.registers.set_c(true);
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x11);
    rol(0b001, &mut state);
    assert!(state.read_memory(0x08) == 0x23);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero,X: ROL $(08 +2) = 0x34 << 1 = 0x68
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0x34);
    rol(0b101, &mut state);
    assert!(state.read_memory(0x0A) == 0x68);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_ror() {
    let mut state: State = State::new();
    // Absolute: ROR $045B = 0x66 >> 1 = 0x33
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x66);
    ror(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x33);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute Carry flag: ROR $045B = 0x99 >> 1 = 0x4C,C
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x99);
    ror(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x4C);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute Negative Flag: ROR $405B = 1,0x66 >> 1 = 0xB3,N
    state.registers.pc = 0x300;
    state.registers.set_c(true);
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x66);
    ror(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0xB3);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Absolute Zero Flag: ROR $045B = 0x01 >> 1 = 0x00,Z,C
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x01);
    ror(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x00);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Accumulator: ROR A = 0x33 >> 1 = 0x19
    state.registers.pc = 0x300;
    state.registers.a = 0x33;
    ror(0b010, &mut state);
    assert!(state.registers.a == 0x19);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,X: ROR $045B (+2)= 0x44 >> 1 = 0x22
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x44);
    ror(0b111, &mut state);
    assert!(state.read_memory(0x045D) == 0x22);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero: ROR $08 = 0x78 >> 1 = 0x3C
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x78);
    ror(0b001, &mut state);
    assert!(state.read_memory(0x08) == 0x3C);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero,X: ROR $(08 +2) = 1,0x34 >> 1 = 0x9A
    state.registers.pc = 0x300;
    state.registers.set_c(true);
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0x34);
    ror(0b101, &mut state);
    assert!(state.read_memory(0x0A) == 0x9A);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
}

#[test]
fn test_stx() {
    let mut state: State = State::new();
    // Absolute: STX $045B = 0x33
    state.registers.pc = 0x300;
    state.registers.x = 0x33;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    stx(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x33);
    clear_registers(&mut state);
    // Zero: STX $08 = 0x11
    state.registers.pc = 0x300;
    state.registers.x = 0x11;
    state.write_memory(0x300, 0x08);
    stx(0b001, &mut state);
    assert!(state.read_memory(0x08) == 0x11);
    clear_registers(&mut state);
    // Zero,Y: STX $(08 +2) = 0x34
    state.registers.pc = 0x300;
    state.registers.x = 0x34;
    state.registers.y = 0x02;
    state.write_memory(0x300, 0x08);
    stx(0b101, &mut state);
    assert!(state.read_memory(0x0A) == 0x34);
    clear_registers(&mut state);
}

#[test]
fn test_inc() {
    let mut state: State = State::new();
    // Absolute: INC $045B = 0x33++
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    inc(0b011, &mut state);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    assert!(state.read_memory(0x045B) == 0x34);
    clear_registers(&mut state);
    // Absolute Zero flag: INC $045B = 0xFF++
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0xFF);
    state.write_memory(0x045C, 0x00);
    inc(0b011, &mut state);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    assert!(state.read_memory(0x045B) == 0x00);
    assert!(state.read_memory(0x045C) == 0x00);
    clear_registers(&mut state);
    // Absolute Negative flag: INC $045B = 0x7F++
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x7F);
    inc(0b011, &mut state);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    assert!(state.read_memory(0x045B) == 0x80);
    clear_registers(&mut state);
    // Absolute,X: INC $045B (+2)= 0x44++
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x44);
    inc(0b111, &mut state);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    assert!(state.read_memory(0x045D) == 0x45);
    clear_registers(&mut state);
    // Zero: INC $08 = 0x11++
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x11);
    inc(0b001, &mut state);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    assert!(state.read_memory(0x0008) == 0x12);
    clear_registers(&mut state);
    // Zero,X: INC $(08 +2) = 0x34++
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0x34);
    inc(0b101, &mut state);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    assert!(state.read_memory(0x000A) == 0x35);
    clear_registers(&mut state);
}

#[test]
fn test_dec() {
    let mut state: State = State::new();
    // Absolute: DEC $045B = 0x33--
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    dec(0b011, &mut state);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    assert!(state.read_memory(0x045B) == 0x32);
    clear_registers(&mut state);
    // Absolute Zero flag: DEC $045B = 0x01--
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x01);
    dec(0b011, &mut state);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    assert!(state.read_memory(0x045B) == 0x00);
    clear_registers(&mut state);
    // Absolute Negative flag: DEC $045B = 0x00--
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x00);
    dec(0b011, &mut state);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    assert!(state.read_memory(0x045B) == 0xFF);
    clear_registers(&mut state);
    // Absolute,X: DEC $045B (+2)= 0x44--
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x44);
    dec(0b111, &mut state);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    assert!(state.read_memory(0x045D) == 0x43);
    clear_registers(&mut state);
    // Zero: DEC $08 = 0x11--
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x11);
    dec(0b001, &mut state);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    assert!(state.read_memory(0x0008) == 0x10);
    clear_registers(&mut state);
    // Zero,X: DEC $(08 +2) = 0x34--
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0x34);
    dec(0b101, &mut state);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    assert!(state.read_memory(0x000A) == 0x33);
    clear_registers(&mut state);
}
