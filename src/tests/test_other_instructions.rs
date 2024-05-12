use super::*;
use super::super::instructions::*;
use super::super::registers::*;

/* Stack */
#[test]
fn test_pha() {
    let mut state: State = State::new();
    // Positive value
    state.registers.a = 0x25;
    state.registers.sp = 0x14;
    pha(&mut state);
    assert!(state.read_memory(0x0114) == 0x25);
    clear_registers(&mut state);
    // Negative value
    state.registers.a = 0xFF;
    state.registers.sp = 0xF0;
    pha(&mut state);
    assert!(state.read_memory(0x01F0) == 0xFF);
    clear_registers(&mut state);
}

#[test]
fn test_pla() {
    let mut state: State = State::new();
    // Positive value
    state.registers.sp = 0x20;
    state.write_memory(0x0121, 0x25);
    pla(&mut state);
    assert!(state.registers.a == 0x25);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Negative value
    state.registers.sp = 0xF0;
    state.write_memory(0x01F1, 0x81);
    pla(&mut state);
    assert!(state.registers.a == 0x81);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero value
    state.registers.sp = 0x57;
    state.write_memory(0x0158, 0x00);
    pla(&mut state);
    assert!(state.registers.a == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_php() {
    let mut state: State = State::new();
    // Zeros
    state.registers.flags = 0x00;
    state.registers.sp = 0x14;
    php(&mut state);
    assert!(state.read_memory(0x0114) == (0x00 | BREAK_BIT | UNUSED_BIT));
    clear_registers(&mut state);
    // Ones
    state.registers.flags = 0xFF;
    state.registers.sp = 0x14;
    php(&mut state);
    assert!(state.read_memory(0x0114) == 0xFF);
    clear_registers(&mut state);
    // Alternating
    state.registers.flags = 0xAA;
    state.registers.sp = 0x14;
    php(&mut state);
    assert!(state.read_memory(0x0114) == (0xAA | BREAK_BIT | UNUSED_BIT));
    clear_registers(&mut state);
}

#[test]
fn test_plp() {
    let mut state: State = State::new();
    let b_and_u_cleared: u8 = (UNUSED_BIT | BREAK_BIT) ^ 0xFF;
    // Zeros
    state.registers.sp = 0x15;
    state.write_memory(0x0116, 0x00);
    plp(&mut state);
    assert!(state.registers.flags == 0x00);
    clear_registers(&mut state);
    // Ones - B&U are cleared
    state.registers.sp = 0x15;
    state.write_memory(0x0116, 0xFF);
    plp(&mut state);
    assert!(state.registers.flags == (0xFF & b_and_u_cleared));
    clear_registers(&mut state);
    // Alternating - B&U are cleared
    state.registers.sp = 0x15;
    state.write_memory(0x0116, 0xAA);
    plp(&mut state);
    assert!(state.registers.flags == (0xAA & b_and_u_cleared));
    clear_registers(&mut state);
}

/* Flags */
#[test]
fn test_clc() {
    let mut state: State = State::new();
    state.registers.set_c(false);
    clc(&mut state);
    assert!(state.registers.get_c() == false);
    state.registers.set_c(true);
    clc(&mut state);
    assert!(state.registers.get_c() == false);
}

#[test]
fn test_sec() {
    let mut state: State = State::new();
    state.registers.set_c(false);
    sec(&mut state);
    assert!(state.registers.get_c() == true);
    state.registers.set_c(true);
    sec(&mut state);
    assert!(state.registers.get_c() == true);
}

#[test]
fn test_cli() {
    let mut state: State = State::new();
    state.registers.set_i(false);
    cli(&mut state);
    assert!(state.registers.get_i() == false);
    state.registers.set_i(true);
    cli(&mut state);
    assert!(state.registers.get_i() == false);
}

#[test]
fn test_sei() {
    let mut state: State = State::new();
    state.registers.set_i(false);
    sei(&mut state);
    assert!(state.registers.get_i() == true);
    state.registers.set_i(true);
    sei(&mut state);
    assert!(state.registers.get_i() == true);
}

#[test]
fn test_clv() {
    let mut state: State = State::new();
    state.registers.set_v(false);
    clv(&mut state);
    assert!(state.registers.get_v() == false);
    state.registers.set_v(true);
    clv(&mut state);
    assert!(state.registers.get_v() == false);
}

#[test]
fn test_cld() {
    let mut state: State = State::new();
    state.registers.set_d(false);
    cld(&mut state);
    assert!(state.registers.get_d() == false);
    state.registers.set_d(true);
    cld(&mut state);
    assert!(state.registers.get_d() == false);
}

#[test]
fn test_sed() {
    let mut state: State = State::new();
    state.registers.set_d(false);
    sed(&mut state);
    assert!(state.registers.get_d() == true);
    state.registers.set_d(true);
    sed(&mut state);
    assert!(state.registers.get_d() == true);
}

/* Branching */
#[test]
fn test_beq() {
    let mut state: State = State::new();
    // Forward
    state.registers.set_z(true);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    beq(&mut state);
    assert!(state.registers.pc == 0x343A);
    clear_registers(&mut state);
    // Backward
    state.registers.set_z(true);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0xFC);
    beq(&mut state);
    println!("{:x}", state.registers.pc);
    assert!(state.registers.pc == 0x3431);
    clear_registers(&mut state);
    // No Branch
    state.registers.set_z(false);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    beq(&mut state);
    assert!(state.registers.pc == 0x3435);
    clear_registers(&mut state);
}

#[test]
fn test_bne() {
    let mut state: State = State::new();
    // Forward
    state.registers.set_z(false);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    bne(&mut state);
    assert!(state.registers.pc == 0x343A);
    clear_registers(&mut state);
    // Backward
    state.registers.set_z(false);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0xFC);
    bne(&mut state);
    assert!(state.registers.pc == 0x3431);
    clear_registers(&mut state);
    // No Branch
    state.registers.set_z(true);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    bne(&mut state);
    assert!(state.registers.pc == 0x3435);
    clear_registers(&mut state);
}

