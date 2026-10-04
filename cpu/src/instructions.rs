use crate::errors::ErrorCode;
use crate::memory_management::ProcessMemory;
use crate::registers::{ByteRegisterName, WordRegisterName};
use phf::{Map, phf_map};
use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum InstructionType {
    ImmediateByteLoad(ByteRegisterName),
    ImmediateWordLoad(WordRegisterName),
    LoadPointerHL,
}

static IMMEDIATE_BYTE_LD_INSTRUCTIONS: Map<u8, ByteRegisterName> = phf_map! {
    0x3e_u8 => ByteRegisterName::A,
    0x06 => ByteRegisterName::B,
    0x0E => ByteRegisterName::C,
    0x16 => ByteRegisterName::D,
    0x1E => ByteRegisterName::E,
    0x26 => ByteRegisterName::H,
    0x2E => ByteRegisterName::L,
};

static IMMEDIATE_WORD_LD_INSTRUCTIONS: Map<u8, WordRegisterName> = phf_map! {
    0x01_u8 => WordRegisterName::BC,
    0x11 => WordRegisterName::DE,
    0x21 => WordRegisterName::HL,
    0x31 => WordRegisterName::SP,
};

static LOAD_POINTER_HL: u8 = 0x36;

impl TryFrom<u8> for InstructionType {
    type Error = ErrorCode;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        if IMMEDIATE_BYTE_LD_INSTRUCTIONS.contains_key(&value) {
            return Ok(InstructionType::ImmediateByteLoad(
                *IMMEDIATE_BYTE_LD_INSTRUCTIONS.get(&value).unwrap(),
            ));
        }
        if IMMEDIATE_WORD_LD_INSTRUCTIONS.contains_key(&value) {
            return Ok(InstructionType::ImmediateWordLoad(
                *IMMEDIATE_WORD_LD_INSTRUCTIONS.get(&value).unwrap(),
            ));
        }
        if value == LOAD_POINTER_HL {
            return Ok(InstructionType::LoadPointerHL);
        }
        Err(ErrorCode::UnknownInstruction(value))
    }
}

// NOTE: This conversion is used strictly for testing/dev utility and never in production paths;
// runtime performance and hash map allocations here are intentionally acceptable.
impl From<InstructionType> for u8 {
    fn from(instruction: InstructionType) -> Self {
        match instruction {
            InstructionType::ImmediateByteLoad(register) => {
                let reverse_map_byte_ld: HashMap<ByteRegisterName, u8> = IMMEDIATE_BYTE_LD_INSTRUCTIONS
                    .into_iter()
                    .map(|(&k, &v)| (v, k))
                    .collect();
                *reverse_map_byte_ld.get(&register).unwrap() // will never fail
            }
            InstructionType::LoadPointerHL => 0x36,
            InstructionType::ImmediateWordLoad(register) => {
                let reverse_map_word_ld: HashMap<WordRegisterName, u8> = IMMEDIATE_WORD_LD_INSTRUCTIONS
                    .into_iter()
                    .map(|(&k, &v)| (v, k))
                    .collect();
                *reverse_map_word_ld.get(&register).unwrap() // will never fail
            }
        }
    }
}

