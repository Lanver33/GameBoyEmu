mod errors;
mod registers;
mod memory_management;
mod opcodes;
mod instructions;
mod compiler;

pub use memory_management::ProcessMemory;
pub use errors::ErrorCode;
pub use instructions::execute_instruction;

