//! Emulates the CPU.

/// An instance of a CPU.
pub struct Cpu {
    /// Register A.
    register_a: u8,
    /// Register X.
    register_x: u8,
    /// Tracks the current CPU status.
    status: u8,
    /// Tracks the current program counter.
    /// Emulates the program counter register.
    program_counter: u16,
}

/// Opcode for LDA
const OPCODE_LDA: u8 = 0xA9;
/// Opcode for BRK
const OPCODE_BRK: u8 = 0x00;
/// Opcode for TAX
const OPCODE_TAX: u8 = 0xAA;
/// Opcode for INX
const OPCODE_INX: u8 = 0xE8;

impl Cpu {
    /// Creates a new instance.
    pub fn new() -> Self {
        Self {
            register_a: 0,
            register_x: 0,
            status: 0,
            program_counter: 0,
        }
    }

    /// Performs an LDA instruction.
    fn lda(&mut self, value: u8) {
        self.register_a = value;
        self.update_zero_and_negative_flags(self.register_a);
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

    /// Runs a program line by line
    pub fn interpret(&mut self, program: &[u8]) {
        self.program_counter = 0;

        loop {
            let opscode = program[self.program_counter as usize];
            self.program_counter += 1;

            match opscode {
                OPCODE_LDA => {
                    let param = program[self.program_counter as usize];
                    self.program_counter += 1;

                    self.lda(param);
                }
                OPCODE_INX => self.inx(),
                OPCODE_TAX => self.tax(),
                OPCODE_BRK => {
                    return;
                }
                _ => todo!(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lda_immediate_load_data() {
        let mut cpu = Cpu::new();
        cpu.interpret(&[OPCODE_LDA, 0x05, OPCODE_BRK]);
        assert_eq!(cpu.register_a, 0x05);
        assert_eq!(cpu.status, 0b0000_0000);
    }

    #[test]
    fn test_lda_zero_flag() {
        let mut cpu = Cpu::new();
        cpu.interpret(&[OPCODE_LDA, 0x00, OPCODE_BRK]);
        assert_eq!(cpu.register_a, 0x00);
        assert_eq!(cpu.status, 0b0000_0010);
    }

    #[test]
    fn test_tax_move_a_to_x() {
        let mut cpu = Cpu::new();
        cpu.register_a = 0xA0;
        cpu.interpret(&[OPCODE_TAX, OPCODE_BRK]);

        assert_eq!(cpu.register_x, 0xA0);
    }

    #[test]
    fn test_inx_add() {
        let mut cpu = Cpu::new();
        cpu.register_x = 0xDA;
        cpu.interpret(&[OPCODE_INX, OPCODE_BRK]);

        assert_eq!(cpu.register_x, 0xDB);
    }

    #[test]
    fn test_inx_overflow() {
        let mut cpu = Cpu::new();
        cpu.register_x = 0xFF;
        cpu.interpret(&[OPCODE_INX, OPCODE_INX, OPCODE_BRK]);

        assert_eq!(cpu.register_x, 0x01);
    }

    #[test]
    fn test_5_ops_working_together() {
        let mut cpu = Cpu::new();
        cpu.interpret(&[OPCODE_LDA, 0xc0, OPCODE_TAX, OPCODE_INX, OPCODE_BRK]);

        assert_eq!(cpu.register_x, 0xC1);
    }
}