#[test]
fn test_bcs() {
    let mut state: State = State::new();
    // Forward
    state.registers.set_c(true);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    bcs(&mut state);
    assert!(state.registers.pc == 0x343A);
    clear_registers(&mut state);
    // Backward
    state.registers.set_c(true);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0xFC);
    bcs(&mut state);
    assert!(state.registers.pc == 0x3431);
    clear_registers(&mut state);
    // No Branch
    state.registers.set_c(false);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    bcs(&mut state);
    assert!(state.registers.pc == 0x3435);
    clear_registers(&mut state);
}

#[test]
fn test_bcc() {
    let mut state: State = State::new();
    // Forward
    state.registers.set_c(false);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    bcc(&mut state);
    assert!(state.registers.pc == 0x343A);
    clear_registers(&mut state);
    // Backward
    state.registers.set_c(false);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0xFC);
    bcc(&mut state);
    assert!(state.registers.pc == 0x3431);
    clear_registers(&mut state);
    // No Branch
    state.registers.set_c(true);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    bcc(&mut state);
    assert!(state.registers.pc == 0x3435);
    clear_registers(&mut state);
}

#[test]
fn test_bvs() {
    let mut state: State = State::new();
    // Forward
    state.registers.set_v(true);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    bvs(&mut state);
    assert!(state.registers.pc == 0x343A);
    clear_registers(&mut state);
    // Backward
    state.registers.set_v(true);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0xFC);
    bvs(&mut state);
    assert!(state.registers.pc == 0x3431);
    clear_registers(&mut state);
    // No Branch
    state.registers.set_v(false);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    bvs(&mut state);
    assert!(state.registers.pc == 0x3435);
    clear_registers(&mut state);
}

