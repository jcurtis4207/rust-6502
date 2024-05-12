use super::instructions::*;
use super::state::State;
use std::process;

pub fn execute_instruction(instruction: u8, state: &mut State) {
    let mut found: bool = true;

    match instruction {
        0x00 => brk(state),
        0x08 => php(state),
        0x10 => bpl(state),
        0x18 => clc(state),
        0x20 => jsr(state),
        0x28 => plp(state),
        0x30 => bmi(state),
        0x38 => sec(state),
        0x40 => rti(state),
        0x48 => pha(state),
        0x50 => bvc(state),
        0x58 => cli(state),
        0x60 => rts(state),
        0x68 => pla(state),
        0x70 => bvs(state),
        0x78 => sei(state),
        0x88 => dey(state),
        0x8A => txa(state),
        0x90 => bcc(state),
        0x98 => tya(state),
        0x9A => txs(state),
        0xA8 => tay(state),
        0xAA => tax(state),
        0xB0 => bcs(state),
        0xB8 => clv(state),
        0xBA => tsx(state),
        0xC8 => iny(state),
        0xCA => dex(state),
        0xD0 => bne(state),
        0xD8 => cld(state),
        0xE8 => inx(state),
        0xEA => nop(),
        0xF0 => beq(state),
        0xF8 => sed(state),
        0xFF => stop(state),
        _ => {
            found = false;
        }
    }

    if found {
        return;
    }

    let opcode: u8 = (instruction & 0b11100000) >> 5;
    let address_mode: u8 = (instruction & 0b00011100) >> 2;
    let group: u8 = instruction & 0b00000011;

    if group == 0b00 {
        match opcode {
            0b001 => bit(address_mode, state),
            0b010 => jmp_abs(address_mode, state),
            0b011 => jmp(address_mode, state),
            0b100 => sty(address_mode, state),
            0b101 => ldy(address_mode, state),
            0b110 => cpy(address_mode, state),
            0b111 => cpx(address_mode, state),
            _ => panic!("Instruction not found: {}", instruction),
        }
    } else if group == 0b10 {
        match opcode {
            0b000 => asl(address_mode, state),
            0b001 => rol(address_mode, state),
            0b010 => lsr(address_mode, state),
            0b011 => ror(address_mode, state),
            0b100 => stx(address_mode, state),
            0b101 => ldx(address_mode, state),
            0b110 => dec(address_mode, state),
            0b111 => inc(address_mode, state),
            _ => panic!("Instruction not found: {}", instruction),
        }
    } else if group == 0b01 {
        match opcode {
            0b000 => ora(address_mode, state),
            0b001 => and(address_mode, state),
            0b010 => eor(address_mode, state),
            0b011 => adc(address_mode, state),
            0b100 => sta(address_mode, state),
            0b101 => lda(address_mode, state),
            0b110 => cmp(address_mode, state),
            0b111 => sbc(address_mode, state),
            _ => panic!("Instruction not found: {}", instruction),
        }
    } else {
        panic!("Instruction not found: {}", instruction);
    }
}

fn stop(state: &mut State) {
    state.print_state();
    process::exit(0);
}
