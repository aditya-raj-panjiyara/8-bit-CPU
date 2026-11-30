// define the CPU
pub struct CPU {
    /// this is normally refered as *program_conuter* but to make it obiovous we are calling it *position_in_mem*
    pub position_in_mem: usize,
    /// this repersent 4kb i.e *4096 bytes* of RAM which is 0x1000 in hexadecimal
    pub memory: [u8; 0x1000],
    pub registers: [u8; 16],
    pub stack: [u16; 16],
    pub stack_pointer: usize,
}
