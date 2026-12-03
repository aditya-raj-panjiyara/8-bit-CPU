use super::CPU;

impl CPU {
    /// just a function to read te opcode
    fn current_opcode(&self) -> u16 {
        let p = self.position_in_mem;
        let p1 = self.memory[p] as u16;
        let p2 = self.memory[p + 1] as u16;

        (p1 << 8) | p2
    }

    /// this is what will run the main loop.
    pub fn step(&mut self) {
        // fetch
        let opcode = self.current_opcode();
        // advance
        self.position_in_mem += 2; // becuase we are so storing it in two slots

        // decode
        let c = ((opcode & 0xF000) >> 12) as u8;
        let x = ((opcode & 0x0F00) >> 8) as u8;
        let y = ((opcode & 0x00F0) >> 4) as u8;
        let d = ((opcode & 0x000F) >> 0) as u8;

        let nnn = opcode & 0x0FFF;
        let nn = (opcode & 0x00FF) as u8;

        // execute
        match (c, x, y, d) {
            (0, 0, 0, 0) => {
                return;
            }
            (0, 0, 0xE, 0) => {
                self.display.fill(false);
            }
            (0, 0, 0xE, 0xE) => self.ret(),
            (0x1, _, _, _) => self.position_in_mem = nnn as usize,
            (0x2, _, _, _) => self.call(nnn),
            (0x3, _, _, _) => {
                if self.registers[x as usize] == nn {
                    self.position_in_mem += 2
                }
            }
            (0x4, _, _, _) => {
                if self.registers[x as usize] != nn {
                    self.position_in_mem += 2
                }
            }
            (0x5, _, _, 0x0) => {
                if self.registers[x as usize] == self.registers[y as usize] {
                    self.position_in_mem += 2
                }
            }
            (0x6, _, _, _) => self.registers[x as usize] = nn,
            (0x7, _, _, _) => {
                self.registers[x as usize] = self.registers[x as usize].wrapping_add(nn);
            }
            (0x8, _, _, 0x0) => self.equ(x, y),
            (0x8, _, _, 0x1) => self.bitwise_or(x, y),
            (0x8, _, _, 0x2) => self.bitwise_and(x, y),
            (0x8, _, _, 0x3) => self.bitwise_xor(x, y),
            (0x8, _, _, 0x4) => self.adder(x, y),
            (0x8, _, _, 0x5) => self.subtractor(x, y),
            (0x8, _, _, 0x6) => self.right_shift(x, y),
            (0x8, _, _, 0x7) => self.subtractor_yx(x, y),
            (0x8, _, _, 0xE) => self.left_shift(x, y),
            (0x9, _, _, 0x0) => {
                if self.registers[x as usize] != self.registers[y as usize] {
                    self.position_in_mem += 2;
                }
            }
            (0xA, _, _, _) => self.i = nnn,
            (0xB, _, _, _) => {
                self.position_in_mem = ((nnn + self.registers[0] as u16) & 0x0FFF) as usize
            }
            (0xC, _, _, _) => self.random(x, nn),
            (0xD, _, _, _) => self.draw(x, y, d),
            (0xE, _, 0x9, 0xE) => self.skip_if_key_pressed(x),
            (0xE, _, 0xA, 0x1) => self.skip_if_key_not_pressed(x),
            (0xF, _, 0x0, 0x7) => self.registers[x as usize] = self.delay_timer,
            (0xF, _, 0x0, 0xA) => self.wait_for_key(x),
            (0xF, _, 0x1, 0x5) => self.delay_timer = self.registers[x as usize],
            (0xF, _, 0x1, 0x8) => self.sound_timer = self.registers[x as usize],
            (0xF, _, 0x1, 0xE) => {
                self.i = self.i.wrapping_add(self.registers[x as usize] as u16);
            }
            (0xF, _, 0x2, 0x9) => self.font_addr(x),
            (0xF, _, 0x3, 0x3) => self.bcd(x),
            (0xF, _, 0x5, 0x5) => self.store_registers(x),
            (0xF, _, 0x6, 0x5) => self.load_registers(x),
            _ => todo!("unimplemented opcode: {:#06X}", opcode),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CPU;

    #[test]
    fn timers_set_read_and_tick() {
        let mut cpu = CPU::new();
        cpu.load_rom(&[
            0x60, 0x05, // V0 = 5
            0xF0, 0x15, // delay_timer = V0
            0xF0, 0x18, // sound_timer = V0
            0xF1, 0x07, // V1 = delay_timer
        ]);

        cpu.step();
        cpu.step();
        cpu.step();
        assert_eq!(cpu.delay_timer, 5);
        assert_eq!(cpu.sound_timer, 5);

        cpu.tick_timers();
        cpu.step();
        assert_eq!(cpu.registers[1], 4);
        assert_eq!(cpu.sound_timer, 4);
    }

    #[test]
    fn stars_rom_runs_without_panicking() {
        let rom = std::fs::read("rom/Stars.ch8").expect("missing rom/Stars.ch8");
        let mut cpu = CPU::new();
        cpu.load_rom(&rom);
        for _ in 0..1000 {
            cpu.step();
        }
        assert!(cpu.display.iter().any(|&p| p));
    }
}
