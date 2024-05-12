use super::super::*;
use super::super::instructions::*;

fn clear_registers(state: &mut State) {
    state.registers.a = 0;
    state.registers.x = 0;
    state.registers.y = 0;
    state.registers.sp = 0;
    state.registers.pc = 0;
    state.registers.flags = 0;
}

#[test]
fn test_lda() {
    let mut state: State = State::new();
    // Immediate no flags: LDA #0x6C
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x6C);
    lda(0b010, &mut state);
    assert_eq!(state.registers.a,  0x6C);
    assert_eq!(state.registers.get_z(), false);
    assert_eq!(state.registers.get_n(), false);
    clear_registers(&mut state);
    // Immediate Negative flag: LDA #0xF9
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0xF9);
    lda(0b010, &mut state);
    assert_eq!(state.registers.a,  0xF9);
    assert_eq!(state.registers.get_z(), false);
    assert_eq!(state.registers.get_n(), true);
    clear_registers(&mut state);
    // Immediate Zero flag: LDA #0x00
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x00);
    lda(0b010, &mut state);
    assert_eq!(state.registers.a,  0x00);
    assert_eq!(state.registers.get_z(), true);
    assert_eq!(state.registers.get_n(), false);
    clear_registers(&mut state);
    // Absolute: LDA $045B = 0x33
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    lda(0b011, &mut state);
    assert_eq!(state.registers.a, 0x33);
    assert_eq!(state.registers.get_z(), false);
    assert_eq!(state.registers.get_n(), false);
    clear_registers(&mut state);
    // Absolute,X: LDA $045B (+2)= 0x44
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x44);
    lda(0b111, &mut state);
    assert_eq!(state.registers.a, 0x44);
    assert_eq!(state.registers.get_z(), false);
    assert_eq!(state.registers.get_n(), false);
    clear_registers(&mut state);
    // Absolute,Y: LDA $045B (+1)= 0x55
    state.registers.pc = 0x300;
    state.registers.y = 0x01;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045C, 0x55);
    lda(0b110, &mut state);
    assert_eq!(state.registers.a, 0x55);
    assert_eq!(state.registers.get_z(), false);
    assert_eq!(state.registers.get_n(), false);
    clear_registers(&mut state);
    // Zero: LDA $08 = 0x11
    state.registers.pc = 0x300;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x11);
    lda(0b001, &mut state);
    assert_eq!(state.registers.a, 0x11);
    assert_eq!(state.registers.get_z(), false);
    assert_eq!(state.registers.get_n(), false);
    clear_registers(&mut state);
    // Zero,X: LDA $(08 +2) = 0x34
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0x34);
    lda(0b101, &mut state);
    assert_eq!(state.registers.a, 0x34);
    assert_eq!(state.registers.get_z(), false);
    assert_eq!(state.registers.get_n(), false);
    clear_registers(&mut state);
    // Zero,X Wrap: LDA $(FF +2) = $(0x01) = 0x34
    state.registers.pc = 0x300;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0xFF);
    state.write_memory(0x01, 0x34);
    lda(0b101, &mut state);
    assert_eq!(state.registers.a, 0x34);
    assert_eq!(state.registers.get_z(), false);
    assert_eq!(state.registers.get_n(), false);
    clear_registers(&mut state);
    // (Zero,X): LDA ($20,4) = LDA $2047 = 0x77
    state.registers.pc = 0x300;
    state.registers.x = 0x04;
    state.write_memory(0x300, 0x20);
    state.write_memory(0x24, 0x74);
    state.write_memory(0x25, 0x20);
    state.write_memory(0x2074, 0x77);
    lda(0b000, &mut state);
    assert_eq!(state.registers.a, 0x77);
    assert_eq!(state.registers.get_z(), false);
    assert_eq!(state.registers.get_n(), false);
    clear_registers(&mut state);
    // (Zero),Y: LDA ($86),10 = LDA $4028+10 = 0x71
    state.registers.pc = 0x300;
    state.registers.y = 0x10;
    state.write_memory(0x300, 0x86);
    state.write_memory(0x86, 0x28);
    state.write_memory(0x87, 0x40);
    state.write_memory(0x4038, 0x71);
    lda(0b100, &mut state);
    assert_eq!(state.registers.a, 0x71);
    assert_eq!(state.registers.get_z(), false);
    assert_eq!(state.registers.get_n(), false);
}

