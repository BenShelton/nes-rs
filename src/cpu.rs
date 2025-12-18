//! Emulates the CPU.

use std::ops::Add;

/// Describes how an operation reads a value.
#[derive(Debug)]
pub enum AddressingMode {
    /// A byte constant stored with the instruction.
    Immediate,
    /// A single byte address in the first page.
    ZeroPage,
    /// A [`ZeroPage`] address with the X register added.
    /// The address wraps around if greater than a single byte.
    ZeroPageX,
    /// A [`ZeroPage`] address with the Y register added.
    /// The address wraps around if greater than a single byte.
    ZeroPageY,
    /// The 2 byte memory location is used as the argument.
    Absolute,
    /// An [`Absolute`] address with the X register added.
    AbsoluteX,
    /// An [`Absolute`] address with the Y register added.
    AbsoluteY,
    /// A 2 byte address with the X register added.
    /// Identifies an address where the actual target is.
    IndirectX,
    /// A 2 byte address with the Y register added.
    /// Identifies an address where the actual target is.
    IndirectY,
    /// Unknonw addressing, will cause a panic.
    NoneAddressing,
}

impl AddressingMode {
    /// Indicates the offset needed after getting the address.
    fn byte_offset(&self) -> u16 {
        match self {
            AddressingMode::Immediate
            | AddressingMode::ZeroPage
            | AddressingMode::ZeroPageX
            | AddressingMode::ZeroPageY
            | AddressingMode::IndirectX
            | AddressingMode::IndirectY => 1,
            AddressingMode::Absolute | AddressingMode::AbsoluteX | AddressingMode::AbsoluteY => 2,
            AddressingMode::NoneAddressing => 0,
        }
    }
}

/// An instance of a CPU.
pub struct Cpu {
    /// Register A.
    register_a: u8,
    /// Register X.
    register_x: u8,
    /// Register Y.
    register_y: u8,
    /// Tracks the current CPU status.
    status: u8,
    /// Tracks the current program counter.
    /// Emulates the program counter register.
    program_counter: u16,
    /// The currently loaded memory that can be accessed.
    memory: [u8; 0xFFFF],
}

/// Opcode for LDA (Immediate)
const OPCODE_LDA_IMM: u8 = 0xA9;
/// Opcode for LDA (Zero Page)
const OPCODE_LDA_ZER: u8 = 0xA5;
/// Opcode for LDA (Zero Page X)
const OPCODE_LDA_ZER_X: u8 = 0xB5;
/// Opcode for LDA (Absolute)
const OPCODE_LDA_ABS: u8 = 0xAD;
/// Opcode for LDA (Absolute X)
const OPCODE_LDA_ABS_X: u8 = 0xBD;
/// Opcode for LDA (Absolute Y)
const OPCODE_LDA_ABS_Y: u8 = 0xB9;
/// Opcode for LDA (Indirect X)
const OPCODE_LDA_IND_X: u8 = 0xA1;
/// Opcode for LDA (Indirect Y)
const OPCODE_LDA_IND_Y: u8 = 0xB1;
/// Opcode for BRK
const OPCODE_BRK: u8 = 0x00;
/// Opcode for TAX
const OPCODE_TAX: u8 = 0xAA;
/// Opcode for INX
const OPCODE_INX: u8 = 0xE8;
/// Opcode for STA (Zero Page)
const OPCODE_STA_ZER: u8 = 0x85;
/// Opcode for STA (Zero Page X)
const OPCODE_STA_ZER_X: u8 = 0x95;
/// Opcode for STA (Absolute)
const OPCODE_STA_ABS: u8 = 0x8D;
/// Opcode for STA (Absolute X)
const OPCODE_STA_ABS_X: u8 = 0x9D;
/// Opcode for STA (Absolute Y)
const OPCODE_STA_ABS_Y: u8 = 0x99;
/// Opcode for STA (Indirect X)
const OPCODE_STA_IND_X: u8 = 0x81;
/// Opcode for STA (Indirect XY)
const OPCODE_STA_IND_Y: u8 = 0x91;

impl Cpu {
    /// Creates a new instance.
    #[allow(clippy::large_stack_arrays)]
    pub fn new() -> Self {
        Self {
            register_a: 0,
            register_x: 0,
            register_y: 0,
            status: 0,
            program_counter: 0,
            memory: [0; 0xFFFF],
        }
    }

    /// Reads a single byte from memory at the given address.
    fn mem_read(&self, addr: u16) -> u8 {
        self.memory[addr as usize]
    }

    /// Reads 2 bytes from memory at the given address.
    /// Swaps bytes as NES uses Little-Endian addressing.
    fn mem_read_u16(&mut self, pos: u16) -> u16 {
        let lo = self.mem_read(pos);
        let hi = self.mem_read(pos + 1);
        u16::from_le_bytes([lo, hi])
    }

    /// Writes a single byte to memory at the given address.
    fn mem_write(&mut self, addr: u16, data: u8) {
        self.memory[addr as usize] = data;
    }

    /// Writes 2 bytes to memory at the given address.
    /// Swaps bytes as NES uses Little-Endian addressing.
    fn mem_write_u16(&mut self, pos: u16, data: u16) {
        let hi = (data >> 8) as u8;
        let lo = (data & 0xff) as u8;
        self.mem_write(pos, lo);
        self.mem_write(pos + 1, hi);
    }

