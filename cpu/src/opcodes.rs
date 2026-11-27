use crate::errors::ErrorCode;
use crate::registers::{ByteRegisterName, WordRegisterName};
use phf::{Map, phf_map};
use std::collections::HashMap;
use parse_display::FromStr;

#[derive(Debug, PartialEq, Eq, Clone, Copy, FromStr)]
pub enum InstructionType {
    #[display("ByteLoad {0}")]
    ImmediateByteLoad(ByteRegisterName),
    #[display("WordLoad {0}")]
    ImmediateWordLoad(WordRegisterName),
    RegisterToRegisterLoad,
    LoadByteToPointerHL,
    LoadRegisterToPointerHL,
    LoadPointerHLToRegister,
}

static LOAD_REGISTER_TO_POINTER_HL: Map<u8, ByteRegisterName> = phf_map! {
    0x70_u8 => ByteRegisterName::B,
    0x71_u8 => ByteRegisterName::C,
    0x72_u8 => ByteRegisterName::D,
    0x73_u8 => ByteRegisterName::E,
    0x74_u8 => ByteRegisterName::H,
    0x75_u8 => ByteRegisterName::L,
    0x77_u8 => ByteRegisterName::A,
};

static LOAD_POINTER_HL_TO_REGISTER: Map<u8, ByteRegisterName> = phf_map! {
    0x46_u8 => ByteRegisterName::B,
    0x4E_u8 => ByteRegisterName::C,
    0x56_u8 => ByteRegisterName::D,
    0x5E_u8 => ByteRegisterName::E,
    0x66_u8 => ByteRegisterName::H,
    0x6E_u8 => ByteRegisterName::L,
    0x7E_u8 => ByteRegisterName::A,
};

static REGISTER_TO_REGISTER_LOAD: Map<u8, (ByteRegisterName, ByteRegisterName)> = phf_map! {
    // LD B, r
    0x40_u8 => (ByteRegisterName::B, ByteRegisterName::B),
    0x41_u8 => (ByteRegisterName::B, ByteRegisterName::C),
    0x42_u8 => (ByteRegisterName::B, ByteRegisterName::D),
    0x43_u8 => (ByteRegisterName::B, ByteRegisterName::E),
    0x44_u8 => (ByteRegisterName::B, ByteRegisterName::H),
    0x45_u8 => (ByteRegisterName::B, ByteRegisterName::L),
    0x47_u8 => (ByteRegisterName::B, ByteRegisterName::A),

    // LD C, r
    0x48_u8 => (ByteRegisterName::C, ByteRegisterName::B),
    0x49_u8 => (ByteRegisterName::C, ByteRegisterName::C),
    0x4A_u8 => (ByteRegisterName::C, ByteRegisterName::D),
    0x4B_u8 => (ByteRegisterName::C, ByteRegisterName::E),
    0x4C_u8 => (ByteRegisterName::C, ByteRegisterName::H),
    0x4D_u8 => (ByteRegisterName::C, ByteRegisterName::L),
    0x4F_u8 => (ByteRegisterName::C, ByteRegisterName::A),

    // LD D, r
    0x50_u8 => (ByteRegisterName::D, ByteRegisterName::B),
    0x51_u8 => (ByteRegisterName::D, ByteRegisterName::C),
    0x52_u8 => (ByteRegisterName::D, ByteRegisterName::D),
    0x53_u8 => (ByteRegisterName::D, ByteRegisterName::E),
    0x54_u8 => (ByteRegisterName::D, ByteRegisterName::H),
    0x55_u8 => (ByteRegisterName::D, ByteRegisterName::L),
    0x57_u8 => (ByteRegisterName::D, ByteRegisterName::A),

    // LD E, r
    0x58_u8 => (ByteRegisterName::E, ByteRegisterName::B),
    0x59_u8 => (ByteRegisterName::E, ByteRegisterName::C),
    0x5A_u8 => (ByteRegisterName::E, ByteRegisterName::D),
    0x5B_u8 => (ByteRegisterName::E, ByteRegisterName::E),
    0x5C_u8 => (ByteRegisterName::E, ByteRegisterName::H),
    0x5D_u8 => (ByteRegisterName::E, ByteRegisterName::L),
    0x5F_u8 => (ByteRegisterName::E, ByteRegisterName::A),

    // LD H, r
    0x60_u8 => (ByteRegisterName::H, ByteRegisterName::B),
    0x61_u8 => (ByteRegisterName::H, ByteRegisterName::C),
    0x62_u8 => (ByteRegisterName::H, ByteRegisterName::D),
    0x63_u8 => (ByteRegisterName::H, ByteRegisterName::E),
    0x64_u8 => (ByteRegisterName::H, ByteRegisterName::H),
    0x65_u8 => (ByteRegisterName::H, ByteRegisterName::L),
    0x67_u8 => (ByteRegisterName::H, ByteRegisterName::A),

    // LD L, r
    0x68_u8 => (ByteRegisterName::L, ByteRegisterName::B),
    0x69_u8 => (ByteRegisterName::L, ByteRegisterName::C),
    0x6A_u8 => (ByteRegisterName::L, ByteRegisterName::D),
    0x6B_u8 => (ByteRegisterName::L, ByteRegisterName::E),
    0x6C_u8 => (ByteRegisterName::L, ByteRegisterName::H),
    0x6D_u8 => (ByteRegisterName::L, ByteRegisterName::L),
    0x6F_u8 => (ByteRegisterName::L, ByteRegisterName::A),

    // LD A, r
    0x78_u8 => (ByteRegisterName::A, ByteRegisterName::B),
    0x79_u8 => (ByteRegisterName::A, ByteRegisterName::C),
    0x7A_u8 => (ByteRegisterName::A, ByteRegisterName::D),
    0x7B_u8 => (ByteRegisterName::A, ByteRegisterName::E),
    0x7C_u8 => (ByteRegisterName::A, ByteRegisterName::H),
    0x7D_u8 => (ByteRegisterName::A, ByteRegisterName::L),
    0x7F_u8 => (ByteRegisterName::A, ByteRegisterName::A),
};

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

static LOAD_BYTE_TO_POINTER_HL: u8 = 0x36;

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
        if value == LOAD_BYTE_TO_POINTER_HL {
            return Ok(InstructionType::LoadByteToPointerHL);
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
            InstructionType::LoadByteToPointerHL => 0x36,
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
            Ok(InstructionType::LoadByteToPointerHL)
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