#[test]
fn test_ora() {
    let mut state: State = State::new();
    // Immediate no flags: ORA #0x6C = 0x6C | 1 = 0x6D
    state.registers.pc = 0x300;
    state.registers.a = 0x01;
    state.write_memory(0x300, 0x6C);
    ora(0b010, &mut state);
    assert!(state.registers.a == 0x6D);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Immediate Negative flag: ORA #0xF9 = 0xF9 | 2 = 0xFB
    state.registers.pc = 0x300;
    state.registers.a = 0x02;
    state.write_memory(0x300, 0xF9);
    ora(0b010, &mut state);
    assert!(state.registers.a == 0xFB);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Immediate Zero flag: ORA #0x00 = 0x00 | 0 = 0x00
    state.registers.pc = 0x300;
    state.registers.a = 0x00;
    state.write_memory(0x300, 0x00);
    ora(0b010, &mut state);
    assert!(state.registers.a == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute: ORA $045B = 0x33 | 4 = 0x37
    state.registers.pc = 0x300;
    state.registers.a = 0x04;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    ora(0b011, &mut state);
    assert!(state.registers.a == 0x37);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,X: ORA $045B (+2)= 0x44 | 1 = 0x45
    state.registers.pc = 0x300;
    state.registers.a = 0x01;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x44);
    ora(0b111, &mut state);
    assert!(state.registers.a == 0x45);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,Y: ORA $045B (+1)= 0x55 | 2 = 0x57
    state.registers.pc = 0x300;
    state.registers.a = 0x02;
    state.registers.y = 0x01;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045C, 0x55);
    ora(0b110, &mut state);
    assert!(state.registers.a == 0x57);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero: ORA $08 = 0x11 | 2 = 0x13
    state.registers.pc = 0x300;
    state.registers.a = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x11);
    ora(0b001, &mut state);
    assert!(state.registers.a == 0x13);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero,X: ORA $(08 +2) = 0x34 | 1 = 0x35
    state.registers.pc = 0x300;
    state.registers.a = 0x01;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0x34);
    ora(0b101, &mut state);
    assert!(state.registers.a == 0x35);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // (Zero,X): ORA ($20,4) = ORA $2047 = 0x44 | 1 = 0x45
    state.registers.pc = 0x300;
    state.registers.a = 0x01;
    state.registers.x = 0x04;
    state.write_memory(0x300, 0x20);
    state.write_memory(0x24, 0x74);
    state.write_memory(0x25, 0x20);
    state.write_memory(0x2074, 0x44);
    ora(0b000, &mut state);
    assert!(state.registers.a == 0x45);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // (Zero),Y: ORA ($86),10 = ORA $4028+10 = 0x71 | 2 = 0x73
    state.registers.pc = 0x300;
    state.registers.a = 0x02;
    state.registers.y = 0x10;
    state.write_memory(0x300, 0x86);
    state.write_memory(0x86, 0x28);
    state.write_memory(0x87, 0x40);
    state.write_memory(0x4038, 0x71);
    ora(0b100, &mut state);
    assert!(state.registers.a == 0x73);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_sta() {
    let mut state: State = State::new();
    // Absolute: STA $045B = 0x33
    state.registers.pc = 0x300;
    state.registers.a = 0x33;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    sta(0b011, &mut state);
    assert!(state.read_memory(0x045B) == 0x33);
    clear_registers(&mut state);
    // Absolute,X: STA $045B (+2)= 0x44
    state.registers.pc = 0x300;
    state.registers.a = 0x44;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    sta(0b111, &mut state);
    assert!(state.read_memory(0x045D) == 0x44);
    clear_registers(&mut state);
    // Absolute,Y: STA $045B (+1)= 0x55
    state.registers.pc = 0x300;
    state.registers.a = 0x55;
    state.registers.y = 0x01;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    sta(0b110, &mut state);
    assert!(state.read_memory(0x045C) == 0x55);
    clear_registers(&mut state);
    // Zero: STA $08 = 0x11
    state.registers.pc = 0x300;
    state.registers.a = 0x11;
    state.write_memory(0x300, 0x08);
    sta(0b001, &mut state);
    assert!(state.read_memory(0x08) == 0x11);
    clear_registers(&mut state);
    // Zero,X: STA $(08 +2) = 0x34
    state.registers.pc = 0x300;
    state.registers.a = 0x34;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    sta(0b101, &mut state);
    assert!(state.read_memory(0x0A) == 0x34);
    clear_registers(&mut state);
    // (Zero,X): STA ($20,4) = STA $2047 = 0x77
    state.registers.pc = 0x300;
    state.registers.a = 0x77;
    state.registers.x = 0x04;
    state.write_memory(0x300, 0x20);
    state.write_memory(0x24, 0x74);
    state.write_memory(0x25, 0x20);
    sta(0b000, &mut state);
    assert!(state.read_memory(0x2074) == 0x77);
    clear_registers(&mut state);
    // (Zero),Y: STA ($86),10 = STA $4028+10 = 0x71
    state.registers.pc = 0x300;
    state.registers.a = 0x71;
    state.registers.y = 0x10;
    state.write_memory(0x300, 0x86);
    state.write_memory(0x86, 0x28);
    state.write_memory(0x87, 0x40);
    sta(0b100, &mut state);
    assert!(state.read_memory(0x4038) == 0x71);
    clear_registers(&mut state);
}

