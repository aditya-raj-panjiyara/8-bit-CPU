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
    pub fn run(&mut self) {
        loop {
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
                    todo!("clear the screen")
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
                (0xB, _, _, _) => self.position_in_mem = (nnn + self.registers[0] as u16) as usize,
                (0xC, _, _, _) => self.random(x, nn),
                _ => todo!("implment the rest of the functions here too"),
            }
        }
    }
}
