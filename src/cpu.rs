//! Emulates the CPU.

use crate::opcode::{Opcode, get_opcode};
use std::ops::Add;

/// An instance of a CPU.
pub struct Cpu {
    /// Register A.
    pub register_a: u8,
    /// Register X.
    pub register_x: u8,
    /// Register Y.
    pub register_y: u8,
    /// Tracks the current CPU status.
    pub status: u8,
    /// Tracks the current program counter.
    /// Emulates the program counter register.
    pub program_counter: u16,
    /// The currently loaded memory that can be accessed.
    memory: [u8; 0xFFFF],
    /// Tracks whether the program is running.
    /// Can be set to false to stop execution.
    pub running: bool,
}

impl Default for Cpu {
    #[allow(clippy::large_stack_arrays)]
    fn default() -> Self {
        Self {
            register_a: 0,
            register_x: 0,
            register_y: 0,
            status: 0,
            program_counter: 0,
            memory: [0; 0xFFFF],
            running: false,
        }
    }
}

impl Cpu {
    /// Creates a new instance.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads a single byte from memory at the given address.
    #[must_use]
    pub fn mem_read(&self, addr: u16) -> u8 {
        self.memory[addr as usize]
    }

    /// Reads 2 bytes from memory at the given address.
    /// Swaps bytes as NES uses Little-Endian addressing.
    pub fn mem_read_u16(&mut self, pos: u16) -> u16 {
        let lo = self.mem_read(pos);
        let hi = self.mem_read(pos + 1);
        u16::from_le_bytes([lo, hi])
    }

    /// Writes a single byte to memory at the given address.
    pub fn mem_write(&mut self, addr: u16, data: u8) {
        self.memory[addr as usize] = data;
    }

    /// Writes 2 bytes to memory at the given address.
    /// Swaps bytes as NES uses Little-Endian addressing.
    pub fn mem_write_u16(&mut self, pos: u16, data: u16) {
        let hi = (data >> 8) as u8;
        let lo = (data & 0xff) as u8;
        self.mem_write(pos, lo);
        self.mem_write(pos + 1, hi);
    }

    /// Sets [status] based on the passed in result.
    pub fn update_zero_and_negative_flags(&mut self, result: u8) {
        if result == 0 {
            self.status |= 0b0000_0010;
        } else {
            self.status &= 0b1111_1101;
        }

        if result & 0b1000_0000 != 0 {
            self.status |= 0b1000_0000;
        } else {
            self.status &= 0b0111_1111;
        }
    }

    /// Loads a program into memory.
    pub fn load(&mut self, program: &[u8]) {
        self.memory[0x8000..(0x8000 + program.len())].copy_from_slice(program);
        self.mem_write_u16(0xFFFC, 0x8000);
    }

    /// Resets the state of all registers and sets the
    /// [`program_counter`] to the 2-byte value stored at 0xFFFC.
    pub fn reset(&mut self) {
        self.register_a = 0;
        self.register_x = 0;
        self.status = 0;

        self.program_counter = self.mem_read_u16(0xFFFC);
    }

    /// Runs the currently loaded program instruction by instruction until a break.
    ///
    /// # Panics
    /// Unknown instructions will force the program to panic.
    pub fn run(&mut self) {
        self.running = true;
        while self.running {
            let opcode_byte = self.mem_read(self.program_counter);
            self.program_counter += 1;

            let opcode = get_opcode(opcode_byte);
            opcode.run(self);
            self.program_counter += opcode.byte_offset();
        }
    }

    /// Loads a program into memory and then immediately runs it.
    pub fn load_and_run(&mut self, program: &[u8]) {
        self.load(program);
        self.reset();
        self.run();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::opcode::*;

    #[test]
    fn test_lda_immediate_load_data() {
        let mut cpu = Cpu::new();
        cpu.load_and_run(&[LDA_IMM.code, 0x05, BRK.code]);
        assert_eq!(cpu.register_a, 0x05);
        assert_eq!(cpu.status, 0b0000_0000);
    }

    #[test]
    fn test_lda_zero_flag() {
        let mut cpu = Cpu::new();
        cpu.load_and_run(&[LDA_IMM.code, 0x00, BRK.code]);
        assert_eq!(cpu.register_a, 0x00);
        assert_eq!(cpu.status, 0b0000_0010);
    }

    #[test]
    fn test_lda_from_memory() {
        let mut cpu = Cpu::new();
        cpu.mem_write(0x10, 0x55);
        cpu.load_and_run(&[LDA_ZER.code, 0x10, BRK.code]);

        assert_eq!(cpu.register_a, 0x55);
    }

    #[test]
    fn test_tax_move_a_to_x() {
        let mut cpu = Cpu::new();
        cpu.load(&[TAX.code, BRK.code]);
        cpu.reset();
        cpu.register_a = 0xA0;
        cpu.run();

        assert_eq!(cpu.register_x, 0xA0);
    }

    #[test]
    fn test_inx_add() {
        let mut cpu = Cpu::new();
        cpu.load(&[INX.code, BRK.code]);
        cpu.reset();
        cpu.register_x = 0xDA;
        cpu.run();

        assert_eq!(cpu.register_x, 0xDB);
    }

    #[test]
    fn test_inx_overflow() {
        let mut cpu = Cpu::new();
        cpu.load(&[INX.code, INX.code, BRK.code]);
        cpu.reset();
        cpu.register_x = 0xFF;
        cpu.run();

        assert_eq!(cpu.register_x, 0x01);
    }

    #[test]
    fn test_5_ops_working_together() {
        let mut cpu = Cpu::new();
        cpu.load_and_run(&[LDA_IMM.code, 0xC0, TAX.code, INX.code, BRK.code]);

        assert_eq!(cpu.register_x, 0xC1);
    }
}