    /// Gets the correct address based on the [`AddressingMode`] of the operation.
    fn get_operand_address(&mut self, mode: &AddressingMode) -> u16 {
        match mode {
            AddressingMode::Immediate => self.program_counter,

            AddressingMode::ZeroPage => u16::from(self.mem_read(self.program_counter)),

            AddressingMode::Absolute => self.mem_read_u16(self.program_counter),

            AddressingMode::ZeroPageX => {
                let pos = self.mem_read(self.program_counter);
                u16::from(pos.wrapping_add(self.register_x))
            }
            AddressingMode::ZeroPageY => {
                let pos = self.mem_read(self.program_counter);
                u16::from(pos.wrapping_add(self.register_y))
            }

            AddressingMode::AbsoluteX => {
                let base = self.mem_read_u16(self.program_counter);
                base.wrapping_add(u16::from(self.register_x))
            }
            AddressingMode::AbsoluteY => {
                let base = self.mem_read_u16(self.program_counter);
                base.wrapping_add(u16::from(self.register_y))
            }

            AddressingMode::IndirectX => {
                let base = self.mem_read(self.program_counter);

                let ptr: u8 = base.wrapping_add(self.register_x);
                let lo = self.mem_read(u16::from(ptr));
                let hi = self.mem_read(u16::from(ptr.wrapping_add(1)));
                u16::from_le_bytes([hi, lo])
            }
            AddressingMode::IndirectY => {
                let base = self.mem_read(self.program_counter);

                let lo = self.mem_read(u16::from(base));
                let hi = self.mem_read(u16::from(base.wrapping_add(1)));
                let deref_base = u16::from_le_bytes([hi, lo]);
                deref_base.wrapping_add(u16::from(self.register_y))
            }

            AddressingMode::NoneAddressing => {
                panic!("mode {mode:?} is not supported");
            }
        }
    }

    /// Performs an LDA instruction.
    fn lda(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        let value = self.mem_read(addr);

        self.register_a = value;
        self.update_zero_and_negative_flags(self.register_a);
        self.program_counter += mode.byte_offset();
    }

    /// Performs an INX instruction.
    fn inx(&mut self) {
        self.register_x = self.register_x.wrapping_add(1);
        self.update_zero_and_negative_flags(self.register_x);
    }

    /// Performs a TAX instruction.
    fn tax(&mut self) {
        self.register_x = self.register_a;
        self.update_zero_and_negative_flags(self.register_x);
    }

    /// Performs an STA instruction.
    fn sta(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        self.mem_write(addr, self.register_a);
        self.program_counter += mode.byte_offset();
    }

    /// Sets [status] based on the passed in result.
    fn update_zero_and_negative_flags(&mut self, result: u8) {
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
    pub fn run(&mut self) {
        loop {
            let opscode = self.mem_read(self.program_counter);
            self.program_counter += 1;

            match opscode {
                OPCODE_LDA_IMM => self.lda(&AddressingMode::Immediate),
                OPCODE_LDA_ZER => self.lda(&AddressingMode::ZeroPage),
                OPCODE_LDA_ABS => self.lda(&AddressingMode::Absolute),
                OPCODE_INX => self.inx(),
                OPCODE_TAX => self.tax(),
                OPCODE_STA_ZER => self.sta(&AddressingMode::ZeroPage),
                OPCODE_STA_ZER_X => self.sta(&AddressingMode::ZeroPageX),
                OPCODE_BRK => {
                    return;
                }
                _ => todo!(),
            }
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

    #[test]
    fn test_lda_immediate_load_data() {
        let mut cpu = Cpu::new();
        cpu.load_and_run(&[OPCODE_LDA_IMM, 0x05, OPCODE_BRK]);
        assert_eq!(cpu.register_a, 0x05);
        assert_eq!(cpu.status, 0b0000_0000);
    }

    #[test]
    fn test_lda_zero_flag() {
        let mut cpu = Cpu::new();
        cpu.load_and_run(&[OPCODE_LDA_IMM, 0x00, OPCODE_BRK]);
        assert_eq!(cpu.register_a, 0x00);
        assert_eq!(cpu.status, 0b0000_0010);
    }

    #[test]
    fn test_lda_from_memory() {
        let mut cpu = Cpu::new();
        cpu.mem_write(0x10, 0x55);
        cpu.load_and_run(&[OPCODE_LDA_ZER, 0x10, OPCODE_BRK]);

        assert_eq!(cpu.register_a, 0x55);
    }

    #[test]
    fn test_tax_move_a_to_x() {
        let mut cpu = Cpu::new();
        cpu.load(&[OPCODE_TAX, OPCODE_BRK]);
        cpu.reset();
        cpu.register_a = 0xA0;
        cpu.run();

        assert_eq!(cpu.register_x, 0xA0);
    }

    #[test]
    fn test_inx_add() {
        let mut cpu = Cpu::new();
        cpu.load(&[OPCODE_INX, OPCODE_BRK]);
        cpu.reset();
        cpu.register_x = 0xDA;
        cpu.run();

        assert_eq!(cpu.register_x, 0xDB);
    }

    #[test]
    fn test_inx_overflow() {
        let mut cpu = Cpu::new();
        cpu.load(&[OPCODE_INX, OPCODE_INX, OPCODE_BRK]);
        cpu.reset();
        cpu.register_x = 0xFF;
        cpu.run();

        assert_eq!(cpu.register_x, 0x01);
    }

    #[test]
    fn test_5_ops_working_together() {
        let mut cpu = Cpu::new();
        cpu.load_and_run(&[OPCODE_LDA_IMM, 0xc0, OPCODE_TAX, OPCODE_INX, OPCODE_BRK]);

        assert_eq!(cpu.register_x, 0xC1);
    }
}
