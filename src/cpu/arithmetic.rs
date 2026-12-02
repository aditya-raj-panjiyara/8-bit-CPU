use super::CPU;

impl CPU {
    /// 8XY0
    pub(super) fn equ(&mut self, x: u8, y: u8) {
        self.registers[x as usize] = self.registers[y as usize];
    }

    /// 8XY1
    pub(super) fn bitwise_or(&mut self, x: u8, y: u8) {
        self.registers[x as usize] |= self.registers[y as usize];
    }

    /// 8XY2
    pub(super) fn bitwise_and(&mut self, x: u8, y: u8) {
        self.registers[x as usize] &= self.registers[y as usize];
    }

    /// 8XY3
    pub(super) fn bitwise_xor(&mut self, x: u8, y: u8) {
        self.registers[x as usize] ^= self.registers[y as usize];
    }

    /// 8XY4
    pub(super) fn adder(&mut self, x: u8, y: u8) {
        let arg1 = self.registers[x as usize];
        let arg2 = self.registers[y as usize];

        let (val, overflow) = arg1.overflowing_add(arg2);

        self.registers[x as usize] = val;
        // In chip-8 0xf register is the flag or the status flag for overflow

        self.registers[0xF] = overflow as u8; // 1 if true 0 if false
    }

    /// 8XY5
    pub(super) fn subtractor(&mut self, x: u8, y: u8) {
        let arg1 = self.registers[x as usize];
        let arg2 = self.registers[y as usize];

        let (val, borrow) = arg1.overflowing_sub(arg2);

        self.registers[x as usize] = val;
        // In chip-8 0xf register is the flag or the status flag for overflow

        self.registers[0xF] = (!borrow) as u8; // 1 if true 0 if false
    }
    /// 8XY6
    pub(super) fn right_shift(&mut self, x: u8, _y: u8) {
        let val = self.registers[x as usize];

        let bit = val & 0x1;
        self.registers[x as usize] = val >> 1;
        // In chip-8 0xf register is the flag or the status flag for overflow
        self.registers[0xF] = bit; // 1 if true 0 if false
    }

    ///8xy7
    pub(super) fn subtractor_yx(&mut self, x: u8, y: u8) {
        let arg1 = self.registers[x as usize];
        let arg2 = self.registers[y as usize];

        let (val, borrow) = arg2.overflowing_sub(arg1);

        self.registers[x as usize] = val;
        // In chip-8 0xf register is the flag or the status flag for overflow

        self.registers[0xF] = (!borrow) as u8; // 1 if true 0 if false
    }

    // 8xyE
    pub(super) fn left_shift(&mut self, x: u8, _y: u8) {
        let val = self.registers[x as usize];

        let bit = (val >> 7) & 0x1;
        self.registers[x as usize] = val << 1;
        // In chip-8 0xf register is the flag or the status flag for overflow
        self.registers[0xF] = bit; // 1 if true 0 if false
    }
}

#[cfg(test)]
mod tests {
    use super::super::CPU;

    #[test]
    fn shift_left() {
        let mut cpu = CPU::new();
        cpu.registers[1] = 0b1000_0001;
        cpu.left_shift(1, 0);
        assert_eq!(cpu.registers[1], 0b0000_0010);
        assert_eq!(cpu.registers[0xF], 1);
    }

    #[test]
    fn shift_right() {
        let mut cpu = CPU::new();
        cpu.registers[1] = 0b1000_0000;
        cpu.right_shift(1, 0);
        assert_eq!(cpu.registers[1], 0b0100_0000);
        assert_eq!(cpu.registers[0xF], 0);
    }

    #[test]
    fn sub_borrow() {
        let mut cpu = CPU::new();
        cpu.registers[0] = 3;
        cpu.registers[1] = 10;
        cpu.subtractor(0, 1);
        assert_eq!(cpu.registers[0], 249);
        assert_eq!(cpu.registers[0xF], 0);
    }
}
