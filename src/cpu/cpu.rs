pub const FONT_START: usize = 0x050;

const FONT_SET: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

// define the CPU
pub struct CPU {
    /// this is normally refered as *program_conuter* but to make it obiovous we are calling it *position_in_mem*
    pub position_in_mem: usize,
    /// this repersent 4kb i.e *4096 bytes* of RAM which is 0x1000 in hexadecimal (the address 0x000 to 0xfff )
    pub memory: [u8; 0x1000],
    pub registers: [u8; 16],
    // index register
    pub i: u16,
    pub stack: [u16; 16],
    pub stack_pointer: usize,
    pub display: [bool; 64 * 32],
    pub delay_timer: u8,
    pub sound_timer: u8,
    pub keys: [bool; 16],
}

impl CPU {
    pub(crate) fn new() -> Self {
        let mut memory = [0; 4096];
        memory[FONT_START..FONT_START + FONT_SET.len()].copy_from_slice(&FONT_SET);

        CPU {
            registers: [0; 16], // 16 gernal purpose register
            memory,
            position_in_mem: 0x200, // PC the program couter
            // its has 16 position i.e the function go 16 level deep
            stack: [0; 16],
            i: 0,
            stack_pointer: 0,
            display: [false; 64 * 32],
            delay_timer: 0,
            sound_timer: 0,
            keys: [false; 16],
        }
    }

    pub fn load_rom(&mut self, rom: &[u8]) {
        let start = 0x200;
        let end = start + rom.len();
        assert!(end <= self.memory.len(), "ROM is too large for 4KB memory");
        self.memory[start..end].copy_from_slice(rom);
    }

    /// Decrement delay and sound timers at 60 Hz.
    pub fn tick_timers(&mut self) {
        if self.delay_timer > 0 {
            self.delay_timer -= 1;
        }
        if self.sound_timer > 0 {
            self.sound_timer -= 1;
        }
    }
}
