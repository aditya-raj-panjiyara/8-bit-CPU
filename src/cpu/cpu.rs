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
}

impl CPU {
    pub(crate) fn new() -> Self {
        CPU {
            registers: [0; 16], // 16 gernal purpose register
            memory: [0; 4096],
            position_in_mem: 0x200, // PC the program couter
            // its has 16 position i.e the function go 16 level deep
            stack: [0; 16],
            i: 0,
            stack_pointer: 0,
            display: [false; 64 * 32],
        }
    }

    pub fn load_rom(&mut self, rom: &[u8]) {
        let start = 0x200;
        let end = start + rom.len();
        assert!(end <= self.memory.len(), "ROM is too large for 4KB memory");
        self.memory[start..end].copy_from_slice(rom);
    }
}
