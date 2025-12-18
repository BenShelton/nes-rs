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
    ADC_IMM,   0x69, ADC, Immediate;
    ADC_ZER,   0x65, ADC, ZeroPage;
    ADC_ZER_X, 0x75, ADC, ZeroPageX;
    ADC_ABS,   0x6D, ADC, Absolute;
    ADC_ABS_X, 0x7D, ADC, AbsoluteX;
    ADC_ABS_Y, 0x79, ADC, AbsoluteY;
    ADC_IND_X, 0x61, ADC, IndirectX;
    ADC_IND_Y, 0x71, ADC, IndirectY;
    AND_IMM,   0x29, AND, Immediate;
    AND_ZER,   0x25, AND, ZeroPage;
    AND_ZER_X, 0x35, AND, ZeroPageX;
    AND_ABS,   0x2D, AND, Absolute;
    AND_ABS_X, 0x3D, AND, AbsoluteX;
    AND_ABS_Y, 0x39, AND, AbsoluteY;
    AND_IND_X, 0x21, AND, IndirectX;
    AND_IND_Y, 0x31, AND, IndirectY;
    ASL_ACC,   0x0A, ASL, Accumulator;
    ASL_ZER,   0x06, ASL, ZeroPage;
    ASL_ZER_X, 0x16, ASL, ZeroPageX;
    ASL_ABS,   0x0E, ASL, Absolute;
    ASL_ABS_X, 0x1E, ASL, AbsoluteX;
    BCC,       0x90, BCC, Relative;
    BCS,       0xB0, BCS, Relative;
    BEQ,       0xF0, BEQ, Relative;
    BIT_ZER,   0x24, BIT, ZeroPage;
    BIT_ABS,   0x2C, BIT, Absolute;
    BMI,       0x30, BMI, Relative;
    BNE,       0xD0, BNE, Relative;
    BPL,       0x10, BPL, Relative;
    BRK,       0x00, BRK, Implied;
    BVC,       0x50, BVC, Relative;
    BVS,       0x70, BVS, Relative;
    CLC,       0x18, CLC, Implied;
    CLD,       0xD8, CLD, Implied;
    CLI,       0x58, CLI, Implied;
    CLV,       0xB8, CLV, Implied;
    CMP_IMM,   0xC9, CMP, Immediate;
    CMP_ZER,   0xC5, CMP, ZeroPage;
    CMP_ZER_X, 0xD5, CMP, ZeroPageX;
    CMP_ABS,   0xCD, CMP, Absolute;
    CMP_ABS_X, 0xDD, CMP, AbsoluteX;
    CMP_ABS_Y, 0xD9, CMP, AbsoluteY;
    CMP_IND_X, 0xC1, CMP, IndirectX;
    CMP_IND_Y, 0xD1, CMP, IndirectY;
    CPX_IMM,   0xE0, CPX, Immediate;
    CPX_ZER,   0xE4, CPX, ZeroPage;
    CPX_ABS,   0xEC, CPX, Absolute;
    CPY_IMM,   0xC0, CPY, Immediate;
    CPY_ZER,   0xC4, CPY, ZeroPage;
    CPY_ABS,   0xCC, CPY, Absolute;
    DEC_ZER,   0xC6, DEC, ZeroPage;
    DEC_ZER_X, 0xD6, DEC, ZeroPageX;
    DEC_ABS,   0xCE, DEC, Absolute;
    DEC_ABS_X, 0xDE, DEC, AbsoluteX;
    DEX,       0xCA, DEX, Implied;
    DEY,       0x88, DEY, Implied;
    EOR_IMM,   0x49, EOR, Immediate;
    EOR_ZER,   0x45, EOR, ZeroPage;
    EOR_ZER_X, 0x55, EOR, ZeroPageX;
    EOR_ABS,   0x4D, EOR, Absolute;
    EOR_ABS_X, 0x5D, EOR, AbsoluteX;
    EOR_ABS_Y, 0x59, EOR, AbsoluteY;
    EOR_IND_X, 0x41, EOR, IndirectX;
    EOR_IND_Y, 0x51, EOR, IndirectY;
    INC_ZER,   0xE6, INC, ZeroPage;
    INC_ZER_X, 0xF6, INC, ZeroPageX;
    INC_ABS,   0xEE, INC, Absolute;
    INC_ABS_X, 0xFE, INC, AbsoluteX;
    INX,       0xE8, INX, Implied;
    INY,       0xC8, INY, Implied;
    JMP_ABS,   0x4C, JMP, Absolute;
    JMP_IND,   0x6C, JMP, Indirect;
    JSR,       0x20, JSR, Absolute;
    LDA_IMM,   0xA9, LDA, Immediate;
    LDA_ZER,   0xA5, LDA, ZeroPage;
    LDA_ZER_X, 0xB5, LDA, ZeroPageX;
    LDA_ABS,   0xAD, LDA, Absolute;
    LDA_ABS_X, 0xBD, LDA, AbsoluteX;
    LDA_ABS_Y, 0xB9, LDA, AbsoluteY;
    LDA_IND_X, 0xA1, LDA, IndirectX;
    LDA_IND_Y, 0xB1, LDA, IndirectY;
    LDX_IMM,   0xA2, LDX, Immediate;
    LDX_ZER,   0xA6, LDX, ZeroPage;
    LDX_ZER_Y, 0xB6, LDX, ZeroPageY;
    LDX_ABS,   0xAE, LDX, Absolute;
    LDX_ABS_Y, 0xBE, LDX, AbsoluteY;
    LDY_IMM,   0xA0, LDY, Immediate;
    LDY_ZER,   0xA4, LDY, ZeroPage;
    LDY_ZER_X, 0xB4, LDY, ZeroPageX;
    LDY_ABS,   0xAC, LDY, Absolute;
    LDY_ABS_X, 0xBC, LDY, AbsoluteX;
    LSR_ACC,   0x4A, LSR, Accumulator;
    LSR_ZER,   0x46, LSR, ZeroPage;
    LSR_ZER_X, 0x56, LSR, ZeroPageX;
    LSR_ABS,   0x4E, LSR, Absolute;
    LSR_ABS_X, 0x5E, LSR, AbsoluteX;
    NOP,       0xEA, NOP, Implied;
    ORA_IMM,   0x09, ORA, Immediate;
    ORA_ZER,   0x05, ORA, ZeroPage;
    ORA_ZER_X, 0x15, ORA, ZeroPageX;
    ORA_ABS,   0x0D, ORA, Absolute;
    ORA_ABS_X, 0x1D, ORA, AbsoluteX;
    ORA_ABS_Y, 0x19, ORA, AbsoluteY;
    ORA_IND_X, 0x01, ORA, IndirectX;
    ORA_IND_Y, 0x11, ORA, IndirectY;
    PHA,       0x48, PHA, Implied;
    PHP,       0x08, PHP, Implied;
    PLA,       0x68, PLA, Implied;
    PLP,       0x28, PLP, Implied;
    ROL_ACC,   0x2A, ROL, Accumulator;
    ROL_ZER,   0x26, ROL, ZeroPage;
    ROL_ZER_X, 0x36, ROL, ZeroPageX;
    ROL_ABS,   0x2E, ROL, Absolute;
    ROL_ABS_X, 0x3E, ROL, AbsoluteX;
    ROR_ACC,   0x6A, ROR, Accumulator;
    ROR_ZER,   0x66, ROR, ZeroPage;
    ROR_ZER_X, 0x76, ROR, ZeroPageX;
    ROR_ABS,   0x6E, ROR, Absolute;
    ROR_ABS_X, 0x7E, ROR, AbsoluteX;
    RTI,       0x40, RTI, Implied;
    RTS,       0x60, RTS, Implied;
    SBC_IMM,   0xE9, SBC, Immediate;
    SBC_ZER,   0xE5, SBC, ZeroPage;
    SBC_ZER_X, 0xF5, SBC, ZeroPageX;
    SBC_ABS,   0xED, SBC, Absolute;
    SBC_ABS_X, 0xFD, SBC, AbsoluteX;
    SBC_ABS_Y, 0xF9, SBC, AbsoluteY;
    SBC_IND_X, 0xE1, SBC, IndirectX;
    SBC_IND_Y, 0xF1, SBC, IndirectY;
    SEC,       0x38, SEC, Implied;
    SED,       0xF8, SED, Implied;
    SEI,       0x78, SEI, Implied;
    STA_ZER,   0x85, STA, ZeroPage;
    STA_ZER_X, 0x95, STA, ZeroPageX;
    STA_ABS,   0x8D, STA, Absolute;
    STA_ABS_X, 0x9D, STA, AbsoluteX;
    STA_ABS_Y, 0x99, STA, AbsoluteY;
    STA_IND_X, 0x81, STA, IndirectX;
    STA_IND_Y, 0x91, STA, IndirectY;
    STX_ZER,   0x86, STX, ZeroPage;
    STX_ZER_Y, 0x96, STX, ZeroPageY;
    STX_ABS,   0x8E, STX, Absolute;
    STY_ZER,   0x84, STY, ZeroPage;
    STY_ZER_Y, 0x94, STY, ZeroPageY;
    STY_ABS,   0x8C, STY, Absolute;
    TAX,       0xAA, TAX, Implied;
    TAY,       0xA8, TAY, Implied;
    TSX,       0xBA, TSX, Implied;
    TXA,       0x8A, TXA, Implied;
    TXS,       0x9A, TXS, Implied;
    TYA,       0x98, TYA, Implied;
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
    #[allow(clippy::too_many_lines)]
    fn test_get_opcode() {
        assert_eq!(get_opcode(ADC_IMM.code), &ADC_IMM);
        assert_eq!(get_opcode(ADC_ZER.code), &ADC_ZER);
        assert_eq!(get_opcode(ADC_ZER_X.code), &ADC_ZER_X);
        assert_eq!(get_opcode(ADC_ABS.code), &ADC_ABS);
        assert_eq!(get_opcode(ADC_ABS_X.code), &ADC_ABS_X);
        assert_eq!(get_opcode(ADC_ABS_Y.code), &ADC_ABS_Y);
        assert_eq!(get_opcode(ADC_IND_X.code), &ADC_IND_X);
        assert_eq!(get_opcode(ADC_IND_Y.code), &ADC_IND_Y);
        assert_eq!(get_opcode(AND_IMM.code), &AND_IMM);
        assert_eq!(get_opcode(AND_ZER.code), &AND_ZER);
        assert_eq!(get_opcode(AND_ZER_X.code), &AND_ZER_X);
        assert_eq!(get_opcode(AND_ABS.code), &AND_ABS);
        assert_eq!(get_opcode(AND_ABS_X.code), &AND_ABS_X);
        assert_eq!(get_opcode(AND_ABS_Y.code), &AND_ABS_Y);
        assert_eq!(get_opcode(AND_IND_X.code), &AND_IND_X);
        assert_eq!(get_opcode(AND_IND_Y.code), &AND_IND_Y);
        assert_eq!(get_opcode(ASL_ACC.code), &ASL_ACC);
        assert_eq!(get_opcode(ASL_ZER.code), &ASL_ZER);
        assert_eq!(get_opcode(ASL_ZER_X.code), &ASL_ZER_X);
        assert_eq!(get_opcode(ASL_ABS.code), &ASL_ABS);
        assert_eq!(get_opcode(ASL_ABS_X.code), &ASL_ABS_X);
        assert_eq!(get_opcode(BCC.code), &BCC);
        assert_eq!(get_opcode(BCS.code), &BCS);
        assert_eq!(get_opcode(BEQ.code), &BEQ);
        assert_eq!(get_opcode(BIT_ZER.code), &BIT_ZER);
        assert_eq!(get_opcode(BIT_ABS.code), &BIT_ABS);
        assert_eq!(get_opcode(BMI.code), &BMI);
        assert_eq!(get_opcode(BNE.code), &BNE);
        assert_eq!(get_opcode(BPL.code), &BPL);
        assert_eq!(get_opcode(BRK.code), &BRK);
        assert_eq!(get_opcode(BVC.code), &BVC);
        assert_eq!(get_opcode(BVS.code), &BVS);
        assert_eq!(get_opcode(CLC.code), &CLC);
        assert_eq!(get_opcode(CLD.code), &CLD);
        assert_eq!(get_opcode(CLI.code), &CLI);
        assert_eq!(get_opcode(CLV.code), &CLV);
        assert_eq!(get_opcode(CMP_IMM.code), &CMP_IMM);
        assert_eq!(get_opcode(CMP_ZER.code), &CMP_ZER);
        assert_eq!(get_opcode(CMP_ZER_X.code), &CMP_ZER_X);
        assert_eq!(get_opcode(CMP_ABS.code), &CMP_ABS);
        assert_eq!(get_opcode(CMP_ABS_X.code), &CMP_ABS_X);
        assert_eq!(get_opcode(CMP_ABS_Y.code), &CMP_ABS_Y);
        assert_eq!(get_opcode(CMP_IND_X.code), &CMP_IND_X);
        assert_eq!(get_opcode(CMP_IND_Y.code), &CMP_IND_Y);
        assert_eq!(get_opcode(CPX_IMM.code), &CPX_IMM);
        assert_eq!(get_opcode(CPX_ZER.code), &CPX_ZER);
        assert_eq!(get_opcode(CPX_ABS.code), &CPX_ABS);
        assert_eq!(get_opcode(CPY_IMM.code), &CPY_IMM);
        assert_eq!(get_opcode(CPY_ZER.code), &CPY_ZER);
        assert_eq!(get_opcode(CPY_ABS.code), &CPY_ABS);
        assert_eq!(get_opcode(DEC_ZER.code), &DEC_ZER);
        assert_eq!(get_opcode(DEC_ZER_X.code), &DEC_ZER_X);
        assert_eq!(get_opcode(DEC_ABS.code), &DEC_ABS);
        assert_eq!(get_opcode(DEC_ABS_X.code), &DEC_ABS_X);
        assert_eq!(get_opcode(DEX.code), &DEX);
        assert_eq!(get_opcode(DEY.code), &DEY);
        assert_eq!(get_opcode(EOR_IMM.code), &EOR_IMM);
        assert_eq!(get_opcode(EOR_ZER.code), &EOR_ZER);
        assert_eq!(get_opcode(EOR_ZER_X.code), &EOR_ZER_X);
        assert_eq!(get_opcode(EOR_ABS.code), &EOR_ABS);
        assert_eq!(get_opcode(EOR_ABS_X.code), &EOR_ABS_X);
        assert_eq!(get_opcode(EOR_ABS_Y.code), &EOR_ABS_Y);
        assert_eq!(get_opcode(EOR_IND_X.code), &EOR_IND_X);
        assert_eq!(get_opcode(EOR_IND_Y.code), &EOR_IND_Y);
        assert_eq!(get_opcode(INC_ZER.code), &INC_ZER);
        assert_eq!(get_opcode(INC_ZER_X.code), &INC_ZER_X);
        assert_eq!(get_opcode(INC_ABS.code), &INC_ABS);
        assert_eq!(get_opcode(INC_ABS_X.code), &INC_ABS_X);
        assert_eq!(get_opcode(INX.code), &INX);
        assert_eq!(get_opcode(INY.code), &INY);
        assert_eq!(get_opcode(JMP_ABS.code), &JMP_ABS);
        assert_eq!(get_opcode(JMP_IND.code), &JMP_IND);
        assert_eq!(get_opcode(JSR.code), &JSR);
        assert_eq!(get_opcode(LDA_IMM.code), &LDA_IMM);
        assert_eq!(get_opcode(LDA_ZER.code), &LDA_ZER);
        assert_eq!(get_opcode(LDA_ZER_X.code), &LDA_ZER_X);
        assert_eq!(get_opcode(LDA_ABS.code), &LDA_ABS);
        assert_eq!(get_opcode(LDA_ABS_X.code), &LDA_ABS_X);
        assert_eq!(get_opcode(LDA_ABS_Y.code), &LDA_ABS_Y);
        assert_eq!(get_opcode(LDA_IND_X.code), &LDA_IND_X);
        assert_eq!(get_opcode(LDA_IND_Y.code), &LDA_IND_Y);
        assert_eq!(get_opcode(LDX_IMM.code), &LDX_IMM);
        assert_eq!(get_opcode(LDX_ZER.code), &LDX_ZER);
        assert_eq!(get_opcode(LDX_ZER_Y.code), &LDX_ZER_Y);
        assert_eq!(get_opcode(LDX_ABS.code), &LDX_ABS);
        assert_eq!(get_opcode(LDX_ABS_Y.code), &LDX_ABS_Y);
        assert_eq!(get_opcode(LDY_IMM.code), &LDY_IMM);
        assert_eq!(get_opcode(LDY_ZER.code), &LDY_ZER);
        assert_eq!(get_opcode(LDY_ZER_X.code), &LDY_ZER_X);
        assert_eq!(get_opcode(LDY_ABS.code), &LDY_ABS);
        assert_eq!(get_opcode(LDY_ABS_X.code), &LDY_ABS_X);
        assert_eq!(get_opcode(LSR_ACC.code), &LSR_ACC);
        assert_eq!(get_opcode(LSR_ZER.code), &LSR_ZER);
        assert_eq!(get_opcode(LSR_ZER_X.code), &LSR_ZER_X);
        assert_eq!(get_opcode(LSR_ABS.code), &LSR_ABS);
        assert_eq!(get_opcode(LSR_ABS_X.code), &LSR_ABS_X);
        assert_eq!(get_opcode(NOP.code), &NOP);
        assert_eq!(get_opcode(ORA_IMM.code), &ORA_IMM);
        assert_eq!(get_opcode(ORA_ZER.code), &ORA_ZER);
        assert_eq!(get_opcode(ORA_ZER_X.code), &ORA_ZER_X);
        assert_eq!(get_opcode(ORA_ABS.code), &ORA_ABS);
        assert_eq!(get_opcode(ORA_ABS_X.code), &ORA_ABS_X);
        assert_eq!(get_opcode(ORA_ABS_Y.code), &ORA_ABS_Y);
        assert_eq!(get_opcode(ORA_IND_X.code), &ORA_IND_X);
        assert_eq!(get_opcode(ORA_IND_Y.code), &ORA_IND_Y);
        assert_eq!(get_opcode(PHA.code), &PHA);
        assert_eq!(get_opcode(PHP.code), &PHP);
        assert_eq!(get_opcode(PLA.code), &PLA);
        assert_eq!(get_opcode(PLP.code), &PLP);
        assert_eq!(get_opcode(ROL_ACC.code), &ROL_ACC);
        assert_eq!(get_opcode(ROL_ZER.code), &ROL_ZER);
        assert_eq!(get_opcode(ROL_ZER_X.code), &ROL_ZER_X);
        assert_eq!(get_opcode(ROL_ABS.code), &ROL_ABS);
        assert_eq!(get_opcode(ROL_ABS_X.code), &ROL_ABS_X);
        assert_eq!(get_opcode(ROR_ACC.code), &ROR_ACC);
        assert_eq!(get_opcode(ROR_ZER.code), &ROR_ZER);
        assert_eq!(get_opcode(ROR_ZER_X.code), &ROR_ZER_X);
        assert_eq!(get_opcode(ROR_ABS.code), &ROR_ABS);
        assert_eq!(get_opcode(ROR_ABS_X.code), &ROR_ABS_X);
        assert_eq!(get_opcode(RTI.code), &RTI);
        assert_eq!(get_opcode(RTS.code), &RTS);
        assert_eq!(get_opcode(SBC_IMM.code), &SBC_IMM);
        assert_eq!(get_opcode(SBC_ZER.code), &SBC_ZER);
        assert_eq!(get_opcode(SBC_ZER_X.code), &SBC_ZER_X);
        assert_eq!(get_opcode(SBC_ABS.code), &SBC_ABS);
        assert_eq!(get_opcode(SBC_ABS_X.code), &SBC_ABS_X);
        assert_eq!(get_opcode(SBC_ABS_Y.code), &SBC_ABS_Y);
        assert_eq!(get_opcode(SBC_IND_X.code), &SBC_IND_X);
        assert_eq!(get_opcode(SBC_IND_Y.code), &SBC_IND_Y);
        assert_eq!(get_opcode(SEC.code), &SEC);
        assert_eq!(get_opcode(SED.code), &SED);
        assert_eq!(get_opcode(SEI.code), &SEI);
        assert_eq!(get_opcode(STA_ZER.code), &STA_ZER);
        assert_eq!(get_opcode(STA_ZER_X.code), &STA_ZER_X);
        assert_eq!(get_opcode(STA_ABS.code), &STA_ABS);
        assert_eq!(get_opcode(STA_ABS_X.code), &STA_ABS_X);
        assert_eq!(get_opcode(STA_ABS_Y.code), &STA_ABS_Y);
        assert_eq!(get_opcode(STA_IND_X.code), &STA_IND_X);
        assert_eq!(get_opcode(STA_IND_Y.code), &STA_IND_Y);
        assert_eq!(get_opcode(STX_ZER.code), &STX_ZER);
        assert_eq!(get_opcode(STX_ZER_Y.code), &STX_ZER_Y);
        assert_eq!(get_opcode(STX_ABS.code), &STX_ABS);
        assert_eq!(get_opcode(STY_ZER.code), &STY_ZER);
        assert_eq!(get_opcode(STY_ZER_Y.code), &STY_ZER_Y);
        assert_eq!(get_opcode(STY_ABS.code), &STY_ABS);
        assert_eq!(get_opcode(TAX.code), &TAX);
        assert_eq!(get_opcode(TAY.code), &TAY);
        assert_eq!(get_opcode(TSX.code), &TSX);
        assert_eq!(get_opcode(TXA.code), &TXA);
        assert_eq!(get_opcode(TXS.code), &TXS);
        assert_eq!(get_opcode(TYA.code), &TYA);
    }

    #[test]
    fn test_get_opcode_illegal() {
        assert_eq!(get_opcode(ILLEGAL.code), &ILLEGAL);
        assert_eq!(get_opcode(0x02), &ILLEGAL);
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
