use crate::registers::Registers;

fn get_word_from_bytes(low: u8, high: u8) -> u16 {
    ((high as u16) << 8) | low as u16
}

/* Memory Functions */
pub fn read_memory(address: u16, ram: &[u8]) -> u8 {
    ram[address as usize]
}

pub fn read_memory_word(address: u16, ram: &[u8]) -> u16 {
    let low: u8 = read_memory(address, ram);
    let high: u8 = read_memory(address + 1, ram);
    get_word_from_bytes(low, high)
}

pub fn write_memory(address: u16, value: u8, ram: &mut [u8]) {
    ram[address as usize] = value;
}

pub fn fetch_instruction(registers: &mut Registers, ram: &[u8]) -> u8 {
    let address: u16 = registers.pc;
    registers.pc += 1;
    read_memory(address, &ram)
}

/* Read Memory Addresses */
fn get_absolute_address(registers: &mut Registers, ram: &[u8]) -> u16 {
    let low: u8 = fetch_instruction(registers, ram);
    let high: u8 = fetch_instruction(registers, ram);
    get_word_from_bytes(low, high)
}

fn get_absoluted_indexed_address(index: u8, registers: &mut Registers, ram: &[u8]) -> u16 {
    let low: u8 = fetch_instruction(registers, ram);
    let high: u8 = fetch_instruction(registers, ram);
    get_word_from_bytes(low, high) + index as u16
}

fn get_zero_page_address(registers: &mut Registers, ram: &[u8]) -> u16 {
    fetch_instruction(registers, ram) as u16
}

fn get_zero_indexed_address(index: u8, registers: &mut Registers, ram: &[u8]) -> u16 {
    // Must truncate lower Byte because indexed
    // zero page address wraps inside zero page
    (fetch_instruction(registers, ram) as u16 + index as u16) % 256
}

fn get_indexed_indirect_address(index: u8, registers: &mut Registers, ram: &[u8]) -> u16 {
    let address: u16 = get_zero_indexed_address(index, registers, ram);
    let low: u8 = read_memory(address, &ram);
    let high: u8 = read_memory(address + 1, &ram);
    get_word_from_bytes(low, high)
}

fn get_indirect_indexed_address(index: u8, registers: &mut Registers, ram: &[u8]) -> u16 {
    let address: u16 = get_zero_page_address(registers, ram);
    let low: u8 = read_memory(address, &ram);
    let high: u8 = read_memory(address + 1, &ram);
    get_word_from_bytes(low, high) + index as u16
}

/* Read Memory Values */
pub fn get_immediate_value(registers: &mut Registers, ram: &[u8]) -> u8 {
    fetch_instruction(registers, ram)
}

pub fn get_absolute_value(registers: &mut Registers, ram: &[u8]) -> u8 {
    read_memory(get_absolute_address(registers, ram), ram)
}

pub fn get_absolute_indexed_value(index: u8, registers: &mut Registers, ram: &[u8]) -> u8 {
    read_memory(get_absoluted_indexed_address(index, registers, ram), ram)
}

pub fn get_zero_page_value(registers: &mut Registers, ram: &[u8]) -> u8 {
    read_memory(get_zero_page_address(registers, ram), ram)
}

pub fn get_zero_indexed_value(index: u8, registers: &mut Registers, ram: &[u8]) -> u8 {
    read_memory(get_zero_indexed_address(index, registers, ram), ram)
}

pub fn get_indexed_indirect_value(index: u8, registers: &mut Registers, ram: &[u8]) -> u8 {
    read_memory(get_indexed_indirect_address(index, registers, ram), ram)
}

pub fn get_indirect_indexed_value(index: u8, registers: &mut Registers, ram: &[u8]) -> u8 {
    read_memory(get_indirect_indexed_address(index, registers, ram), ram)
}

/* Stack Functions */
pub fn push_byte_to_stack(value: u8, registers: &mut Registers, ram: &mut [u8]) {
    let address: u16 = registers.sp as u16 | 0x0100;
    registers.sp -= 1;
    write_memory(address, value, ram);
}

pub fn pop_byte_from_stack(registers: &mut Registers, ram: &[u8]) -> u8 {
    registers.sp += 1;
    let address: u16 = registers.sp as u16 | 0x0100;
    read_memory(address, ram)
}

pub fn push_pc_to_stack(registers: &mut Registers, ram: &mut [u8]) {
    push_byte_to_stack((registers.pc >> 8) as u8, registers, ram);
    push_byte_to_stack(registers.pc as u8, registers, ram);
}

pub fn pop_pc_from_stack(registers: &mut Registers, ram: &[u8]) {
    let low: u8 = pop_byte_from_stack(registers, ram);
    let high: u8 = pop_byte_from_stack(registers, ram);
    registers.pc = get_word_from_bytes(low, high);
}