#[test]
fn test_bvc() {
    let mut state: State = State::new();
    // Forward
    state.registers.set_v(false);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    bvc(&mut state);
    assert!(state.registers.pc == 0x343A);
    clear_registers(&mut state);
    // Backward
    state.registers.set_v(false);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0xFC);
    bvc(&mut state);
    assert!(state.registers.pc == 0x3431);
    clear_registers(&mut state);
    // No Branch
    state.registers.set_v(true);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    bvc(&mut state);
    assert!(state.registers.pc == 0x3435);
    clear_registers(&mut state);
}

#[test]
fn test_bmi() {
    let mut state: State = State::new();
    // Forward
    state.registers.set_n(true);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    bmi(&mut state);
    assert!(state.registers.pc == 0x343A);
    clear_registers(&mut state);
    // Backward
    state.registers.set_n(true);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0xFC);
    bmi(&mut state);
    assert!(state.registers.pc == 0x3431);
    clear_registers(&mut state);
    // No Branch
    state.registers.set_n(false);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    bmi(&mut state);
    assert!(state.registers.pc == 0x3435);
    clear_registers(&mut state);
}

#[test]
fn test_bpl() {
    let mut state: State = State::new();
    // Forward
    state.registers.set_n(false);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    bpl(&mut state);
    assert!(state.registers.pc == 0x343A);
    clear_registers(&mut state);
    // Backward
    state.registers.set_n(false);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0xFC);
    bpl(&mut state);
    assert!(state.registers.pc == 0x3431);
    clear_registers(&mut state);
    // No Branch
    state.registers.set_n(true);
    state.registers.pc = 0x3434;
    state.write_memory(0x3434, 0x05);
    bpl(&mut state);
    assert!(state.registers.pc == 0x3435);
    clear_registers(&mut state);
}

/* Subroutines */
#[test]
fn test_jsr() {
    let mut state: State = State::new();
    // JSR 0x1234
    // Address 0x0306 -1 -> Stack 0x0155,0x0154
    state.registers.pc = 0x304;
    state.registers.sp = 0x55;
    state.write_memory(0x304, 0x34);
    state.write_memory(0x305, 0x12);
    jsr(&mut state);
    assert!(state.registers.pc == 0x1234);
    assert!(state.read_memory(0x0155) == 0x03);
    assert!(state.read_memory(0x0154) == 0x05);
    clear_registers(&mut state);
}

#[test]
fn test_rts() {
    let mut state: State = State::new();
    // 0x0306 pushed on stack at 0x0155,0x0154 -> RTS increments PC
    state.write_memory(0x0155, 0x03);
    state.write_memory(0x0154, 0x06);
    state.registers.sp = 0x53;
    rts(&mut state);
    assert!(state.registers.pc == 0x0307);
    clear_registers(&mut state);
}

#[test]
fn test_jsr_and_rts() {
    let mut state: State = State::new();
    // JSR 0x1234
    // Address 0x0306 -> Stack 0x0155,0x0154
    state.registers.a = 0;
    state.registers.pc = 0x304;
    state.registers.sp = 0x55;
    state.write_memory(0x304, 0x34);
    state.write_memory(0x305, 0x12);
    jsr(&mut state);
    assert!(state.registers.pc == 0x1234);
    // LDA $2211 = EE
    state.write_memory(0x1234, 0x11);
    state.write_memory(0x1235, 0x22);
    state.write_memory(0x2211, 0xEE);
    lda(0b011, &mut state);
    assert!(state.registers.a == 0xEE);
    // RTS to 0x306
    rts(&mut state);
    assert!(state.registers.pc == 0x306);
    assert!(state.registers.sp == 0x55);
    // LDA $5533 = DD
    state.write_memory(0x306, 0x33);
    state.write_memory(0x307, 0x55);
    state.write_memory(0x5533, 0xDD);
    lda(0b011, &mut state);
    assert!(state.registers.a == 0xDD);
    clear_registers(&mut state);
}

