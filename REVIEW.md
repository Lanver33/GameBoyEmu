# Code Review: GameBoy Emulator

## Overview

This is a well-structured and promising start to a Game Boy (LR35902) emulator written in Rust. The codebase already demonstrates:
- Clean modular division between registers (`registers.rs`) and emulator execution state (`memory_management`).
- Direct unit tests verifying register reads/writes, flag operations, and immediate load instructions (`LD r, n`).
- Clear code readability and intuitive naming conventions.

Because you are learning Rust and building an emulator from scratch, this review focuses on two primary areas:
1. **Rust Idioms & Language Practices** (derives, standard traits, Cargo setup, visibility).
2. **Game Boy Architecture & Accuracy** (register layout, instruction decoding, memory mapping, timing).

---

## 1. Project & Workspace Configuration

### Cargo Workspace Setup
Currently, there is a root `Cargo.toml` and a child crate in `cpu/Cargo.toml`, but they are not linked together as a workspace:
- Running `cargo test` or `cargo check` in the root directory only checks the root binary (`src/main.rs`), completely ignoring the `cpu` crate.
- `cpu` currently maintains its own separate `target/` directory and `Cargo.lock`.

**Recommendation:**
In the root `Cargo.toml`, configure a Cargo workspace and add the `cpu` path dependency if the root binary will use it:
```toml
# In root Cargo.toml
[workspace]
members = ["cpu"]

[dependencies]
cpu = { path = "cpu" }
```
This ensures `cargo test --workspace` or `cargo check` validates everything across all crates in one command and shares a single build artifact cache.

### Module Visibility & Dead Code Warnings
In `cpu/src/lib.rs`, the submodules are declared as:
```rust
mod registers;
mod state;
```
Because neither module is declared `pub`, and their structs (`Registers`, `ProcessMemory`) are not re-exported, the Rust compiler emits **9 `dead_code` warnings** when compiling `cpu` as a library.

**Recommendation:**
Decide on your public API surface for the crate:
- If `ProcessMemory` is the primary entry point for users of the `cpu` crate, make `pub mod state;` (or `pub use state::State;`).
- You can keep internal implementation details crate-private with `pub(crate)` while exposing only what consumers need.

---

## 2. Rust Idioms & Conventions

### Implementing `Default` via Trait vs. Inherent Method
In `memory_management`, `default` is implemented as an inherent method:
```rust
impl State {
    fn default() -> Self { ... }
}
```
In Rust, the idiomatic way to provide default construction is to implement the standard library's `Default` trait:
```rust
impl Default for State {
    fn default() -> Self {
        Self {
            registers: Registers::default(),
            memory: [0; 0x10000],
        }
    }
}
```
**Why this matters in Rust:**
- Enables `State::default()` to be called generically wherever `T: Default` is expected.
- Idiomatic and recognized by standard tooling and other Rust developers.

### Deriving Essential Utility Traits
Types like `ByteRegisterName`, `WordRegisterName`, and `FlagName` are small, copyable identifiers. Without trait derives, they cannot be copied by value, compared for equality, or printed in debug assertions.

