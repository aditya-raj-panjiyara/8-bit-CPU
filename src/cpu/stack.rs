use std::panic;

use super::CPU;

impl CPU {
    pub(super) fn call(&mut self, addr: u16) {
        let sp = self.stack_pointer;
        let stack = &mut self.stack;

        if sp > stack.len() {
            panic!("Stack overflow")
        }

        self.stack[sp] = self.position_in_mem as u16;
        self.stack_pointer += 1;
        self.position_in_mem = addr as usize;
    }

    pub(super) fn ret(&mut self) {
        if self.stack_pointer == 0 {
            panic!("Stack underflow")
        };

        self.stack_pointer -= 1;
        let addr = self.stack[self.stack_pointer] as usize;
        self.position_in_mem = addr;
    }
}
