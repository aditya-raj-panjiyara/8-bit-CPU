use super::CPU;

impl CPU {
    /// CXNN: VX = random_byte & NN
    pub(super) fn random(&mut self, x: u8, nn: u8) {
        let r: u8 = rand::random();
        self.registers[x as usize] = r & nn;
    }
}