#[test]
fn test_and() {
    let mut state: State = State::new();
    // Immediate no flags: AND #0x6C = 0x6C & 0xAA = 0x28
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0x6C);
    and(0b010, &mut state);
    assert!(state.registers.a == 0x28);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Immediate Negative flag: AND #0xF9 = 0xF9 & 0xAA = 0xA8
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0xF9);
    and(0b010, &mut state);
    assert!(state.registers.a == 0xA8);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Immediate Zero flag: AND #0x00 = 0x00 & 0xAA = 0x00
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0x00);
    and(0b010, &mut state);
    assert!(state.registers.a == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute: AND $045B = 0x33 & 0xAA = 0x22
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    and(0b011, &mut state);
    assert!(state.registers.a == 0x22);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,X: AND $045B (+2)= 0x6E & 0xAA= 0x2A
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x6E);
    and(0b111, &mut state);
    assert!(state.registers.a == 0x2A);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,Y: AND $045B (+1)= 0x7C & 0xAA = 0x28
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.y = 0x01;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045C, 0x7C);
    and(0b110, &mut state);
    assert!(state.registers.a == 0x28);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero: AND $08 = 0x63 & 0xAA = 0x22
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x63);
    and(0b001, &mut state);
    assert!(state.registers.a == 0x22);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero,X: AND $(08 +2) = 0x34 & 0xAA = 0x20
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0x34);
    and(0b101, &mut state);
    assert!(state.registers.a == 0x20);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // (Zero,X): AND ($20,4) = AND $2047 = 0x66 & 0xAA = 0x22
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.x = 0x04;
    state.write_memory(0x300, 0x20);
    state.write_memory(0x24, 0x74);
    state.write_memory(0x25, 0x20);
    state.write_memory(0x2074, 0x66);
    and(0b000, &mut state);
    assert!(state.registers.a == 0x22);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // (Zero),Y: AND ($86),10 = AND $4028+10 = 0x73 & 0xAA = 0x22
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.y = 0x10;
    state.write_memory(0x300, 0x86);
    state.write_memory(0x86, 0x28);
    state.write_memory(0x87, 0x40);
    state.write_memory(0x4038, 0x73);
    and(0b100, &mut state);
    assert!(state.registers.a == 0x22);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_eor() {
    let mut state: State = State::new();
    // Immediate no flags: EOR #0xEC = 0xEC ^ 0xAA = 0x46
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0xEC);
    eor(0b010, &mut state);
    assert!(state.registers.a == 0x46);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Immediate Negative flag: EOR #0x79 = 0x79 ^ 0xAA = 0xD3
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0x79);
    eor(0b010, &mut state);
    assert!(state.registers.a == 0xD3);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Immediate Zero flag: EOR #0xAA = 0xAA ^ 0xAA = 0x00
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0xAA);
    eor(0b010, &mut state);
    assert!(state.registers.a == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute: EOR $045B = 0x33 ^ 0xAA = 0x99
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    eor(0b011, &mut state);
    assert!(state.registers.a == 0x99);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Absolute,X: EOR $045B (+2)= 0x6E ^ 0xAA= 0xC4
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x6E);
    eor(0b111, &mut state);
    assert!(state.registers.a == 0xC4);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Absolute,Y: EOR $045B (+1)= 0x7C ^ 0xAA = 0xD6
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.y = 0x01;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045C, 0x7C);
    eor(0b110, &mut state);
    assert!(state.registers.a == 0xD6);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero: EOR $08 = 0x63 ^ 0xAA = 0xC9
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x63);
    eor(0b001, &mut state);
    assert!(state.registers.a == 0xC9);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero,X: EOR $(08 +2) = 0x34 ^ 0xAA = 0x9E
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0x34);
    eor(0b101, &mut state);
    assert!(state.registers.a == 0x9E);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // (Zero,X): EOR ($20,4) = EOR $2047 = 0x66 ^ 0xAA = 0xCC
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.x = 0x04;
    state.write_memory(0x300, 0x20);
    state.write_memory(0x24, 0x74);
    state.write_memory(0x25, 0x20);
    state.write_memory(0x2074, 0x66);
    eor(0b000, &mut state);
    assert!(state.registers.a == 0xCC);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // (Zero),Y: EOR ($86),10 = EOR $4028+10 = 0x73 ^ 0xAA = 0xD9
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.y = 0x10;
    state.write_memory(0x300, 0x86);
    state.write_memory(0x86, 0x28);
    state.write_memory(0x87, 0x40);
    state.write_memory(0x4038, 0x73);
    eor(0b100, &mut state);
    assert!(state.registers.a == 0xD9);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
}

