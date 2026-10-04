use crate::errors::ErrorCode;
use crate::errors::ErrorCode::SegmentationFault;
use crate::registers::{Registers};

pub struct ProcessMemory {
    pub registers: Registers,
    // Game Boy Memory Map (0x0000 - 0xFFFF):
    // 0xFFFF: Interrupt Enable Register
    // 0xFF80 - 0xFFFE: Internal RAM (HRAM)
    // 0xFF00 - 0xFF7F: I/O ports (and unusable space 0xFF4C-0xFF7F)
    // 0xFEA0 - 0xFEFF: Empty but unusable for I/O
    // 0xFE00 - 0xFE9F: Sprite Attrib Memory (OAM)
    // 0xE000 - 0xFDFF: Echo of 8kB Internal RAM
    // 0xC000 - 0xDFFF: 8kB Internal RAM
    // 0xA000 - 0xBFFF: 8kB switchable RAM bank
    // 0x8000 - 0x9FFF: 8kB Video RAM
    // 0x4000 - 0x7FFF: 16kB switchable ROM bank (Instructions live here)
    // 0x0000 - 0x3FFF: 16kB ROM bank #0 (Instructions live here)
    memory: [u8; 0x10000],
}

impl Default for ProcessMemory {
    fn default() -> Self {
        Self {
            registers: Registers::default(),
            memory: [0; 0x10000],
        }
    }
}
impl ProcessMemory {
    pub fn write_memory_byte(&mut self, pointer: u16, value: u8) -> Result<(), ErrorCode> {
        let mut_value = self
            .memory
            .get_mut(pointer as usize)
            .ok_or(SegmentationFault)?;
        *mut_value = value;
        Ok(())
    }
    pub fn read_memory_byte(&self, pointer: u16) -> Result<u8, ErrorCode> {
        Ok(*self.memory.get(pointer as usize).ok_or(SegmentationFault)?)
    }

    pub fn write_memory_word(&mut self, pointer: u16, value: u16) -> Result<(), ErrorCode> {
        let pointer = pointer as usize;
        let word: &mut [u8; 2] = self
            .memory
            .get_mut(pointer..=pointer + 1)
            .and_then(|slice| slice.first_chunk_mut::<2>())
            .ok_or(SegmentationFault)?;

        *word = value.to_be_bytes();
        Ok(())
    }

    pub fn read_memory_word(&self, pointer: u16) -> Result<u16, ErrorCode> {
        let pointer = pointer as usize;
        let word: &[u8; 2] = self
            .memory
            .get(pointer..)
            .and_then(|slice| slice.first_chunk::<2>())
            .ok_or(SegmentationFault)?;
        Ok(u16::from_be_bytes(*word))
    }
    pub fn fetch_pc_value(&mut self) -> Result<u8, ErrorCode> {
        let old_pc = self.registers.read_program_counter();
        let next_pc = old_pc.checked_add(1).ok_or(SegmentationFault)?;
        self.registers.write_program_counter(next_pc);
        self.read_memory_byte(old_pc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_write_memory_byte() -> Result<(), ErrorCode> {
        let mut memory = ProcessMemory::default();
        memory.write_memory_byte(0xC000, 0x42)?;
        assert_eq!(memory.read_memory_byte(0xC000)?, 0x42);
        Ok(())
    }

    #[test]
    fn test_read_write_memory_word() -> Result<(), ErrorCode> {
        let mut memory = ProcessMemory::default();
        memory.write_memory_word(0xC000, 0x1234)?;
        assert_eq!(memory.read_memory_word(0xC000)?, 0x1234);
        
        // Check big-endian layout in memory bytes
        assert_eq!(memory.read_memory_byte(0xC000)?, 0x12);
        assert_eq!(memory.read_memory_byte(0xC001)?, 0x34);
        Ok(())
    }

    #[test]
    fn test_fetch_pc_value() -> Result<(), ErrorCode> {
        let mut memory = ProcessMemory::default();
        memory.registers.write_program_counter(0x0100);
        memory.write_memory_byte(0x0100, 0x76)?;
        
        let fetched = memory.fetch_pc_value()?;
        assert_eq!(fetched, 0x76);
        assert_eq!(memory.registers.read_program_counter(), 0x0101);

        memory.registers.write_program_counter(0xffff);
        assert_eq!(memory.fetch_pc_value(), Err(SegmentationFault));
        Ok(())
    }

    #[test]
    fn test_memory_segmentation_fault() {
        let mut memory = ProcessMemory::default();
        
        // Attempting word access at 0xFFFF overflows 64KB memory range (requires 2 bytes: 0xFFFF and 0x10000)
        assert_eq!(
            memory.write_memory_word(0xFFFF, 0x1234),
            Err(SegmentationFault)
        );
        assert_eq!(
            memory.read_memory_word(0xFFFF),
            Err(SegmentationFault)
        );
    }
}