**Recommendation:**
Add standard derives to your enums and data structures:
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteRegisterName {
    A, B, C, D, E, H, L,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordRegisterName {
    SP, PC, BC, DE, HL, // Note: AF is also needed (see Architecture section)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagName {
    Z, N, H, C,
}
```
- Deriving `Copy` makes passing enum tokens cost-free without taking references or moving ownership.
- Deriving `Debug` and `PartialEq` enables `assert_eq!` in tests and `{:?}` in error reporting.

### `const` vs. `static`
In `read_current_instruction`:
```rust
static INSTRUCTION_START: u16 = 0x0000;
static INSTRUCTION_END: u16 = 0x7fff;
```
In Rust:
- `static` allocates a fixed memory location with a static lifetime.
- `const` defines an inlined compile-time constant.

Unless you require a fixed memory address, prefer `const` for numeric values:
```rust
const INSTRUCTION_START: u16 = 0x0000;
const INSTRUCTION_END: u16 = 0x7FFF;
```

### Idiomatic Error Handling
`ErrorCode` is defined as:
```rust
enum ErrorCode {
    PageFault
}
```
To make errors idiomatic and easy to inspect:
- Derive `Debug, Clone, Copy, PartialEq, Eq`.
- Eventually implement `std::fmt::Display` and `std::error::Error` (or leverage a crate like `thiserror` when ready).

### Formatting and Whitespace
Rust has an official style standard enforced by `rustfmt`:
- Field declarations use no space before the colon: `z: bool` instead of `z : bool`.
- Opening braces have a preceding space: `fn foo() -> Bar {` instead of `fn foo() -> Bar{`.
Running `cargo fmt` will automatically format all files to standard style.

---

## 3. Game Boy Architecture & Hardware Accuracy

### The `F` Flag Register and the `AF` Register Pair
In the Game Boy's LR35902 CPU:
- 8-bit registers form pairs: `BC`, `DE`, `HL`, and **`AF`**.
- `A` is the Accumulator; `F` is the Flag Register.
- When `PUSH AF` or `POP AF` instructions execute, the flags are pushed onto or popped from the stack as a single 8-bit byte.
- The `F` register has a specific bit layout:
  - **Bit 7:** Zero Flag (`Z`)
  - **Bit 6:** Subtraction / Negative Flag (`N`)
  - **Bit 5:** Half-Carry Flag (`H`)
  - **Bit 4:** Carry Flag (`C`)
  - **Bits 3–0:** Always hardwired to `0`

**Current Limitation:**
- `WordRegisterName` has `BC`, `DE`, `HL`, `SP`, `PC`, but lacks `AF`.
- `Flags` is stored as four independent booleans without a direct conversion to/from the lower byte of `AF`.

**Architectural Tip:**
Consider adding helper methods to convert between your `Flags` struct and a raw `u8`, ensuring bits 3–0 remain `0`:
```rust
// Conceptual hint:
impl Flags {
    pub fn to_u8(&self) -> u8 { ... }
    pub fn from_u8(value: u8) -> Self { ... } // Note: lower 4 bits are discarded
}
```
This will make implementing `read_word(WordRegisterName::AF)` and `write_word(WordRegisterName::AF, val)` seamless.

### Instruction Length & Program Counter Progression
Currently, `ProcessMemory` assumes every instruction is 2 bytes:
```rust
fn read_current_instruction(&self) -> Result<(u8, u8), ErrorCode> { ... }

fn increase_program_counter(&mut self) {
    let pc = self.registers.read_word(WordRegisterName::PC);
    self.registers.write_word(WordRegisterName::PC, pc + 2);
}
```
In the Game Boy instruction set:
- Instructions vary in size:
  - **1 byte:** e.g., `NOP` (0x00), `INC B` (0x04), `RET` (0xC9).
  - **2 bytes:** e.g., `LD B, n` (0x06), `JR n` (0x18), `ADD A, n` (0xC6).
  - **3 bytes:** e.g., `JP nn` (0xC3), `CALL nn` (0xCD), `LD (nn), A` (0xEA).
  - **Prefixed opcodes (`0xCB`):** 2 bytes total (`0xCB` prefix followed by opcode).
- Control-flow instructions (`JP`, `JR`, `CALL`, `RET`) change `PC` directly. Hardcoding `PC = PC + 2` after every instruction will overwrite jump targets.

**Suggested Approach:**
Separate opcode fetching from operand fetching. A common pattern in CPU emulators:
1. `fetch_byte()`: reads the byte at `PC` and advances `PC` by 1.
2. Decode the opcode.
3. If the opcode requires immediate operands, call `fetch_byte()` or `fetch_u16()` to read parameters (advancing `PC` as operands are consumed).
4. Jump/Branch instructions can write directly to `PC` without being overwritten.

### Executable Memory Range & Page Faults
In `read_current_instruction`:
```rust
static INSTRUCTION_START: u16 = 0x0000;
static INSTRUCTION_END: u16 = 0x7fff;
```
This restricts instruction execution solely to Cartridge ROM (`0x0000..=0x7FFF`).
- Real Game Boy software frequently executes code from **WRAM** (`0xC000..=0xDFFF`) or **HRAM** (`0xFF80..=0xFFFE`).
- Notably, the **OAM DMA routine** (which copies sprite data to OAM) must run from HRAM because ROM and WRAM are inaccessible while DMA is transferring.
- Real Game Boy hardware does not have page faults; any 16-bit address is physically addressable on the bus.

### Memory Bus Abstraction
`ProcessMemory` currently has a raw 64KB array:
```rust
pub memory: [u8; 0x10000],
```
While a flat array is convenient for early tests, the Game Boy memory map consists of active hardware devices:
- `0x0000..=0x7FFF`: ROM reads; writes control the **Memory Bank Controller (MBC)**.
- `0x8000..=0x9FFF`: Video RAM (accessible only during certain PPU modes).
- `0xE000..=0xFDFF`: Echo RAM (mirrors internal RAM `0xC000..=0xDDFF`).
- `0xFF00..=0xFF7F`: Memory-Mapped I/O (Joypad, Timers, Audio, LCD control).

**Suggested Approach:**
As you progress, consider wrapping memory access behind a trait or bus struct:
```rust
pub trait MemoryBus {
    fn read_byte(&self, addr: u16) -> u8;
    fn write_byte(&mut self, addr: u16, value: u8);
}
```
This allows you to test the CPU with a simple flat RAM implementation, and later swap in a full bus connected to the PPU, Timer, and Cartridge controllers.

### Timing & Clock Cycles
Every Game Boy instruction consumes a specific number of clock cycles (measured in M-cycles or T-cycles; 1 M-cycle = 4 T-cycles).
- For example, `LD B, n` takes 2 M-cycles (8 T-cycles).
- Timers and the PPU (graphics processor) tick in sync with CPU cycles.
- Eventually, having `execute_instruction` return the number of cycles taken will allow your emulator loop to step other components accurately:
```rust
pub fn step(&mut self) -> Result<u32, CpuError>
```

---

## 4. Suggested Next Steps

1. **Workspace & Exports:** Link `cpu` in `Cargo.toml` and expose `ProcessMemory` in `cpu/src/lib.rs`.
2. **Derive Traits:** Add `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` to register and flag enums.
3. **AF Register:** Add `WordRegisterName::AF` and implement conversion between `Flags` and `u8`.
4. **Step-based Fetcher:** Refactor `PC` handling so `PC` increments dynamically as instruction bytes and operands are read.
5. **Additional Opcodes:** Expand the opcode table starting with `NOP`, 8-bit arithmetic (`ADD`, `SUB`, `INC`, `DEC`), and simple jumps (`JP`, `JR`).
