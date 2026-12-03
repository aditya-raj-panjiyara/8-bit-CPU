# A CHIP-8 emulator written in rust.
This is an CHIP-8 emulator in RusT made as an educational project created just as an experiment to dive into systems programming. This is started as a project with the book **Rust in action** by Tim McNamara started with understanting of the 4 opcode and  of how the instruction are just number then took it expanded into all 35 opcode with the help of the [blog by toni sagrista](https://tonisagrista.com/blog/2021/chip8-spec/#instruction-set) and [Mastering CHIP‐8](https://github.com/mattmikolay/chip-8/wiki/Mastering-CHIP%e2%80%908#drawing-sprites-to-the-screen).

## Op code supported
| Opcode | What it does |
| --- | --- |
| `00E0` | Clear the screen |
| `00EE` | Return from subroutine |
| `1NNN` | Jump to address `NNN` |
| `2NNN` | Call subroutine at `NNN` |
| `BNNN` | Jump to `(NNN + V0) & 0x0FFF` |
| `3XNN` | Skip next instruction if `VX == NN` |
| `4XNN` | Skip next instruction if `VX != NN` |
| `5XY0` | Skip next instruction if `VX == VY` |
| `9XY0` | Skip next instruction if `VX != VY` 
| `6XNN` | `VX = NN` |
| `7XNN` | `VX = VX.wrapping_add(NN)` (doesn't touch `VF`) |
| `CXNN` | `VX = random_byte & NN` |
| `8XY0` | `VX = VY` |
| `8XY1` | `VX \|= VY` |
| `8XY2` | `VX &= VY` |
| `8XY3` | `VX ^= VY` |
| `8XY4` | `VX += VY`; `VF = 1` on carry |
| `8XY5` | `VX -= VY`; `VF = 1` if no borrow |
| `8XY6` | `VX >>= 1`; `VF` = shifted-out bit |
| `8XY7` | `VX = VY - VX`; `VF = 1` if no borrow |
| `8XYE` | `VX <<= 1`; `VF` = shifted-out bit |
| `ANNN` | `I = NNN` |
| `DXYN` | Draw `N`-byte sprite from `memory[I..I+N]` at `(VX, VY)`; `VF = 1` on collision |
| `FX1E` | `I = I.wrapping_add(VX)` |
| `FX29` | `I` = address of built-in font sprite for digit `VX` (`0x0`–`0xF`) |
| `FX33` | Store BCD digits of `VX` at `memory[I..=I+2]` |
| `FX55` | Store `V0..=VX` into `memory[I..=I+X]` |
| `FX65` | Load `V0..=VX` from `memory[I..=I+X]` |
| `FX07` | `VX = delay_timer` |
| `FX15` | `delay_timer = VX` |
| `FX18` | `sound_timer = VX` |
| `EX9E` | Skip next instruction if key `VX` is pressed |
| `EXA1` | Skip next instruction if key `VX` is not pressed |
| `FX0A` | Wait for a key press and store its index in `VX` |


## How can you run it?
If you want to run it you just need rust installed on your machine with cargo.

```bash
cargo run 
```

If you see a window open with the IBM logo then its is working fine.

## Testing
I have made a testing suite for some function it is not complete for every method but all the fuctionality is checked and made according to the spec for the listed opcodes For that, I am using the ROM created by toni sagrista which you can find [here](https://github.com/corax89/chip8-test-rom) provided by [corax89](https://github.com/corax89).

## Refrences
- Rust in action by Tim McNamara
- [Blog by toni sagrista](https://tonisagrista.com/blog/2021/chip8-spec/#instruction-set)
- [Mastering CHIP‐8](https://github.com/mattmikolay/chip-8/wiki/Mastering-CHIP%e2%80%908#drawing-sprites-to-the-screen)
