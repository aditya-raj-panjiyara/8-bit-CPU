use super::CPU;

pub const WIDTH: usize = 64;
pub const HEIGHT: usize = 32;

impl CPU {
    /// DXYN: Draw an N-byte sprite from memory[I..I+N] at (VX, VY)
    pub(super) fn draw(&mut self, x: u8, y: u8, n: u8) {
        let x_start = (self.registers[x as usize] as usize) % WIDTH;
        let y_start = (self.registers[y as usize] as usize) % HEIGHT;

        self.registers[0xF] = 0;

        for row in 0..(n as usize) {
            let py = y_start + row;
            if py >= HEIGHT {
                break; // clip bottom edge
            }

            let addr = (self.i as usize + row) & 0x0FFF;
            let sprite_byte = self.memory[addr];

            for col in 0..8 {
                let px = x_start + col;
                if px >= WIDTH {
                    break; // clip right edge
                }

                // Read bit from left (bit 7) to right (bit 0)
                let sprite_pixel = (sprite_byte >> (7 - col)) & 1;
                if sprite_pixel == 1 {
                    let idx = py * WIDTH + px;
                    if self.display[idx] {
                        self.registers[0xF] = 1; // collision!
                    }
                    self.display[idx] ^= true;
                }
            }
        }
    }
}
