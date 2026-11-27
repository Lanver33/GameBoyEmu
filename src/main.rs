use cpu::{execute_instruction, ProcessMemory};
use anyhow::Result;
fn main() -> Result<()>{
    let program = "ByteLoad A 0x12";
    let mut game_boy : ProcessMemory = ProcessMemory::default();
    execute_instruction(&mut game_boy)?;
    Ok(())
}
