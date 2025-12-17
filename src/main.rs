//! The main NES emulator.

mod cpu;

use crate::cpu::Cpu;

fn main() {
    let cpu = Cpu::new();
}
