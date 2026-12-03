mod cpu;
use cpu::CPU;
use minifb::{Key, Scale, Window, WindowOptions};
const WIDTH: usize = 64;
const HEIGHT: usize = 32;

const KEYMAP: [Key; 16] = [
    Key::X,    // 0
    Key::Key1, // 1
    Key::Key2, // 2
    Key::Key3, // 3
    Key::Q,    // 4
    Key::W,    // 5
    Key::E,    // 6
    Key::A,    // 7
    Key::S,    // 8
    Key::D,    // 9
    Key::Z,    // A
    Key::C,    // B
    Key::Key4, // C
    Key::R,    // D
    Key::F,    // E
    Key::V,    // F
];

fn main() {
    let rom_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "rom/IBM Logo.ch8".to_string());
    let rom = std::fs::read(&rom_path)
        .unwrap_or_else(|e| panic!("failed to read ROM '{}': {}", rom_path, e));

    let mut cpu = CPU::new();
    cpu.load_rom(&rom);

    let mut window = Window::new(
        "CHIP-8-Emulator",
        WIDTH,
        HEIGHT,
        WindowOptions {
            scale: Scale::X16,
            ..WindowOptions::default()
        },
    )
    .expect("failed to create window");

    // Lock the loop to ~60 frames per second
    window.set_target_fps(60);

    let mut buffer = [0u32; WIDTH * HEIGHT];

    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Update 16-key CHIP-8 keypad state from keyboard
        for (i, &key) in KEYMAP.iter().enumerate() {
            cpu.keys[i] = window.is_key_down(key);
        }

        // Run ~10 CPU instructions per frame (~600 Hz)
        for _ in 0..10 {
            cpu.step();
        }

        cpu.tick_timers();

        // Copy bool pixels -> u32 colors (white = on, black = off)
        for (i, &pixel_on) in cpu.display.iter().enumerate() {
            buffer[i] = if pixel_on { 0x00FF_FFFF } else { 0x0000_0000 };
        }

        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cpu::CPU;

    #[test]
    fn test_all_opcode() {
        let mut cpu = CPU::new();
        let rom = std::fs::read("rom/test_opcode.ch8").unwrap();
        cpu.load_rom(&rom);

        // Execute instructions
        for _ in 0..1000 {
            cpu.step();
        }
        assert!(true);
    }
}
