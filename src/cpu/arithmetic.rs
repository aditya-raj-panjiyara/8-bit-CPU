use super::CPU;

impl CPU {
    /// the added fuction here x and y are the register position

    pub(super) fn equ(&mut self, x: u8, y: u8) {
        self.registers[x as usize] = self.registers[y as usize];
    }

    pub(super) fn bitwise_or(&mut self, x: u8, y: u8) {
        self.registers[x as usize] |= self.registers[y as usize];
    }

    pub(super) fn bitwise_and(&mut self, x: u8, y: u8) {
        self.registers[x as usize] &= self.registers[y as usize];
    }
    pub(super) fn bitwise_xor(&mut self, x: u8, y: u8) {
        self.registers[x as usize] ^= self.registers[y as usize];
    }

    pub(super) fn adder(&mut self, x: u8, y: u8) {
        let arg1 = self.registers[x as usize];
        let arg2 = self.registers[y as usize];

        let (val, overflow) = arg1.overflowing_add(arg2);

        self.registers[x as usize] = val;
        // In chip-8 0xf register is the flag or the status flag for overflow

        self.registers[0xF] = overflow as u8; // 1 if true 0 if false
    }
}
