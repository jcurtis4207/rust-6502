use super::super::*;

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
