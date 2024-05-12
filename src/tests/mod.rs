use super::state::State;

pub mod test_g1_instructions;
pub mod test_g2_instructions;
pub mod test_g3_instructions;
pub mod test_memory;
pub mod test_other_instructions;

fn clear_registers(state: &mut State) {
    state.registers.a = 0;
    state.registers.x = 0;
    state.registers.y = 0;
    state.registers.sp = 0;
    state.registers.pc = 0;
    state.registers.flags = 0;
}
