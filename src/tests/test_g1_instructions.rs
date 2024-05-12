use super::super::*;
const TEST_RAM: usize = 0x8000;

fn clear_registers(registers: &mut Registers) {
    registers.a = 0;
    registers.x = 0;
    registers.y = 0;
    registers.sp = 0;
    registers.pc = 0;
    registers.flags = 0;
}

#[test]
fn test_lda() {
    let mut ram: [u8; TEST_RAM] = [0; TEST_RAM];
    let mut registers: Registers = Registers{ a: 0, x: 0, y: 0, sp: 0, pc: 0, flags: 0 };
    // Immediate no flags: LDA #0x6C
    registers.pc = 0x300;
    write_memory(0x300, 0x6C, &mut ram);
    lda(0b010, &mut registers, &mut ram);
    assert_eq!(registers.a,  0x6C);
    assert_eq!(registers.get_z(), false);
    assert_eq!(registers.get_n(), false);
    clear_registers(&mut registers);
    // Immediate Negative flag: LDA #0xF9
    registers.pc = 0x300;
    write_memory(0x300, 0xF9, &mut ram);
    lda(0b010, &mut registers, &mut ram);
    assert_eq!(registers.a,  0xF9);
    assert_eq!(registers.get_z(), false);
    assert_eq!(registers.get_n(), true);
    clear_registers(&mut registers);
    // Immediate Zero flag: LDA #0x00
    registers.pc = 0x300;
    write_memory(0x300, 0x00, &mut ram);
    lda(0b010, &mut registers, &mut ram);
    assert_eq!(registers.a,  0x00);
    assert_eq!(registers.get_z(), true);
    assert_eq!(registers.get_n(), false);
    clear_registers(&mut registers);
    // Absolute: LDA $045B = 0x33
    registers.pc = 0x300;
    write_memory(0x300, 0x5B, &mut ram);
    write_memory(0x301, 0x04, &mut ram);
    write_memory(0x045B, 0x33, &mut ram);
    lda(0b011, &mut registers, &mut ram);
    assert_eq!(registers.a, 0x33);
    assert_eq!(registers.get_z(), false);
    assert_eq!(registers.get_n(), false);
    clear_registers(&mut registers);
    // Absolute,X: LDA $045B (+2)= 0x44
    registers.pc = 0x300;
    registers.x = 0x02;
    write_memory(0x300, 0x5B, &mut ram);
    write_memory(0x301, 0x04, &mut ram);
    write_memory(0x045D, 0x44, &mut ram);
    lda(0b111, &mut registers, &mut ram);
    assert_eq!(registers.a, 0x44);
    assert_eq!(registers.get_z(), false);
    assert_eq!(registers.get_n(), false);
    clear_registers(&mut registers);
    // Absolute,Y: LDA $045B (+1)= 0x55
    registers.pc = 0x300;
    registers.y = 0x01;
    write_memory(0x300, 0x5B, &mut ram);
    write_memory(0x301, 0x04, &mut ram);
    write_memory(0x045C, 0x55, &mut ram);
    lda(0b110, &mut registers, &mut ram);
    assert_eq!(registers.a, 0x55);
    assert_eq!(registers.get_z(), false);
    assert_eq!(registers.get_n(), false);
    clear_registers(&mut registers);
    // Zero: LDA $08 = 0x11
    registers.pc = 0x300;
    write_memory(0x300, 0x08, &mut ram);
    write_memory(0x08, 0x11, &mut ram);
    lda(0b001, &mut registers, &mut ram);
    assert_eq!(registers.a, 0x11);
    assert_eq!(registers.get_z(), false);
    assert_eq!(registers.get_n(), false);
    clear_registers(&mut registers);
    // Zero,X: LDA $(08 +2) = 0x34
    registers.pc = 0x300;
    registers.x = 0x02;
    write_memory(0x300, 0x08, &mut ram);
    write_memory(0x0A, 0x34, &mut ram);
    lda(0b101, &mut registers, &mut ram);
    assert_eq!(registers.a, 0x34);
    assert_eq!(registers.get_z(), false);
    assert_eq!(registers.get_n(), false);
    clear_registers(&mut registers);
    // Zero,X Wrap: LDA $(FF +2) = $(0x01) = 0x34
    registers.pc = 0x300;
    registers.x = 0x02;
    write_memory(0x300, 0xFF, &mut ram);
    write_memory(0x01, 0x34, &mut ram);
    lda(0b101, &mut registers, &mut ram);
    assert_eq!(registers.a, 0x34);
    assert_eq!(registers.get_z(), false);
    assert_eq!(registers.get_n(), false);
    clear_registers(&mut registers);
    // (Zero,X): LDA ($20,4) = LDA $2047 = 0x77
    registers.pc = 0x300;
    registers.x = 0x04;
    write_memory(0x300, 0x20, &mut ram);
    write_memory(0x24, 0x74, &mut ram);
    write_memory(0x25, 0x20, &mut ram);
    write_memory(0x2074, 0x77, &mut ram);
    lda(0b000, &mut registers, &mut ram);
    assert_eq!(registers.a, 0x77);
    assert_eq!(registers.get_z(), false);
    assert_eq!(registers.get_n(), false);
    clear_registers(&mut registers);
    // (Zero),Y: LDA ($86),10 = LDA $4028+10 = 0x71
    registers.pc = 0x300;
    registers.y = 0x10;
    write_memory(0x300, 0x86, &mut ram);
    write_memory(0x86, 0x28, &mut ram);
    write_memory(0x87, 0x40, &mut ram);
    write_memory(0x4038, 0x71, &mut ram);
    lda(0b100, &mut registers, &mut ram);
    assert_eq!(registers.a, 0x71);
    assert_eq!(registers.get_z(), false);
    assert_eq!(registers.get_n(), false);
}
