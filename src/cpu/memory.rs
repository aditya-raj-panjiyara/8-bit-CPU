use super::CPU;
use super::cpu::FONT_START;

impl CPU {
    /// FX29: Set I to the memory address of the 5-byte font sprite for hex digit VX (0x0..=0xF)
    pub(super) fn font_addr(&mut self, x: u8) {
        let digit = (self.registers[x as usize] & 0x0F) as u16;
        self.i = (FONT_START as u16) + digit * 5;
    }

    /// FX33: Store binary-coded decimal (BCD) representation of VX at memory[I..=I+2]
    pub(super) fn bcd(&mut self, x: u8) {
        let val = self.registers[x as usize];
        let base = self.i as usize;
        self.memory[base & 0x0FFF] = val / 100;
        self.memory[(base + 1) & 0x0FFF] = (val / 10) % 10;
        self.memory[(base + 2) & 0x0FFF] = val % 10;
    }

    /// FX55: Store registers V0..=VX into memory starting at address I
    pub(super) fn store_registers(&mut self, x: u8) {
        let base = self.i as usize;
        for idx in 0..=(x as usize) {
            self.memory[(base + idx) & 0x0FFF] = self.registers[idx];
        }
    }

    /// FX65: Load registers V0..=VX from memory starting at address I
    pub(super) fn load_registers(&mut self, x: u8) {
        let base = self.i as usize;
        for idx in 0..=(x as usize) {
            self.registers[idx] = self.memory[(base + idx) & 0x0FFF];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::CPU;
    use super::FONT_START;

    #[test]
    fn bcd_splits_digits() {
        let mut cpu = CPU::new();
        cpu.i = 0x300;
        cpu.registers[2] = 156;
        cpu.bcd(2);
        assert_eq!(&cpu.memory[0x300..0x303], &[1, 5, 6]);
    }

    #[test]
    fn store_and_load_registers() {
        let mut cpu = CPU::new();
        cpu.i = 0x400;
        cpu.registers[0] = 10;
        cpu.registers[1] = 20;
        cpu.registers[2] = 30;
        cpu.store_registers(2);

        cpu.registers[0] = 0;
        cpu.registers[1] = 0;
        cpu.registers[2] = 0;
        cpu.load_registers(2);

        assert_eq!(cpu.registers[0], 10);
        assert_eq!(cpu.registers[1], 20);
        assert_eq!(cpu.registers[2], 30);
    }

    #[test]
    fn font_addr_points_to_digit_sprite() {
        let mut cpu = CPU::new();
        cpu.registers[0] = 0xA;
        cpu.font_addr(0);
        assert_eq!(cpu.i, (FONT_START + 0xA * 5) as u16);
        // Sprite for 'A' starts with 0xF0
        assert_eq!(cpu.memory[cpu.i as usize], 0xF0);
    }
}
