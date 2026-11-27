use crate::errors::ErrorCode;
use crate::memory_management::ProcessMemory;
use crate::opcodes::InstructionType;
use crate::registers::{ByteRegisterName, WordRegisterName};

pub fn execute_instruction(process_state: &mut ProcessMemory) -> Result<(), ErrorCode> {
    let instruction: InstructionType = process_state.fetch_pc_value()?.try_into()?;
    match instruction {
        InstructionType::ImmediateByteLoad(register) => {
            let value = process_state.fetch_pc_value()?;
            process_state.registers.write_byte(register, value);
        }
        InstructionType::LoadByteToPointerHL => {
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
    use crate::errors::ErrorCode::SegmentationFault;
    use super::*;

    #[test]
    fn pc_instruction_byte_segfault() -> Result<(), ErrorCode> {
        let mut state = ProcessMemory::default();
        state.registers.write_program_counter(0xffff);
        state.write_memory_byte(0xffff, InstructionType::ImmediateByteLoad(ByteRegisterName::A).into())?;
        assert_eq!(execute_instruction(&mut state), Err(SegmentationFault));
        Ok(())
    }

    #[test]
    fn pc_value_byte_segfault() -> Result<(), ErrorCode> {
        let mut state = ProcessMemory::default();
        state.registers.write_program_counter(0xfffe);
        state.write_memory_byte(0xfffe, InstructionType::ImmediateByteLoad(ByteRegisterName::A).into())?;
        state.write_memory_byte(0xffff, 0x55)?;
        assert_eq!(execute_instruction(&mut state), Err(SegmentationFault));
        Ok(())
    }

    #[test]
    fn pc_value_word_segfault() -> Result<(), ErrorCode> {
        let mut state = ProcessMemory::default();
        state.registers.write_program_counter(0xfffd);
        state.write_memory_byte(0xfffd, InstructionType::ImmediateWordLoad(WordRegisterName::BC).into())?;
        state.write_memory_word(0xfffe, 0x5533)?;
        assert_eq!(execute_instruction(&mut state), Err(SegmentationFault));
        Ok(())
    }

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

        state.write_memory_byte(0, InstructionType::LoadByteToPointerHL.into())?;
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