#[test]
fn test_cmp() {
    let mut state: State = State::new();
    // Immediate: 01 ? FF = ()
    state.registers.pc = 0x300;
    state.registers.a = 0x01;
    state.write_memory(0x300, 0xFF);
    cmp(0b010, &mut state);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Immediate: 7F ? 80 = N
    state.registers.pc = 0x300;
    state.registers.a = 0x7F;
    state.write_memory(0x300, 0x80);
    cmp(0b010, &mut state);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Immediate: AA ? 99 = C
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0x99);
    cmp(0b010, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Immediate: AA ? AA = Z,C
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0xAA);
    cmp(0b010, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute: CMP $045B = 0x33 >
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    cmp(0b011, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,X: CMP $045B (+2)= 0x6E >
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x6E);
    cmp(0b111, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,Y: CMP $045B (+1)= 0x7C >
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.y = 0x01;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045C, 0x7C);
    cmp(0b110, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero: CMP $08 = 0xAA =
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0xAA);
    cmp(0b001, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero,X: CMP $(08 +2) = 0xB4 <
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0xB4);
    cmp(0b101, &mut state);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // (Zero,X): CMP ($20,4) = CMP $2047 = 0x66 >
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.x = 0x04;
    state.write_memory(0x300, 0x20);
    state.write_memory(0x24, 0x74);
    state.write_memory(0x25, 0x20);
    state.write_memory(0x2074, 0x66);
    cmp(0b000, &mut state);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // (Zero),Y: CMP ($86),10 = CMP $4028+10 = 0xE3 <
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.y = 0x10;
    state.write_memory(0x300, 0x86);
    state.write_memory(0x86, 0x28);
    state.write_memory(0x87, 0x40);
    state.write_memory(0x4038, 0xE3);
    cmp(0b100, &mut state);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
}

fn immediate_adc(m: u8, n: u8, result: u8, overflow: bool, carry: bool, negative: bool, state: &mut State) {
    state.registers.pc = 0x300;
    state.registers.a = m;
    state.write_memory(0x300, n);
    adc(0b010, state);
    assert!(state.registers.a == result);
    assert!(state.registers.get_c() == carry);
    assert!(state.registers.get_v() == overflow);
    assert!(state.registers.get_n() == negative);
    clear_registers(state);
}

