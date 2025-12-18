//! Defines the different addressing modes available for instructions.

use crate::cpu::Cpu;

/// Describes how an operation reads a value.
#[derive(Debug, PartialEq)]
pub enum AddressingMode {
    /// Operate directly upon the accumulator.
    Accumulator,
    /// A byte relative offset added to the program counter if true.
    Relative,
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
    /// A 2 byte address which identifies the location of the least
    /// significant byte of another 2 byte address which is the real
    /// target of the instruction.
    Indirect,
    /// A 2 byte address with the X register added.
    /// Identifies an address where the actual target is.
    IndirectX,
    /// A 2 byte address with the Y register added.
    /// Identifies an address where the actual target is.
    IndirectY,
    /// No addressing needed, will cause a panic if used.
    Implied,
}

impl AddressingMode {
    /// Indicates the offset needed after getting the address.
    pub fn byte_offset(&self) -> u16 {
        match self {
            AddressingMode::Immediate
            | AddressingMode::ZeroPage
            | AddressingMode::ZeroPageX
            | AddressingMode::ZeroPageY
            | AddressingMode::IndirectX
            | AddressingMode::IndirectY
            | AddressingMode::Relative => 1,
            AddressingMode::Absolute
            | AddressingMode::AbsoluteX
            | AddressingMode::AbsoluteY
            | AddressingMode::Indirect => 2,
            AddressingMode::Accumulator | AddressingMode::Implied => 0,
        }
    }

    /// Gets the correct address from the CPU.
    pub fn get_operand_address(&self, cpu: &mut Cpu) -> u16 {
        match self {
            AddressingMode::Accumulator => todo!(),
            AddressingMode::Relative => todo!(),
            AddressingMode::Immediate => cpu.program_counter,
            AddressingMode::ZeroPage => u16::from(cpu.mem_read(cpu.program_counter)),
            AddressingMode::Absolute => cpu.mem_read_u16(cpu.program_counter),
            AddressingMode::ZeroPageX => {
                let pos = cpu.mem_read(cpu.program_counter);
                u16::from(pos.wrapping_add(cpu.register_x))
            }
            AddressingMode::ZeroPageY => {
                let pos = cpu.mem_read(cpu.program_counter);
                u16::from(pos.wrapping_add(cpu.register_y))
            }
            AddressingMode::AbsoluteX => {
                let base = cpu.mem_read_u16(cpu.program_counter);
                base.wrapping_add(u16::from(cpu.register_x))
            }
            AddressingMode::AbsoluteY => {
                let base = cpu.mem_read_u16(cpu.program_counter);
                base.wrapping_add(u16::from(cpu.register_y))
            }
            AddressingMode::Indirect => todo!(),
            AddressingMode::IndirectX => {
                let base = cpu.mem_read(cpu.program_counter);

                let ptr: u8 = base.wrapping_add(cpu.register_x);
                let lo = cpu.mem_read(u16::from(ptr));
                let hi = cpu.mem_read(u16::from(ptr.wrapping_add(1)));
                u16::from_le_bytes([hi, lo])
            }
            AddressingMode::IndirectY => {
                let base = cpu.mem_read(cpu.program_counter);

                let lo = cpu.mem_read(u16::from(base));
                let hi = cpu.mem_read(u16::from(base.wrapping_add(1)));
                let deref_base = u16::from_le_bytes([hi, lo]);
                deref_base.wrapping_add(u16::from(cpu.register_y))
            }
            AddressingMode::Implied => {
                panic!("mode {self:?} is not supported");
            }
        }
    }
}
