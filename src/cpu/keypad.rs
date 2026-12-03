use super::CPU;

impl CPU {
    /// EX9E: Skip next instruction if key VX is pressed
    pub(super) fn skip_if_key_pressed(&mut self, x: u8) {
        let key = (self.registers[x as usize] & 0x0F) as usize;
        if self.keys[key] {
            self.position_in_mem += 2;
        }
    }

    /// EXA1: Skip next instruction if key VX is NOT pressed
    pub(super) fn skip_if_key_not_pressed(&mut self, x: u8) {
        let key = (self.registers[x as usize] & 0x0F) as usize;
        if !self.keys[key] {
            self.position_in_mem += 2;
        }
    }

    /// FX0A: Block until any key is pressed, then store its index (0x0..=0xF) in VX
    pub(super) fn wait_for_key(&mut self, x: u8) {
        if let Some(key) = self.keys.iter().position(|&pressed| pressed) {
            self.registers[x as usize] = key as u8;
        } else {
            // Re-run this instruction on the next step until a key is pressed
            self.position_in_mem -= 2;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::CPU;

    #[test]
    fn skip_on_key_state() {
        let mut cpu = CPU::new();
        cpu.registers[0] = 0x5;
        cpu.keys[0x5] = true;
        cpu.load_rom(&[
            0xE0, 0x9E, // skip if key V0 pressed -> should skip
            0x00, 0x00, // skipped
            0xE0, 0xA1, // skip if key V0 not pressed -> should NOT skip
        ]);

        cpu.step();
        assert_eq!(cpu.position_in_mem, 0x204);

        cpu.step();
        assert_eq!(cpu.position_in_mem, 0x206);
    }

    #[test]
    fn wait_for_key_blocks_then_stores() {
        let mut cpu = CPU::new();
        cpu.load_rom(&[0xF3, 0x0A]); // FX0A: wait for key into V3

        // No key pressed -> PC stays at 0x200
        cpu.step();
        assert_eq!(cpu.position_in_mem, 0x200);

        // Press key 0xB -> stores 0xB in V3 and advances PC
        cpu.keys[0xB] = true;
        cpu.step();
        assert_eq!(cpu.registers[3], 0xB);
        assert_eq!(cpu.position_in_mem, 0x202);
    }
}