#[test]
fn test_adc() {
    let mut state: State = State::new();
    // Immediate 50=10=60
    immediate_adc(0x50, 0x10, 0x60, false, false, false, &mut state);
    // Immediate 50+50=A0, VN
    immediate_adc(0x50, 0x50, 0xA0, true, false, true, &mut state);
    // Immediate 50+90=E0, N
    immediate_adc(0x50, 0x90, 0xE0, false, false, true, &mut state);
    // Immediate 50+D0=20, C
    immediate_adc(0x50, 0xD0, 0x20, false, true, false, &mut state);
    // Immediate D0+10=E0, N
    immediate_adc(0xD0, 0x10, 0xE0, false, false, true, &mut state);
    // Immediate D0+50=20, C
    immediate_adc(0xD0, 0x50, 0x20, false, true, false, &mut state);
    // Immediate D0+90=60, CV
    immediate_adc(0xD0, 0x90, 0x60, true, true, false, &mut state);
    // Immediate D0+D0=A0, CN
    immediate_adc(0xD0, 0xD0, 0xA0, false, true, true, &mut state);
    // Immediate Zero flag: 0xFE + 0x01 + 1 = 0x00
    state.registers.pc = 0x300;
    state.registers.a = 0x01;
    state.registers.set_c(true);
    state.write_memory(0x300, 0xFE);
    adc(0b010, &mut state);
    assert!(state.registers.a == 0x00);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute: ADC $045B = 0x33 + 0xAA = 0xDD
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x33);
    adc(0b011, &mut state);
    assert!(state.registers.a == 0xDD);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Absolute,X: ADC $045B (+2)= 0x6E + 0xAA = 0x18, C
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x6E);
    adc(0b111, &mut state);
    assert!(state.registers.a == 0x18);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,Y: ADC $045B (+1)= 0x7C + 0xAA = 0x26, C
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.y = 0x01;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045C, 0x7C);
    adc(0b110, &mut state);
    assert!(state.registers.a == 0x26);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero: ADC $08 = 0x63 + 0xAA = 0x0D, C
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x63);
    adc(0b001, &mut state);
    assert!(state.registers.a == 0x0D);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero,X: ADC $(08 +2) = 0x34 + 0xAA = 0xDE
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0x34);
    adc(0b101, &mut state);
    assert!(state.registers.a == 0xDE);
    assert!(state.registers.get_c() == false);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // (Zero,X): ADC ($20,4) = ADC $2047 = 0x66 + 0xAA = 0x10, C
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.x = 0x04;
    state.write_memory(0x300, 0x20);
    state.write_memory(0x24, 0x74);
    state.write_memory(0x25, 0x20);
    state.write_memory(0x2074, 0x66);
    adc(0b000, &mut state);
    assert!(state.registers.a == 0x10);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // (Zero),Y: ADC ($86),10 = ADC $4028+10 = 0x73 + 0xAA = 0x1D, C
    state.registers.pc = 0x300;
    state.registers.a = 0xAA;
    state.registers.y = 0x10;
    state.write_memory(0x300, 0x86);
    state.write_memory(0x86, 0x28);
    state.write_memory(0x87, 0x40);
    state.write_memory(0x4038, 0x73);
    adc(0b100, &mut state);
    assert!(state.registers.a == 0x1D);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

fn immediate_sbc(m: u8, n: u8, result: u8, overflow: bool, carry: bool, negative: bool, state: &mut State) {
    state.registers.pc = 0x300;
    state.registers.a = m;
    state.registers.set_c(true);
    state.write_memory(0x300, n);
    sbc(0b010, state);
    assert!(state.registers.a == result);
    assert!(state.registers.get_c() == carry);
    assert!(state.registers.get_v() == overflow);
    assert!(state.registers.get_n() == negative);
    clear_registers(state);
}

