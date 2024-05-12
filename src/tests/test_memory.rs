use super::super::*;
const TEST_RAM: usize = 0x200;

#[test]
fn test_read_memory() {
    let mut ram: [u8; TEST_RAM] = [0; TEST_RAM];
    ram[0x100] = 9;
    let a: u8 = read_memory(0x100, &ram);
    assert_eq!(a, 9);
}

#[test]
fn test_write_memory() {
    let mut ram: [u8; TEST_RAM] = [0; TEST_RAM];
    write_memory(0x100, 12, &mut ram);
    assert_eq!(ram[0x100], 12);
}

#[test]
fn test_fetch_instruction() {
    let mut ram: [u8; TEST_RAM] = [0; TEST_RAM];
    let mut registers: Registers = Registers{ a: 0, x: 0, y: 0, sp: 0, pc: 0x100, flags: 0 };
    ram[0x100] = 9;
    let inst: u8 = fetch_instruction(&mut registers, &ram);
    assert_eq!(inst, 9);
    assert_eq!(registers.pc, 0x101);
}

#[test]
fn test_push_stack() {
    let mut ram: [u8; TEST_RAM] = [0; TEST_RAM];
    let mut registers: Registers = Registers{ a: 0, x: 0, y: 0, sp: 0xFF, pc: 0x100, flags: 0 };
    push_byte_to_stack(12, &mut registers, &mut ram);
    assert_eq!(registers.sp, 0xFE);
    assert_eq!(ram[0x1FF], 12);
}

#[test]
fn test_pop_stack() {
    let mut ram: [u8; TEST_RAM] = [0; TEST_RAM];
    let mut registers: Registers = Registers{ a: 0, x: 0, y: 0, sp: 0xFE, pc: 0x100, flags: 0 };
    ram[0x1FF] = 13;
    let a: u8 = pop_byte_from_stack(&mut registers, &ram);
    assert_eq!(registers.sp, 0xFF);
    assert_eq!(a, 13);
}

#[test]
fn test_push_pc() {
    let mut ram: [u8; TEST_RAM] = [0; TEST_RAM];
    let mut registers: Registers = Registers{ a: 0, x: 0, y: 0, sp: 0xFF, pc: 0x1234, flags: 0 };
    push_pc_to_stack(&mut registers, &mut ram);
    assert_eq!(ram[0x1FF], 0x12);
    assert_eq!(ram[0x1FE], 0x34);
}

#[test]
fn test_pop_pc() {
    let mut ram: [u8; TEST_RAM] = [0; TEST_RAM];
    let mut registers: Registers = Registers{ a: 0, x: 0, y: 0, sp: 0xFD, pc: 0x100, flags: 0 };
    ram[0x1FF] = 0x12;
    ram[0x1FE] = 0x34;
    pop_pc_from_stack(&mut registers, &ram);
    assert_eq!(registers.pc, 0x1234);
}

#[test]
fn test_flags() {
    let mut registers: Registers = Registers{ a: 0, x: 0, y: 0, sp: 0, pc: 0, flags: 170 };
    assert_eq!(registers.get_c(), false);
    assert_eq!(registers.get_z(), true);
    assert_eq!(registers.get_i(), false);
    assert_eq!(registers.get_d(), true);
    assert_eq!(registers.get_b(), false);
    assert_eq!(registers.get_v(), false);
    assert_eq!(registers.get_n(), true);
    registers.set_c(true);
    registers.set_z(false);
    registers.set_i(true);
    registers.set_d(false);
    registers.set_b(true);
    registers.set_v(true);
    registers.set_n(false);
    assert_eq!(registers.get_c(), true);
    assert_eq!(registers.get_z(), false);
    assert_eq!(registers.get_i(), true);
    assert_eq!(registers.get_d(), false);
    assert_eq!(registers.get_b(), true);
    assert_eq!(registers.get_v(), true);
    assert_eq!(registers.get_n(), false);
}