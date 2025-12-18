//! Defines the available opcodes.

use crate::cpu::Cpu;

mod addressing_mode;
mod instruction;

use addressing_mode::AddressingMode;
use instruction::Instruction;

/// Generates a list of opcodes and a static table
/// to reference them.
macro_rules! opcodes {
    (
        $(
            $name:ident,
            $code:expr,
            $instruction:ident,
            $mode:ident
        );+ $(;)?
    ) => {
        $(
            pub const $name: Opcode = Opcode {
                code: $code,
                instruction: Instruction::$instruction,
                mode: AddressingMode::$mode,
            };
        )+

        pub const DECODE_TABLE: [&'static Opcode; 256] = {
            let mut table = [&ILLEGAL; 256];

            $(
                table[$code as usize] = &$name;
            )+

            table
        };
    };
}

/// Describes a single opcode.
#[derive(Debug, PartialEq)]
pub struct Opcode {
    /// The byte for this opcode.
    pub code: u8,
    /// The [`Instruction`] for this opcode.
    pub instruction: Instruction,
    /// The [`AddressingMode`] for this opcode.
    pub mode: AddressingMode,
}

impl Opcode {
    /// Runs the instruction.
    ///
    /// # Panic
    /// Panics on illegal instructions.
    pub fn run(&self, cpu: &mut Cpu) {
        match self.instruction {
            Instruction::BRK => {
                cpu.running = false;
            }
            Instruction::INX => {
                cpu.register_x = cpu.register_x.wrapping_add(1);
                cpu.update_zero_and_negative_flags(cpu.register_x);
            }
            Instruction::LDA => {
                let addr = self.mode.get_operand_address(cpu);
                let value = cpu.mem_read(addr);

                cpu.register_a = value;
                cpu.update_zero_and_negative_flags(cpu.register_a);
            }
            Instruction::STA => {
                let addr = self.mode.get_operand_address(cpu);
                cpu.mem_write(addr, cpu.register_a);
            }
            Instruction::TAX => {
                cpu.register_x = cpu.register_a;
                cpu.update_zero_and_negative_flags(cpu.register_x);
            }
            Instruction::ILL => {
                panic!("Illegal instruction");
            }
            _ => todo!(),
        }
    }

    /// Returns the offset for the program counter.
    /// This does not include the original byte of the instruction.
    pub fn byte_offset(&self) -> u16 {
        self.mode.byte_offset()
    }
}

opcodes! {
    BRK,       0x00, BRK, Implied;
    INX,       0xE8, INX, Implied;
    LDA_IMM,   0xA9, LDA, Immediate;
    LDA_ZER,   0xA5, LDA, ZeroPage;
    LDA_ZER_X, 0xB5, LDA, ZeroPageX;
    LDA_ABS,   0xAD, LDA, Absolute;
    LDA_ABS_X, 0xBD, LDA, AbsoluteX;
    LDA_ABS_Y, 0xB9, LDA, AbsoluteY;
    LDA_IND_X, 0xA1, LDA, IndirectX;
    LDA_IND_Y, 0xB1, LDA, IndirectY;
    STA_ZER,   0x85, STA, ZeroPage;
    STA_ZER_X, 0x95, STA, ZeroPageX;
    STA_ABS,   0x8D, STA, Absolute;
    STA_ABS_X, 0x9D, STA, AbsoluteX;
    STA_ABS_Y, 0x99, STA, AbsoluteY;
    STA_IND_X, 0x81, STA, IndirectX;
    STA_IND_Y, 0x91, STA, IndirectY;
    TAX,       0xAA, TAX, Implied;
    ILLEGAL,   0xFF, ILL, Implied;
}

/// Returns an opcode from a byte instruction.
pub fn get_opcode(byte: u8) -> &'static Opcode {
    DECODE_TABLE[byte as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_opcode() {
        assert_eq!(get_opcode(BRK.code), &BRK);
        assert_eq!(get_opcode(INX.code), &INX);
        assert_eq!(get_opcode(LDA_IMM.code), &LDA_IMM);
        assert_eq!(get_opcode(LDA_ZER.code), &LDA_ZER);
        assert_eq!(get_opcode(LDA_ZER_X.code), &LDA_ZER_X);
        assert_eq!(get_opcode(LDA_ABS.code), &LDA_ABS);
        assert_eq!(get_opcode(LDA_ABS_X.code), &LDA_ABS_X);
        assert_eq!(get_opcode(LDA_ABS_Y.code), &LDA_ABS_Y);
        assert_eq!(get_opcode(LDA_IND_X.code), &LDA_IND_X);
        assert_eq!(get_opcode(LDA_IND_Y.code), &LDA_IND_Y);
        assert_eq!(get_opcode(STA_ZER.code), &STA_ZER);
        assert_eq!(get_opcode(STA_ZER_X.code), &STA_ZER_X);
        assert_eq!(get_opcode(STA_ABS.code), &STA_ABS);
        assert_eq!(get_opcode(STA_ABS_X.code), &STA_ABS_X);
        assert_eq!(get_opcode(STA_ABS_Y.code), &STA_ABS_Y);
        assert_eq!(get_opcode(STA_IND_X.code), &STA_IND_X);
        assert_eq!(get_opcode(STA_IND_Y.code), &STA_IND_Y);
        assert_eq!(get_opcode(TAX.code), &TAX);

        assert_eq!(get_opcode(ILLEGAL.code), &ILLEGAL);
        assert_eq!(get_opcode(0xFE), &ILLEGAL);
    }

    #[test]
    fn test_brk() {
        let mut cpu = Cpu::new();
        cpu.running = true;
        BRK.run(&mut cpu);
        assert!(!cpu.running);
    }

    #[test]
    fn test_inx() {
        let mut cpu = Cpu::new();
        INX.run(&mut cpu);
        assert_eq!(cpu.register_x, 0x01);

        cpu.register_x = 0xDA;
        INX.run(&mut cpu);
        assert_eq!(cpu.register_x, 0xDB);

        cpu.register_x = 0xFF;
        INX.run(&mut cpu);
        assert_eq!(cpu.register_x, 0x00);
    }

    #[test]
    fn test_tax() {
        let mut cpu = Cpu::new();
        cpu.register_a = 0xA0;
        TAX.run(&mut cpu);
        assert_eq!(cpu.register_x, 0xA0);
    }
}