#[test]
fn test_brk() {
    let mut state: State = State::new();
    // jump from 0x3456 to $(FFFE) = 0x6789
    state.registers.set_c(true);
    state.registers.set_v(true);
    state.registers.pc = 0x3456;
    state.registers.sp = 0x55;
    state.write_memory(0xFFFE, 0x89);
    state.write_memory(0xFFFF, 0x67);
    brk(&mut state);
    assert!(state.read_memory(0x0155) == 0x34);
    assert!(state.read_memory(0x0154) == 0x57); // PC+1 used for return address
    assert!(state.read_memory(0x0153) == (OVERFLOW_BIT | CARRY_BIT | BREAK_BIT | UNUSED_BIT));
    assert!(state.registers.pc == 0x6789);
    assert!(state.registers.get_b() == true);
    assert!(state.registers.get_i() == true);
    clear_registers(&mut state);
}

#[test]
fn test_rti() {
    let mut state: State = State::new();
    // return to 0x5678 with Carry set
    state.registers.sp = 0x52;
    state.write_memory(0x0153, CARRY_BIT);
    state.write_memory(0x0154, 0x78);
    state.write_memory(0x0155, 0x56);
    rti(&mut state);
    assert!(state.registers.pc == 0x5678);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_b() == false);
    clear_registers(&mut state);
    // unchanged register bits set
    state.registers.sp = 0x52;
    state.write_memory(0x0153, CARRY_BIT);
    state.write_memory(0x0154, 0x78);
    state.write_memory(0x0155, 0x56);
    rti(&mut state);
    assert!(state.registers.pc == 0x5678);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_b() == false);
    clear_registers(&mut state);
}

#[test]
fn test_brk_and_rti() {
    let mut state: State = State::new();
    // BRK from 0x3456 to $(FFFE) = 0x6789
    state.registers.set_c(true);
    state.registers.set_v(true);
    state.registers.pc = 0x3456;
    state.registers.sp = 0x55;
    state.write_memory(0xFFFE, 0x89);
    state.write_memory(0xFFFF, 0x67);
    brk(&mut state);
    assert!(state.read_memory(0x0155) == 0x34);
    assert!(state.read_memory(0x0154) == 0x57); // PC+1 used for return address
    assert!(state.read_memory(0x0153) == (OVERFLOW_BIT | CARRY_BIT | BREAK_BIT | UNUSED_BIT));
    assert!(state.registers.pc == 0x6789);
    assert!(state.registers.get_b() == true);
    // LDA $(3312) = 0xDE
    state.write_memory(0x6789, 0x12);
    state.write_memory(0x678A, 0x33);
    state.write_memory(0x3312, 0xDE);
    lda(0b011, &mut state);
    assert!(state.registers.a == 0xDE);
    // RTI to 0x3457 with Carry and Overflow set (break left set)
    rti(&mut state);
    assert!(state.registers.pc == 0x3457);
    assert!(state.registers.get_c() == true);
    assert!(state.registers.get_v() == true);
    assert!(state.registers.get_b() == false);
    clear_registers(&mut state);
}