pub fn execute_instruction(process_state: &mut ProcessMemory) -> Result<(), ErrorCode> {
    let instruction: InstructionType = process_state.fetch_pc_value()?.try_into()?;
    match instruction {
        InstructionType::ImmediateByteLoad(register) => {
            let value = process_state.fetch_pc_value()?;
            process_state.registers.write_byte(register, value);
        }
        InstructionType::LoadPointerHL => {
            let pointer: u16 = process_state.registers.read_word(WordRegisterName::HL);
            let value = process_state.fetch_pc_value()?;
            process_state.write_memory_byte(pointer, value)?;
        }
        InstructionType::ImmediateWordLoad(register) => {
            let mut word = [0_u8; 2];
            word[0] = process_state.fetch_pc_value()?;
            word[1] = process_state.fetch_pc_value()?;
            let word = u16::from_be_bytes(word);
            process_state.registers.write_word(register, word);
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unknown_instruction() -> Result<(), ErrorCode> {
        let mut state = ProcessMemory::default();
        state.write_memory_byte(0, 0xff)?;
        assert_eq!(
            execute_instruction(&mut state),
            Err(ErrorCode::UnknownInstruction(0xFF))
        );
        Ok(())
    }

    #[test]
    fn test_try_from_u8_immediate_loads() {
        assert_eq!(
            InstructionType::try_from(0x3E),
            Ok(InstructionType::ImmediateByteLoad(ByteRegisterName::A))
        );
        assert_eq!(
            InstructionType::try_from(0x06),
            Ok(InstructionType::ImmediateByteLoad(ByteRegisterName::B))
        );
        assert_eq!(
            InstructionType::try_from(0x0E),
            Ok(InstructionType::ImmediateByteLoad(ByteRegisterName::C))
        );
        assert_eq!(
            InstructionType::try_from(0x16),
            Ok(InstructionType::ImmediateByteLoad(ByteRegisterName::D))
        );
        assert_eq!(
            InstructionType::try_from(0x1E),
            Ok(InstructionType::ImmediateByteLoad(ByteRegisterName::E))
        );
        assert_eq!(
            InstructionType::try_from(0x26),
            Ok(InstructionType::ImmediateByteLoad(ByteRegisterName::H))
        );
        assert_eq!(
            InstructionType::try_from(0x2E),
            Ok(InstructionType::ImmediateByteLoad(ByteRegisterName::L))
        );
        assert_eq!(
            InstructionType::try_from(0x01),
            Ok(InstructionType::ImmediateWordLoad(WordRegisterName::BC))
        );
        assert_eq!(
            InstructionType::try_from(0x11),
            Ok(InstructionType::ImmediateWordLoad(WordRegisterName::DE))
        );
        assert_eq!(
            InstructionType::try_from(0x21),
            Ok(InstructionType::ImmediateWordLoad(WordRegisterName::HL))
        );
        assert_eq!(
            InstructionType::try_from(0x31),
            Ok(InstructionType::ImmediateWordLoad(WordRegisterName::SP))
        );
    }

    #[test]
    fn test_try_from_u8_load_pointer_hl() {
        assert_eq!(
            InstructionType::try_from(0x36),
            Ok(InstructionType::LoadPointerHL)
        );
    }

    #[test]
    fn test_try_from_u8_unknown_instruction() {
        assert_eq!(
            InstructionType::try_from(0x00),
            Err(ErrorCode::UnknownInstruction(0x00))
        );
        assert_eq!(
            InstructionType::try_from(0xFF),
            Err(ErrorCode::UnknownInstruction(0xFF))
        );
    }

    #[test]
    fn test_into_u8_from_instruction_type() {
        assert_eq!(
            u8::from(InstructionType::ImmediateByteLoad(ByteRegisterName::A)),
            0x3e
        );
        assert_eq!(
            u8::from(InstructionType::ImmediateByteLoad(ByteRegisterName::B)),
            0x06
        );
        assert_eq!(
            u8::from(InstructionType::ImmediateByteLoad(ByteRegisterName::C)),
            0x0E
        );
        assert_eq!(
            u8::from(InstructionType::ImmediateByteLoad(ByteRegisterName::D)),
            0x16
        );
        assert_eq!(
            u8::from(InstructionType::ImmediateByteLoad(ByteRegisterName::E)),
            0x1E
        );
        assert_eq!(
            u8::from(InstructionType::ImmediateByteLoad(ByteRegisterName::H)),
            0x26
        );
        assert_eq!(
            u8::from(InstructionType::ImmediateByteLoad(ByteRegisterName::L)),
            0x2E
        );
        assert_eq!(u8::from(InstructionType::LoadPointerHL), 0x36);
        assert_eq!(
            u8::from(InstructionType::ImmediateWordLoad(WordRegisterName::BC)),
            0x01
        );
        assert_eq!(
            u8::from(InstructionType::ImmediateWordLoad(WordRegisterName::DE)),
            0x11
        );
        assert_eq!(
            u8::from(InstructionType::ImmediateWordLoad(WordRegisterName::HL)),
            0x21
        );
        assert_eq!(
            u8::from(InstructionType::ImmediateWordLoad(WordRegisterName::SP)),
            0x31
        );
    }

    #[test]
    fn test_immediate_byte_load() -> Result<(), ErrorCode> {
        let mut state = ProcessMemory::default();

        let registers = [
            (ByteRegisterName::A, 0x12),
            (ByteRegisterName::B, 0x34),
            (ByteRegisterName::C, 0x56),
            (ByteRegisterName::D, 0x78),
            (ByteRegisterName::E, 0x9A),
            (ByteRegisterName::H, 0xBC),
            (ByteRegisterName::L, 0xDE),
        ];

        for (i, (reg, val)) in registers.into_iter().enumerate() {
            let pc = (i * 2) as u16;
            state.write_memory_byte(pc, InstructionType::ImmediateByteLoad(reg).into())?;
            state.write_memory_byte(pc + 1, val)?;
            execute_instruction(&mut state)?;
            assert_eq!(state.registers.read_byte(reg), val);
            assert_eq!(state.registers.read_program_counter(), pc + 2);
        }

        Ok(())
    }

    #[test]
    fn test_immediate_load_pointer_hl() -> Result<(), ErrorCode> {
        let mut state = ProcessMemory::default();
        state.registers.write_word(WordRegisterName::HL, 0xC000);

        state.write_memory_byte(0, InstructionType::LoadPointerHL.into())?;
        state.write_memory_byte(1, 0x42)?;
        execute_instruction(&mut state)?;

        assert_eq!(state.read_memory_byte(0xC000)?, 0x42);
        assert_eq!(state.registers.read_program_counter(), 2);

        Ok(())
    }

    #[test]
    fn test_immediate_word_load() -> Result<(), ErrorCode> {
        let mut state = ProcessMemory::default();

        let test_cases = [
            (WordRegisterName::BC, 0x1221_u16),
            (WordRegisterName::DE, 0x3443),
            (WordRegisterName::HL, 0x5654),
            (WordRegisterName::SP, 0x7887),
        ];

        for (reg, val) in test_cases.into_iter() {
            let pc = state.registers.read_program_counter();
            let instruction_byte = InstructionType::ImmediateWordLoad(reg).into();
            state.write_memory_byte(pc, instruction_byte)?;
            state.write_memory_word(pc + 1, val)?;
            execute_instruction(&mut state)?;
            assert_eq!(state.registers.read_word(reg), val);
            assert_eq!(state.registers.read_program_counter(), pc + 3);
        }

        Ok(())
    }
}
