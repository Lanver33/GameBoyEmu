use crate::errors::ErrorCode;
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn test_opcode_round_trip() {
        let valid_opcodes = [
            0x3E, 0x06, 0x0E, 0x16, 0x1E, 0x26, 0x2E,
            0x01, 0x11, 0x21, 0x31,
            0x36,
        ];

        for &opcode in &valid_opcodes {
            let instruction = InstructionType::try_from(opcode).unwrap();
            let encoded: u8 = instruction.into();
            assert_eq!(encoded, opcode);
        }
    }
}