/* Other */
#[test]
fn test_dey() {
    let mut state: State = State::new();
    // Positive value
    state.registers.y = 0x57;
    dey(&mut state);
    assert!(state.registers.y == 0x56);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Negative value
    state.registers.y = 0xF1;
    dey(&mut state);
    assert!(state.registers.y == 0xF0);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero value
    state.registers.y = 0x01;
    dey(&mut state);
    assert!(state.registers.y == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Overflow value
    state.registers.y = 0x00;
    dey(&mut state);
    assert!(state.registers.y == 0xFF);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
}

#[test]
fn test_tay() {
    let mut state: State = State::new();
    // Positive value
    state.registers.a = 0x12;
    tay(&mut state);
    assert!(state.registers.y == 0x12);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Negative value
    state.registers.a = 0xF2;
    tay(&mut state);
    assert!(state.registers.y == 0xF2);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero value
    state.registers.a = 0x00;
    tay(&mut state);
    assert!(state.registers.y == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_iny() {
    let mut state: State = State::new();
    // Positive value
    state.registers.y = 0x57;
    iny(&mut state);
    assert!(state.registers.y == 0x58);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Negative value
    state.registers.y = 0xF1;
    iny(&mut state);
    assert!(state.registers.y == 0xF2);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero value & Overflow
    state.registers.y = 0xFF;
    iny(&mut state);
    assert!(state.registers.y == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_inx() {
    let mut state: State = State::new();
    // Positive value
    state.registers.x = 0x57;
    inx(&mut state);
    assert!(state.registers.x == 0x58);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Negative value
    state.registers.x = 0xF1;
    inx(&mut state);
    assert!(state.registers.x == 0xF2);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero value & Overflow
    state.registers.x = 0xFF;
    inx(&mut state);
    assert!(state.registers.x == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_txa() {
    let mut state: State = State::new();
    // Positive value
    state.registers.x = 0x12;
    txa(&mut state);
    assert!(state.registers.a == 0x12);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Negative value
    state.registers.x = 0xF2;
    txa(&mut state);
    assert!(state.registers.a == 0xF2);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero value
    state.registers.x = 0x00;
    txa(&mut state);
    assert!(state.registers.a == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_txs() {
    let mut state: State = State::new();
    // Positive value
    state.registers.x = 0x12;
    txs(&mut state);
    assert!(state.registers.sp == 0x12);
    clear_registers(&mut state);
    // Negative value
    state.registers.x = 0xF2;
    txs(&mut state);
    assert!(state.registers.sp == 0xF2);
    clear_registers(&mut state);
    // Zero value
    state.registers.x = 0x00;
    txs(&mut state);
    assert!(state.registers.sp == 0x00);
    clear_registers(&mut state);
}

#[test]
fn test_tax() {
    let mut state: State = State::new();
    // Positive value
    state.registers.a = 0x12;
    tax(&mut state);
    assert!(state.registers.x == 0x12);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Negative value
    state.registers.a = 0xF2;
    tax(&mut state);
    assert!(state.registers.x == 0xF2);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero value
    state.registers.a = 0x00;
    tax(&mut state);
    assert!(state.registers.x == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_tsx() {
    let mut state: State = State::new();
    // Positive value
    state.registers.sp = 0x12;
    tsx(&mut state);
    assert!(state.registers.x == 0x12);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Negative value
    state.registers.sp = 0xF2;
    tsx(&mut state);
    assert!(state.registers.x == 0xF2);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero value
    state.registers.sp = 0x00;
    tsx(&mut state);
    assert!(state.registers.x == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}

#[test]
fn test_dex() {
    let mut state: State = State::new();
    // Positive value
    state.registers.x = 0x57;
    dex(&mut state);
    assert!(state.registers.x == 0x56);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Negative value
    state.registers.x = 0xF1;
    dex(&mut state);
    assert!(state.registers.x == 0xF0);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero value
    state.registers.x = 0x01;
    dex(&mut state);
    assert!(state.registers.x == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Overflow value
    state.registers.x = 0x00;
    dex(&mut state);
    assert!(state.registers.x == 0xFF);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
}

#[test]
fn test_nop() {
    let mut state: State = State::new();
    state.registers.pc = 0x0300;
    nop();
    assert!(state.registers.pc == 0x0300);
}

#[test]
fn test_tya() {
    let mut state: State = State::new();
    // Positive value
    state.registers.y = 0x12;
    tya(&mut state);
    assert!(state.registers.a == 0x12);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
    // Negative value
    state.registers.y = 0xF2;
    tya(&mut state);
    assert!(state.registers.a == 0xF2);
    assert!(state.registers.get_z() == false);
    assert!(state.registers.get_n() == true);
    clear_registers(&mut state);
    // Zero value
    state.registers.y = 0x00;
    tya(&mut state);
    assert!(state.registers.a == 0x00);
    assert!(state.registers.get_z() == true);
    assert!(state.registers.get_n() == false);
    clear_registers(&mut state);
}
