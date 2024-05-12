use crate::registers::Registers;

const MAX_MEM: usize = 65536;

pub struct State {
    pub registers: Registers,
    pub ram: [u8; MAX_MEM],
}

impl State {
    pub fn new() -> Self {
        Self {
            registers: Registers {
                a: 0,
                x: 0,
                y: 0,
                sp: 0,
                pc: 0,
                flags: 0,
            },
            ram: [0; MAX_MEM],
        }
    }

    pub fn print_state(&self) {
        println!("Registers:");
        println!("   a: {:x}", self.registers.a);
        println!("   x: {:x}", self.registers.x);
        println!("   y: {:x}", self.registers.y);
        println!("   sp: {:x}", self.registers.sp);
        println!("   pc: {:x}", self.registers.pc);
        println!("   flags: {:x}", self.registers.flags);
    }

    pub fn get_word_from_bytes(&self, low: u8, high: u8) -> u16 {
        ((high as u16) << 8) | low as u16
    }

    pub fn read_memory(&self, address: u16) -> u8 {
        self.ram[address as usize]
    }

    pub fn read_memory_word(&self, address: u16) -> u16 {
        let low: u8 = self.read_memory(address);
        let high: u8 = self.read_memory(address + 1);
        self.get_word_from_bytes(low, high)
    }

    pub fn write_memory(&mut self, address: u16, value: u8) {
        self.ram[address as usize] = value;
    }

    pub fn fetch_instruction(&mut self) -> u8 {
        let address: u16 = self.registers.pc;
        self.registers.pc += 1;
        self.read_memory(address)
    }
}

/* Read Memory Addresses */
impl State {
    pub fn get_absolute_address(&mut self) -> u16 {
        let low: u8 = self.fetch_instruction();
        let high: u8 = self.fetch_instruction();
        self.get_word_from_bytes(low, high)
    }

    pub fn get_absoluted_indexed_address(&mut self, index: u8) -> u16 {
        let low: u8 = self.fetch_instruction();
        let high: u8 = self.fetch_instruction();
        self.get_word_from_bytes(low, high) + index as u16
    }

    pub fn get_zero_page_address(&mut self) -> u16 {
        self.fetch_instruction() as u16
    }

    pub fn get_zero_indexed_address(&mut self, index: u8) -> u16 {
        // Must truncate lower Byte because indexed
        // zero page address wraps inside zero page
        (self.fetch_instruction() as u16 + index as u16) % 256
    }

    pub fn get_indexed_indirect_address(&mut self, index: u8) -> u16 {
        let address: u16 = self.get_zero_indexed_address(index);
        let low: u8 = self.read_memory(address);
        let high: u8 = self.read_memory(address + 1);
        self.get_word_from_bytes(low, high)
    }

    pub fn get_indirect_indexed_address(&mut self, index: u8) -> u16 {
        let address: u16 = self.get_zero_page_address();
        let low: u8 = self.read_memory(address);
        let high: u8 = self.read_memory(address + 1);
        self.get_word_from_bytes(low, high) + index as u16
    }
}

/* Read Memory Values */
impl State {
    pub fn get_immediate_value(&mut self) -> u8 {
        self.fetch_instruction()
    }

    pub fn get_absolute_value(&mut self) -> u8 {
        let address: u16 = self.get_absolute_address();
        self.read_memory(address)
    }

    pub fn get_absolute_indexed_value(&mut self, index: u8) -> u8 {
        let address: u16 = self.get_absoluted_indexed_address(index);
        self.read_memory(address)
    }

    pub fn get_zero_page_value(&mut self) -> u8 {
        let address: u16 = self.get_zero_page_address();
        self.read_memory(address)
    }

    pub fn get_zero_indexed_value(&mut self, index: u8) -> u8 {
        let address: u16 = self.get_zero_indexed_address(index);
        self.read_memory(address)
    }

    pub fn get_indexed_indirect_value(&mut self, index: u8) -> u8 {
        let address: u16 = self.get_indexed_indirect_address(index);
        self.read_memory(address)
    }

    pub fn get_indirect_indexed_value(&mut self, index: u8) -> u8 {
        let address: u16 = self.get_indirect_indexed_address(index);
        self.read_memory(address)
    }
}

/* Stack Functions */
impl State {
    pub fn push_byte_to_stack(&mut self, value: u8) {
        let address: u16 = self.registers.sp as u16 | 0x0100;
        self.registers.sp = self.registers.sp.wrapping_sub(1);
        self.write_memory(address, value);
    }

    pub fn pop_byte_from_stack(&mut self) -> u8 {
        self.registers.sp = self.registers.sp.wrapping_add(1);
        let address: u16 = self.registers.sp as u16 | 0x0100;
        self.read_memory(address)
    }

    pub fn push_pc_to_stack(&mut self) {
        self.push_byte_to_stack((self.registers.pc >> 8) as u8);
        self.push_byte_to_stack(self.registers.pc as u8);
    }

    pub fn pop_pc_from_stack(&mut self) {
        let low: u8 = self.pop_byte_from_stack();
        let high: u8 = self.pop_byte_from_stack();
        self.registers.pc = self.get_word_from_bytes(low, high);
    }
}
