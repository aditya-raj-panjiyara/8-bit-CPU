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

            // execute
            match (c, x, y, d) {
                (0, 0, 0, 0) => {
                    return;
                }
                (0, 0, 0xE, 0xE) => self.ret(),
                (0x2, _, _, _) => self.call(nnn),
                (0x8, _, _, 0x4) => self.adder(x, y),
                _ => todo!("implment the rest of the functions here too"),
            }
        }
    }
}