#[test]
fn test_sbc() {
    let mut state: State = State::new();
    // Immediate 50-f0=60
    immediate_sbc(0x50, 0xF0, 0x60, false, false, false, &mut state);
    // Immediate 50-b0=a0, V
    immediate_sbc(0x50, 0xB0, 0xA0, true, false, true, &mut state);
    // Immediate 50-70=e0
    immediate_sbc(0x50, 0x70, 0xE0, false, false, true, &mut state);
    // Immediate 50-30=20, C
    immediate_sbc(0x50, 0x30, 0x20, false, true, false, &mut state);
    // Immediate d0-f0=e0
    immediate_sbc(0xD0, 0xF0, 0xE0, false, false, true, &mut state);
    // Immediate d0-b0=20, C
    immediate_sbc(0xD0, 0xB0, 0x20, false, true, false, &mut state);
    // Immediate d0-70=60, VC
    immediate_sbc(0xD0, 0x70, 0x60, true, true, false, &mut state);
    // Immediate d0-30=a0, C
    immediate_sbc(0xD0, 0x30, 0xA0, false, true, true, &mut state);
    // Immediate Zero flag: 0x02 - 0x01 - 1 = 0x00
    state.registers.pc = 0x300;
    state.registers.a = 0x02;
    state.registers.set_c(false);
    state.write_memory(0x300, 0x01);
    sbc(0b010, &mut state);
    assert!(state.registers.a == 0x00);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute: SBC $045B = 0x33 - 0x11 = 0x22
    state.registers.pc = 0x300;
    state.registers.a = 0x33;
    state.registers.set_c(true);
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045B, 0x11);
    sbc(0b011, &mut state);
    assert!(state.registers.a == 0x22);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,X: SBC $045B (+2)= 0x6E - 0x11 = 0x5D
    state.registers.pc = 0x300;
    state.registers.a = 0x6E;
    state.registers.set_c(true);
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045D, 0x11);
    sbc(0b111, &mut state);
    assert!(state.registers.a == 0x5D);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Absolute,Y: SBC $045B (+1)= 0x7C - 0x11 = 0x6B
    state.registers.pc = 0x300;
    state.registers.a = 0x7C;
    state.registers.set_c(true);
    state.registers.y = 0x01;
    state.write_memory(0x300, 0x5B);
    state.write_memory(0x301, 0x04);
    state.write_memory(0x045C, 0x11);
    sbc(0b110, &mut state);
    assert!(state.registers.a == 0x6B);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero: SBC $08 = 0x63 - 0x11 = 0x52
    state.registers.pc = 0x300;
    state.registers.a = 0x63;
    state.registers.set_c(true);
    state.write_memory(0x300, 0x08);
    state.write_memory(0x08, 0x11);
    sbc(0b001, &mut state);
    assert!(state.registers.a == 0x52);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Zero,X: SBC $(08 +2) = 0x34 - 0x11 = 0x23
    state.registers.pc = 0x300;
    state.registers.a = 0x34;
    state.registers.set_c(true);
    state.registers.x = 0x02;
    state.write_memory(0x300, 0x08);
    state.write_memory(0x0A, 0x11);
    sbc(0b101, &mut state);
    assert!(state.registers.a == 0x23);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // (Zero,X): SBC ($20,4) = SBC $2047 = 0x66 - 0x11 = 0x55
    state.registers.pc = 0x300;
    state.registers.a = 0x66;
    state.registers.set_c(true);
    state.registers.x = 0x04;
    state.write_memory(0x300, 0x20);
    state.write_memory(0x24, 0x74);
    state.write_memory(0x25, 0x20);
    state.write_memory(0x2074, 0x11);
    sbc(0b000, &mut state);
    assert!(state.registers.a == 0x55);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // (Zero),Y: SBC ($86),10 = SBC $4028+10 = 0x73 - 0x11 = 0x62
    state.registers.pc = 0x300;
    state.registers.a = 0x73;
    state.registers.set_c(true);
    state.registers.y = 0x10;
    state.write_memory(0x300, 0x86);
    state.write_memory(0x86, 0x28);
    state.write_memory(0x87, 0x40);
    state.write_memory(0x4038, 0x11);
    sbc(0b100, &mut state);
    assert!(state.registers.a == 0x62);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_v() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}
