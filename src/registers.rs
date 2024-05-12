pub const NEGATIVE_BIT: u8 = 0b10000000;
pub const OVERFLOW_BIT: u8 = 0b01000000;
pub const UNUSED_BIT: u8 =   0b00100000;
pub const BREAK_BIT: u8 =    0b00010000;
pub const DECIMAL_BIT: u8 =  0b00001000;
pub const INTERUPT_BIT: u8 = 0b00000100;
pub const ZERO_BIT: u8 =     0b00000010;
pub const CARRY_BIT: u8 =    0b00000001;

pub struct Registers {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub pc: u16,
    pub flags: u8,
}

impl Registers {
    pub fn get_c(&self) -> bool {
        self.flags & CARRY_BIT > 0
    }
    pub fn get_z(&self) -> bool {
        self.flags & ZERO_BIT > 0
    }
    pub fn get_i(&self) -> bool {
        self.flags & INTERUPT_BIT > 0
    }
    pub fn get_d(&self) -> bool {
        self.flags & DECIMAL_BIT > 0
    }
    pub fn get_b(&self) -> bool {
        self.flags & BREAK_BIT > 0
    }
    pub fn get_v(&self) -> bool {
        self.flags & OVERFLOW_BIT > 0
    }
    pub fn get_n(&self) -> bool {
        self.flags & NEGATIVE_BIT > 0
    }
}

fn set_bit(flags: u8, value: bool, mask: u8) -> u8 {
    if value {
        flags | mask
    } else {
        flags & (mask ^ 0xFF)
    }
}

impl Registers {
    pub fn set_c(&mut self, value: bool) {
        self.flags = set_bit(self.flags, value, CARRY_BIT);
    }
    pub fn set_z(&mut self, value: bool) {
        self.flags = set_bit(self.flags, value, ZERO_BIT);
    }
    pub fn set_i(&mut self, value: bool) {
        self.flags = set_bit(self.flags, value, INTERUPT_BIT);
    }
    pub fn set_d(&mut self, value: bool) {
        self.flags = set_bit(self.flags, value, DECIMAL_BIT);
    }
    pub fn set_b(&mut self, value: bool) {
        self.flags = set_bit(self.flags, value, BREAK_BIT);
    }
    pub fn set_unused(&mut self, value: bool) {
        self.flags = set_bit(self.flags, value, UNUSED_BIT);
    }
    pub fn set_v(&mut self, value: bool) {
        self.flags = set_bit(self.flags, value, OVERFLOW_BIT);
    }
    pub fn set_n(&mut self, value: bool) {
        self.flags = set_bit(self.flags, value, NEGATIVE_BIT);
    }
}
