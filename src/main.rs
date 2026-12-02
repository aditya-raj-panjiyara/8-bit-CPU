mod cpu;

use cpu::CPU;

fn main() {
    let mut cpu = CPU {
        registers: [0; 16], // 16 ggernal purpose register
        memory: [0; 4096],
        position_in_mem: 0, // PC the program couter
        // its has 16 position i.e the function go 16 level deep
        stack: [0; 16],
        stack_pointer: 0,
    };
    cpu.registers[0] = 5;
    cpu.registers[1] = 10;
    cpu.registers[2] = 10;
    cpu.registers[3] = 10;

    let mem = &mut cpu.memory;
    mem[0] = 0x80;
    mem[1] = 0x14; // opcode 0x8014: add reg1 to reg0
    mem[2] = 0x80;
    mem[3] = 0x24; // opcode 0x8024: add reg2 to reg0
    mem[4] = 0x80;
    mem[5] = 0x34; // opcode 0x8034: add reg3 to reg0

    cpu.run();
    println!("{}", cpu.registers[0]);
    assert_eq!(cpu.registers[0], 35);
}
