# Game Boy™ CPU Manual

## Version 1.02

**Corrected and expanded technical reference**

This edition is a corrected replacement for Version 1.01. It preserves the original document's broad organization while correcting factual errors, filling missing CPU instructions, clarifying DMG/CGB differences, and separating CPU facts from cartridge and Super Game Boy behavior.

### Verification basis

This revision was checked against current Pan Docs and the RGBDS GBZ80 instruction reference. Pan Docs describes itself as a comprehensive Game Boy technical reference, and the current memory-map documentation confirms the standard address ranges and CGB banking behavior. The RGBDS GBZ80 reference documents the complete instruction families, byte lengths, flags, and CPU-cycle counts. citeturn0search10turn0search12turn0search0

---

# Table of Contents

1. [General Information](#1-general-information)
2. [Game Boy Specifications and Architecture](#2-game-boy-specifications-and-architecture)
   - [2.1 Memory Map](#21-memory-map)
   - [2.2 I/O Register Map](#22-io-register-map)
   - [2.3 Cartridge Header](#23-cartridge-header)
   - [2.4 Cartridge MBCs](#24-cartridge-mbcs)
3. [Hardware Details and I/O Registers](#3-hardware-details-and-io-registers)
   - [3.1 Joypad](#31-joypad)
   - [3.2 Serial](#32-serial)
   - [3.3 Timer](#33-timer)
   - [3.4 Interrupts](#34-interrupts)
   - [3.5 Audio](#35-audio)
   - [3.6 LCD](#36-lcd)
4. [LR35902 Instruction Set](#4-lr35902-instruction-set)
   - [4A. Instructions](#4a-instructions)
   - [4.1 Registers and Flags](#41-registers-and-flags)
   - [4.2 Timing Convention](#42-timing-convention)
   - [4.3 Complete Base Opcode Table](#43-complete-base-opcode-table)
   - [4.4 CB-Prefixed Opcodes](#44-cb-prefixed-opcodes)
5. [Super Game Boy](#5-super-game-boy)
6. [Boot and Cartridge Checksums](#6-boot-and-cartridge-checksums)
7. [Corrections from Version 1.01](#7-corrections-from-version-101)

---

# 1. General Information

The original document described the Game Boy CPU as an "8-bit Custom Sharp LR35902 (Z80 / Intel 8080 derivative)." That wording is too loose for a technical manual.

The **Sharp LR35902** is a custom 8-bit processor derived from the Intel 8080 family. It has some Z80-like instruction concepts, but it is **not a Z80-compatible CPU**. It lacks the Z80's alternate register set, IX/IY registers, many Z80 instructions, and other Z80 facilities.

The CPU has eight programmer-visible 8-bit registers:

`A F B C D E H L`

The register pairs are:

`AF BC DE HL`

There are also:

`SP` — 16-bit Stack Pointer  
`PC` — 16-bit Program Counter

The Game Boy CPU address bus is 16 bits, giving a 64 KiB CPU address space at any instant.

---

# 2. Game Boy Specifications and Architecture

## System specifications

### Original Game Boy / DMG

- CPU: Sharp LR35902
- CPU clock: **4.194304 MHz**
- CPU speed: one normal CPU machine cycle is 4 clock periods
- Address bus: 16 bits
- Work RAM: **8 KiB**
- Video RAM: **8 KiB**
- Display: **160 × 144 pixels**
- OAM: 160 bytes for 40 sprites
- Maximum hardware sprites considered per scanline: 10
- Sprite sizes: 8×8 or 8×16
- Audio: four hardware channels
- Nominal frame rate: approximately **59.73 Hz**

### Game Boy Color / CGB

The CGB retains the LR35902-compatible instruction set while adding hardware features including:

- 32 KiB WRAM, divided into banks
- 16 KiB VRAM, divided into two banks
- Double-speed CPU operation
- CGB color palettes
- Additional registers and DMA features

At double speed the CGB CPU runs at approximately **8.388608 MHz**.

### Super Game Boy

A Super Game Boy is an SNES-based adapter. Its Game Boy CPU does not simply become a faster ordinary Game Boy CPU. The SGB environment adds SNES-side facilities and changes the effective timing of the Game Boy hardware.

The commonly documented SGB clock is approximately **4.295454 MHz**, corresponding to a higher nominal frame rate than the DMG.

---

## 2.1 Memory Map

The standard CPU address map is:

| Address | Size | Description |
|---|---:|---|
| `0000-3FFF` | 16 KiB | ROM bank 00, normally fixed |
| `4000-7FFF` | 16 KiB | Switchable ROM bank |
| `8000-9FFF` | 8 KiB | VRAM; CGB can select bank 0 or 1 |
| `A000-BFFF` | 8 KiB | Cartridge external RAM/RTC area, if supported |
| `C000-CFFF` | 4 KiB | WRAM bank 0 |
| `D000-DFFF` | 4 KiB | WRAM bank 1 on DMG; selectable bank 1-7 on CGB |
| `E000-FDFF` | 7.5 KiB | Echo of `C000-DDFF` |
| `FE00-FE9F` | 160 B | OAM |
| `FEA0-FEFF` | 96 B | Unusable/reserved |
| `FF00-FF7F` | 128 B | I/O registers |
| `FF80-FFFE` | 127 B | HRAM |
| `FFFF` | 1 B | Interrupt Enable register |

The echo region mirrors `C000-DDFF`. Nintendo documentation discourages using it directly. The CGB adds banked WRAM and VRAM behavior not present on the original DMG. citeturn0search12

### Important correction to Version 1.01

Version 1.01's `D000-DFFF` entry called this simply "Work RAM Bank 1." That is adequate for DMG terminology but incomplete for CGB. On CGB, `D000-DFFF` selects WRAM bank 1 through 7 using `SVBK`.

---

## 2.2 I/O Register Map

The following is the core DMG register map:

| Address | Name | Function |
|---|---|---|
| `FF00` | P1/JOYP | Joypad |
| `FF01` | SB | Serial transfer data |
| `FF02` | SC | Serial transfer control |
| `FF04` | DIV | Divider |
| `FF05` | TIMA | Timer counter |
| `FF06` | TMA | Timer modulo |
| `FF07` | TAC | Timer control |
| `FF0F` | IF | Interrupt flags |
| `FF10-FF26` | APU | Sound registers |
| `FF30-FF3F` | Wave RAM | Channel 3 wave pattern |
| `FF40` | LCDC | LCD control |
| `FF41` | STAT | LCD status |
| `FF42` | SCY | Background Y scroll |
| `FF43` | SCX | Background X scroll |
| `FF44` | LY | Current LCD line |
| `FF45` | LYC | LY compare |
| `FF46` | DMA | OAM DMA |
| `FF47` | BGP | Background palette |
| `FF48` | OBP0 | Object palette 0 |
| `FF49` | OBP1 | Object palette 1 |
| `FF4A` | WY | Window Y |
| `FF4B` | WX | Window X |

There are additional CGB-specific registers in the `FF4D+` and related ranges.

---

## 2.3 Cartridge Header

The cartridge header occupies `0100-014F`.

| Address | Meaning |
|---|---|
| `0100-0103` | Entry point |
| `0104-0133` | Nintendo logo data |
| `0134-0143` | Title / CGB flag area |
| `0144-0145` | New licensee code |
| `0146` | SGB flag |
| `0147` | Cartridge type |
| `0148` | ROM size |
| `0149` | RAM size |
| `014A` | Destination code |
| `014B` | Old licensee code |
| `014C` | Mask ROM version |
| `014D` | Header checksum |
| `014E-014F` | Global checksum |

### `0100-0103`: Entry point

A common cartridge entry point is:

```asm
NOP
JP $0150
```

The boot ROM transfers execution to the cartridge entry point after its checks have completed.

### `0104-0133`: Nintendo logo

This is a 48-byte graphic-data field. On DMG boot, the built-in boot ROM verifies the expected logo data before proceeding.

### `0134-0143`: Title and CGB flag

This area historically contains the game title. On later cartridge formats, `0143` is the **CGB flag**, not a "CBC flag."

`0143`:

- `80h`: supports CGB features but can run on earlier hardware
- `C0h`: CGB-only
- other values: ordinary/non-CGB designation as applicable

### `0144-0145`: New licensee code

Two ASCII characters identifying the publisher under the newer licensee-code system.

### `0146`: SGB flag

- `00h`: no SGB features
- `03h`: SGB functions supported

### `0147`: Cartridge type

Common cartridge types include:

| Value | Type |
|---:|---|
| `00` | ROM ONLY |
| `01` | MBC1 |
| `02` | MBC1 + RAM |
| `03` | MBC1 + RAM + BATTERY |
| `05` | MBC2 |
| `06` | MBC2 + BATTERY |
| `08` | ROM + RAM |
| `09` | ROM + RAM + BATTERY |
| `0F` | MBC3 + TIMER + BATTERY |
| `10` | MBC3 + TIMER + RAM + BATTERY |
| `11` | MBC3 |
| `12` | MBC3 + RAM |
| `13` | MBC3 + RAM + BATTERY |
| `19` | MBC5 |
| `1A` | MBC5 + RAM |
| `1B` | MBC5 + RAM + BATTERY |
| `1C` | MBC5 + RUMBLE |
| `1D` | MBC5 + RUMBLE + RAM |
| `1E` | MBC5 + RUMBLE + RAM + BATTERY |

Additional cartridge types exist and should be documented when supporting the full cartridge ecosystem.

### `0148`: ROM size

This is a size code, not simply a literal bank number. Standard codes include:

- `00`: 32 KiB
- `01`: 64 KiB
- `02`: 128 KiB
- `03`: 256 KiB
- `04`: 512 KiB
- `05`: 1 MiB
- `06`: 2 MiB
- `07`: 4 MiB
- `08`: 8 MiB
- `52`: 1.1 MiB
- `53`: 1.2 MiB
- `54`: 1.5 MiB

### `0149`: RAM size

Common values:

- `00`: no external RAM
- `01`: 2 KiB
- `02`: 8 KiB
- `03`: 32 KiB
- `04`: 128 KiB
- `05`: 64 KiB

### `014A`: Destination code

- `00`: Japanese
- `01`: non-Japanese

### `014B`: Old licensee code

`33h` indicates that the newer licensee code at `0144-0145` should be used.

### `014C`: Mask ROM version

The cartridge revision number.

### `014D`: Header checksum

The checksum covers `0134-014C`.

The standard check can be expressed as:

```text
x = 0
for address = 0134h through 014Ch:
    x = x - cartridge[address] - 1
```

The stored value at `014D` is `x & FF`.

Equivalently:

```text
(sum of bytes at 0134h-014Ch + 25) & FF == 0
```

### `014E-014F`: Global checksum

This is a 16-bit checksum over the cartridge data. It is generally not used by the DMG boot ROM as a boot-blocking verification in the same way as the Nintendo logo/header checksum.

---

# 2.4 Cartridge MBCs

## MBC1

MBC1 supports ROM banking and optional RAM banking.

### `0000-1FFF`

RAM enable:

- `0Ah`: enable external RAM
- other values: disable

Only the low nibble is relevant to the conventional RAM-enable test.

### `2000-3FFF`

Selects the lower five bits of the ROM bank number.

Writing zero selects bank 1 in the switchable ROM area rather than bank 0.

### `4000-5FFF`

Depending on the current mode, this selects:

- the upper ROM bank bits, or
- the external RAM bank

### `6000-7FFF`

Banking mode:

- `00`: ROM banking mode
- `01`: RAM banking mode

MBC1 has historically documented limitations around the maximum practical ROM and RAM configurations. The banking mode must be implemented correctly rather than reduced to a simple "ROM size/RAM size" switch.

## MBC2

MBC2 provides:

- up to 2 MiB of ROM addressing
- 512 × 4-bit internal RAM
- battery-backed RAM on supported cartridges

The low address bit 8 selects the function of writes in the `0000-3FFF` range:

- address bit 8 = 0: RAM enable
- address bit 8 = 1: ROM bank selection

MBC2 RAM reads return the stored low nibble with the upper bits behaving according to the hardware's documented open/high behavior. Emulators should follow tested hardware behavior rather than assuming ordinary 8-bit RAM.

## MBC3

MBC3 supports:

- ROM banking
- external RAM
- a real-time clock on cartridges that include one

### `0000-1FFF`

RAM/RTC enable.

### `2000-3FFF`

Select ROM bank. Bank 0 is remapped to bank 1 for the switchable area.

### `4000-5FFF`

Select:

- `00-03`: RAM bank
- `08-0C`: RTC register

### `6000-7FFF`

RTC latch sequence:

```text
write 00
write 01
```

The transition latches the current RTC values for reading.

## MBC5

MBC5 uses a 9-bit ROM bank number.

### `0000-1FFF`

RAM enable.

### `2000-2FFF`

Low 8 bits of ROM bank number.

### `3000-3FFF`

Bit 8 of ROM bank number.

Unlike MBC1 and MBC3, MBC5 does not map ROM bank zero to bank one in the same way. Bank zero is valid in the switchable area.

### `4000-5FFF`

Selects external RAM bank, with the upper control bit also used by rumble-capable cartridges according to cartridge hardware.

### `6000-7FFF`

Unused by ordinary MBC5 banking.

---

# 3. Hardware Details and I/O Registers

## 3.1 Joypad

`FF00` is the P1/JOYP register.

The lower four bits report selected inputs as active-low.

| Bit | Function |
|---:|---|
| 7 | Unused/high |
| 6 | Unused/high |
| 5 | Select action buttons |
| 4 | Select directional buttons |
| 3 | Down / Start |
| 2 | Up / Select |
| 1 | Left / B |
| 0 | Right / A |

Selection bits are active-low:

- bit 5 = 0 selects A/B/Select/Start
- bit 4 = 0 selects Right/Left/Up/Down

If neither group is selected, the lower four bits do not represent ordinary button states.

The joypad interrupt is requested on the appropriate input transition.

---

## 3.2 Serial

### `FF01`: SB

Serial transfer data register.

### `FF02`: SC

Serial control.

Important DMG bits:

- bit 7: transfer start
- bit 0: clock source
  - `0`: external clock
  - `1`: internal clock

The internal serial clock is nominally 8192 Hz on DMG.

Serial transfer completion requests the serial interrupt.

---

## 3.3 Timer

### `FF04`: DIV

The divider register exposes the upper portion of an internal divider counter.

Writing any value to `FF04` resets the divider to zero. This should not be modeled merely as "write the value back to zero" because the underlying divider timing and interactions with TIMA matter for hardware-accurate emulation.

### `FF05`: TIMA

Timer counter.

When the selected timer input causes TIMA to overflow, TIMA is reloaded from TMA and the timer interrupt is requested. Exact overflow/reload timing includes hardware-specific behavior that matters for cycle-accurate emulation.

### `FF06`: TMA

Timer modulo. This value is used to reload TIMA following an overflow.

### `FF07`: TAC

| Bit | Meaning |
|---:|---|
| 2 | Timer enable |
| 1-0 | Timer frequency |

The frequency selections are:

| TAC 1-0 | Input frequency |
|---:|---:|
| `00` | 4096 Hz |
| `01` | 262144 Hz |
| `10` | 65536 Hz |
| `11` | 16384 Hz |

These are derived from the 4.194304 MHz base clock on DMG.

---

## 3.4 Interrupts

### `FF0F`: IF

Interrupt Flag.

### `FFFF`: IE

Interrupt Enable.

Interrupt bits:

| Bit | Vector | Source |
|---:|---:|---|
| 0 | `0040` | V-Blank |
| 1 | `0048` | LCD STAT |
| 2 | `0050` | Timer |
| 3 | `0058` | Serial |
| 4 | `0060` | Joypad |

When multiple enabled interrupts are pending, lower bit numbers have higher hardware priority.

### Interrupt sequence

When an enabled interrupt is accepted:

1. The CPU clears IME.
2. The current PC is pushed onto the stack.
3. The CPU jumps to the interrupt vector.
4. `RETI` can later restore interrupt enabling.

`EI` does not make interrupts active immediately at the exact same instruction boundary. Its enable effect is delayed by the documented CPU behavior.

`DI` disables maskable interrupts.

---

## 3.5 Audio

The original Game Boy APU provides four channels:

1. Channel 1: square wave with frequency sweep
2. Channel 2: square wave
3. Channel 3: programmable wave table
4. Channel 4: noise generator

Core register ranges:

### Channel 1

- `FF10`: sweep
- `FF11`: duty/length
- `FF12`: envelope
- `FF13`: frequency low
- `FF14`: frequency high/control

### Channel 2

- `FF16`: duty/length
- `FF17`: envelope
- `FF18`: frequency low
- `FF19`: frequency high/control

### Channel 3

- `FF1A`: DAC/channel enable
- `FF1B`: length
- `FF1C`: output level
- `FF1D`: frequency low
- `FF1E`: frequency high/control
- `FF30-FF3F`: wave RAM

### Channel 4

- `FF20`: length
- `FF21`: envelope
- `FF22`: polynomial counter
- `FF23`: control

### Master audio

- `FF24`: master volume/output
- `FF25`: channel routing
- `FF26`: master enable/status

The original Version 1.01 wording "Quadrangle" should be corrected to **square wave**.

---

## 3.6 LCD

### `FF40`: LCDC

| Bit | Meaning |
|---:|---|
| 7 | LCD enable |
| 6 | Window tile map: `0=9800`, `1=9C00` |
| 5 | Window enable |
| 4 | Tile-data addressing mode |
| 3 | BG tile map: `0=9800`, `1=9C00` |
| 2 | OBJ size: `0=8×8`, `1=8×16` |
| 1 | OBJ enable |
| 0 | BG/window display enable on DMG |

For bit 4:

- `1`: tile data at `8000-8FFF`, indices interpreted as unsigned
- `0`: tile data at `8800-97FF`, indices interpreted as signed relative to the `9000` region

This is more precise than simply saying that bit 4 selects `8800-97FF` versus `8000-8FFF`.

### `FF41`: STAT

| Bit | Function |
|---:|---|
| 6 | LYC=LY interrupt enable |
| 5 | Mode 2 interrupt enable |
| 4 | Mode 1 interrupt enable |
| 3 | Mode 0 interrupt enable |
| 2 | LYC=LY coincidence flag |
| 1-0 | LCD mode |

Modes:

- `0`: H-Blank
- `1`: V-Blank
- `2`: OAM search
- `3`: LCD transfer

### `FF42`: SCY

Background Y scroll.

### `FF43`: SCX

Background X scroll.

### `FF44`: LY

Current LCD line.

The visible display covers lines `0-143`; V-Blank follows on lines `144-153`.

### `FF45`: LYC

LY comparison value.

### `FF46`: DMA

Writing a value `XX` starts an OAM DMA transfer from:

```text
XX00-XX9F
```

to:

```text
FE00-FE9F
```

The exact CPU bus-access restrictions during DMA should be modeled for hardware-accurate emulation.

### `FF47`: BGP

DMG background palette.

### `FF48`: OBP0

DMG object palette 0.

### `FF49`: OBP1

DMG object palette 1.

### `FF4A`: WY

Window Y position.

### `FF4B`: WX

Window X position. The displayed window X coordinate is related to the register value by the hardware's `WX - 7` convention.

---


# 4A. Instructions

This section groups the LR35902 instruction set by operation rather than by opcode value. Each subsection describes the instruction form, operands, operation, flags, and the addressing form used by the instruction.

Notation:

- `n8`: 8-bit immediate value
- `n16`: 16-bit immediate value
- `e8`: signed 8-bit relative offset
- `a8`: 8-bit address offset in the `$FF00-$FFFF` I/O page
- `a16`: 16-bit absolute address
- `r8`: 8-bit register (`A B C D E H L`)
- `r16`: 16-bit register pair (`BC DE HL SP`)
- `(HL)`: byte in memory addressed by HL
- `(BC)`, `(DE)`: byte in memory addressed by BC or DE
- `(a16)`: byte in memory at the supplied 16-bit address
- `(C)`: byte in memory at `$FF00 + C`

## 4A.1 Immediate value load

### `LD r8,n8`

*(Opcodes: `06` [B], `0E` [C], `16` [D], `1E` [E], `26` [H], `2E` [L], `3E` [A])*

Loads an 8-bit immediate value into an 8-bit register.

```asm
LD B,n8
LD C,n8
LD D,n8
LD E,n8
LD H,n8
LD L,n8
LD A,n8
```

Operation:

```text
r8 <- n8
```

Flags:

```text
Z N H C
- - - -
```

The instruction is 2 bytes long and takes 2 M-cycles.

### `LD (HL),n8`

*(Opcode: `36`)*

Loads an 8-bit immediate value directly into the memory location addressed by HL.

```text
(HL) <- n8
```

Flags:

```text
Z N H C
- - - -
```

The instruction is 2 bytes long and takes 3 M-cycles.

### `LD r16,n16`

*(Opcodes: `01` [BC], `11` [DE], `21` [HL], `31` [SP])*

Loads a 16-bit immediate value into a register pair.

```asm
LD BC,n16
LD DE,n16
LD HL,n16
LD SP,n16
```

Operation:

```text
r16 <- n16
```

Flags are unaffected. The instruction is 3 bytes long and takes 3 M-cycles.

---

## 4A.2 Register-to-register load

### `LD r8,r8`

*(Opcodes: `40`-`7F` range, excluding `76` and `(HL)` memory stores `70`-`75`, `77`)*

Copies an 8-bit register value to another 8-bit register.

```text
destination <- source
```

Examples:

```asm
LD A,B
LD C,D
LD H,L
LD A,A
```

Flags are unaffected.

When either operand is `(HL)`, the instruction accesses memory and takes 2 M-cycles. Register-to-register forms take 1 M-cycle.

`LD (HL),(HL)` is not an instruction. Opcode `76h` is `HALT`.

---

## 4A.3 Memory load through BC or DE

### `LD (BC),A`

*(Opcode: `02`)*

Stores A at the address contained in BC.

```text
(BC) <- A
```

Flags are unaffected. Takes 2 M-cycles.

### `LD A,(BC)`

*(Opcode: `0A`)*

Loads A from the address contained in BC.

```text
A <- (BC)
```

Flags are unaffected. Takes 2 M-cycles.

### `LD (DE),A`

*(Opcode: `12`)*

Stores A at the address contained in DE.

### `LD A,(DE)`

*(Opcode: `1A`)*

Loads A from the address contained in DE.

Both instructions leave flags unchanged and take 2 M-cycles.

---

## 4A.4 HL auto-increment and auto-decrement loads

### `LD (HL+),A`

*(Opcode: `22`)*

Stores A at `(HL)`, then increments HL.

```text
(HL) <- A
HL <- HL + 1
```

### `LD A,(HL+)`

*(Opcode: `2A`)*

Loads A from `(HL)`, then increments HL.

```text
A <- (HL)
HL <- HL + 1
```

### `LD (HL-),A`

*(Opcode: `32`)*

Stores A at `(HL)`, then decrements HL.

### `LD A,(HL-)`

*(Opcode: `3A`)*

Loads A from `(HL)`, then decrements HL.

These instructions do not affect flags and take 2 M-cycles.

---

## 4A.5 Absolute-address loads

### `LD (a16),A`

*(Opcode: `EA`)*

Stores A at a 16-bit absolute address.

```text
(a16) <- A
```

The instruction is 3 bytes long and takes 4 M-cycles.

### `LD A,(a16)`

*(Opcode: `FA`)*

Loads A from a 16-bit absolute address.

```text
A <- (a16)
```

The instruction is 3 bytes long and takes 4 M-cycles.

Flags are unaffected.

---

## 4A.6 High-memory loads

These instructions access the `$FF00-$FFFF` region.

### `LDH (a8),A`

*(Opcode: `E0`)*

Stores A at:

```text
$FF00 + a8
```

Equivalent address calculation:

```text
address <- $FF00 + zero_extend(a8)
```

The instruction is 2 bytes long and takes 3 M-cycles.

### `LDH A,(a8)`

*(Opcode: `F0`)*

Loads A from:

```text
$FF00 + a8
```

The instruction is 2 bytes long and takes 3 M-cycles.

### `LD (C),A`

*(Opcode: `E2`)*

The LR35902 instruction encoding is conventionally documented as:

```asm
LD ($FF00+C),A
```

It stores A at `$FF00 + C`.

It is 1 byte and takes 2 M-cycles.

### `LD A,(C)`

*(Opcode: `F2`)*

Loads A from `$FF00 + C`.

It is 1 byte and takes 2 M-cycles.

---

## 4A.7 Stack and register-pair transfers

### `PUSH r16`

*(Opcodes: `C5` [BC], `D5` [DE], `E5` [HL], `F5` [AF])*

Pushes a 16-bit register pair onto the stack.

```asm
PUSH BC
PUSH DE
PUSH HL
PUSH AF
```

The stack pointer is decremented and the register pair is written to the stack.

The instruction takes 4 M-cycles.

### `POP r16`

*(Opcodes: `C1` [BC], `D1` [DE], `E1` [HL], `F1` [AF])*

Pops a 16-bit value from the stack.

```asm
POP BC
POP DE
POP HL
POP AF
```

The instruction takes 3 M-cycles.

For `POP AF`, the lower four bits of F are forced to zero.

Flags are otherwise restored from the popped AF value.

---

## 4A.8 Stack-pointer and HL transfers

### `LD SP,HL`

*(Opcode: `F9`)*

Copies HL into SP.

```text
SP <- HL
```

Flags are unaffected. Takes 2 M-cycles.

### `LD HL,SP+e8`

*(Opcode: `F8`)*

Adds the signed 8-bit value `e8` to SP and stores the result in HL.

```text
HL <- SP + sign_extend(e8)
```

The instruction is 2 bytes long and takes 3 M-cycles.

Flags:

```text
Z = 0
N = 0
H = half-carry from bit 3
C = carry from bit 7
```

### `LD (a16),SP`

*(Opcode: `08`)*

Stores the 16-bit SP value at an absolute address, low byte first.

The instruction is 3 bytes long and takes 5 M-cycles.

Flags are unaffected.

---

## 4A.9 8-bit increment

### `INC r8`

*(Opcodes: `04` [B], `0C` [C], `14` [D], `1C` [E], `24` [H], `2C` [L], `3C` [A])*

Increments an 8-bit register.

```text
r8 <- r8 + 1
```

Flags:

```text
Z = set if result is zero
N = 0
H = set on carry from bit 3 to bit 4
C = unchanged
```

Register forms take 1 M-cycle.

### `INC (HL)`

*(Opcode: `34`)*

Increments the byte in memory addressed by HL.

Flags are the same as `INC r8`.

Takes 3 M-cycles.

---

## 4A.10 8-bit decrement

### `DEC r8`

*(Opcodes: `05` [B], `0D` [C], `15` [D], `1D` [E], `25` [H], `2D` [L], `3D` [A])*

Decrements an 8-bit register.

```text
r8 <- r8 - 1
```

Flags:

```text
Z = set if result is zero
N = 1
H = set on borrow from bit 4
C = unchanged
```

Register forms take 1 M-cycle.

### `DEC (HL)`

*(Opcode: `35`)*

Decrements the byte in memory addressed by HL.

Takes 3 M-cycles.

---

## 4A.11 16-bit increment

### `INC r16`

*(Opcodes: `03` [BC], `13` [DE], `23` [HL], `33` [SP])*

Increments a 16-bit register pair.

```asm
INC BC
INC DE
INC HL
INC SP
```

Flags are unaffected.

The instruction takes 2 M-cycles.

---

## 4A.12 16-bit decrement

### `DEC r16`

*(Opcodes: `0B` [BC], `1B` [DE], `2B` [HL], `3B` [SP])*

Decrements a 16-bit register pair.

```asm
DEC BC
DEC DE
DEC HL
DEC SP
```

Flags are unaffected.

The instruction takes 2 M-cycles.

---

## 4A.13 8-bit addition

### `ADD A,r8`

*(Opcodes: `80` [B], `81` [C], `82` [D], `83` [E], `84` [H], `85` [L], `86` [(HL)], `87` [A])*

Adds an 8-bit register or `(HL)` to A.

```text
A <- A + r8
```

Flags:

```text
Z = result is zero
N = 0
H = half-carry
C = carry
```

Register forms take 1 M-cycle. `(HL)` takes 2 M-cycles.

### `ADD A,n8`

*(Opcode: `C6`)*

Adds an immediate 8-bit value to A.

Takes 2 M-cycles.

---

## 4A.14 Add with carry

### `ADC A,r8`

*(Opcodes: `88` [B], `89` [C], `8A` [D], `8B` [E], `8C` [H], `8D` [L], `8E` [(HL)], `8F` [A])*

Adds an operand and the current carry flag to A.

```text
A <- A + r8 + C
```

Flags:

```text
Z = result is zero
N = 0
H = half-carry
C = carry
```

### `ADC A,n8`

*(Opcode: `CE`)*

Immediate form. Takes 2 M-cycles.

---

## 4A.15 16-bit addition

### `ADD HL,r16`

*(Opcodes: `09` [BC], `19` [DE], `29` [HL], `39` [SP])*

Adds a 16-bit register pair to HL.

```text
HL <- HL + r16
```

Flags:

```text
Z = unchanged
N = 0
H = half-carry from bit 11
C = carry from bit 15
```

Takes 2 M-cycles.

### `ADD SP,e8`

*(Opcode: `E8`)*

Adds a signed 8-bit value to SP.

```text
SP <- SP + sign_extend(e8)
```

Flags:

```text
Z = 0
N = 0
H = carry from bit 3
C = carry from bit 7
```

Takes 4 M-cycles.

---

## 4A.16 Subtraction

### `SUB r8`

*(Opcodes: `90` [B], `91` [C], `92` [D], `93` [E], `94` [H], `95` [L], `96` [(HL)], `97` [A])*

Subtracts an operand from A.

```text
A <- A - r8
```

Flags:

```text
Z = result is zero
N = 1
H = half-borrow
C = borrow
```

### `SUB n8`

*(Opcode: `D6`)*

Subtracts an immediate value from A.

Takes 2 M-cycles.

---

## 4A.17 Subtraction with borrow

### `SBC A,r8`

*(Opcodes: `98` [B], `99` [C], `9A` [D], `9B` [E], `9C` [H], `9D` [L], `9E` [(HL)], `9F` [A])*

Subtracts an operand and the current carry flag from A.

```text
A <- A - r8 - C
```

Flags:

```text
Z = result is zero
N = 1
H = half-borrow
C = borrow
```

### `SBC A,n8`

*(Opcode: `DE`)*

Immediate form. Takes 2 M-cycles.

---

## 4A.18 Logical AND

### `AND r8`

*(Opcodes: `A0` [B], `A1` [C], `A2` [D], `A3` [E], `A4` [H], `A5` [L], `A6` [(HL)], `A7` [A])*

Performs a bitwise AND between A and the operand.

```text
A <- A AND r8
```

Flags:

```text
Z = result is zero
N = 0
H = 1
C = 0
```

### `AND n8`

*(Opcode: `E6`)*

Immediate form. Takes 2 M-cycles.

---

## 4A.19 Logical OR

### `OR r8`

*(Opcodes: `B0` [B], `B1` [C], `B2` [D], `B3` [E], `B4` [H], `B5` [L], `B6` [(HL)], `B7` [A])*

Performs a bitwise OR.

```text
A <- A OR r8
```

Flags:

```text
Z = result is zero
N = 0
H = 0
C = 0
```

### `OR n8`

*(Opcode: `F6`)*

Immediate form. Takes 2 M-cycles.

---

## 4A.20 Logical XOR

### `XOR r8`

*(Opcodes: `A8` [B], `A9` [C], `AA` [D], `AB` [E], `AC` [H], `AD` [L], `AE` [(HL)], `AF` [A])*

Performs a bitwise exclusive OR.

```text
A <- A XOR r8
```

Flags:

```text
Z = result is zero
N = 0
H = 0
C = 0
```

### `XOR n8`

*(Opcode: `EE`)*

Immediate form. Takes 2 M-cycles.

---

## 4A.21 Compare

### `CP r8`

*(Opcodes: `B8` [B], `B9` [C], `BA` [D], `BB` [E], `BC` [H], `BD` [L], `BE` [(HL)], `BF` [A])*

Subtracts the operand from A only for flag calculation. A is unchanged.

```text
A - r8
```

Flags are set as for subtraction.

### `CP n8`

*(Opcode: `FE`)*

Immediate comparison.

```text
A - n8
```

A is unchanged.

---

## 4A.22 Decimal adjust

### `DAA`

*(Opcode: `27`)*

Adjusts A after BCD addition or subtraction.

The adjustment depends on A and the N, H, and C flags.

After execution:

- Z is set according to the adjusted A value.
- N is preserved.
- H is cleared.
- C is determined by the decimal adjustment.

`DAA` is one of the instructions whose behavior should be implemented from the LR35902 rules rather than inferred from a generic Z80 implementation.

---

## 4A.23 Complement accumulator

### `CPL`

*(Opcode: `2F`)*

Complements every bit of A.

```text
A <- NOT A
```

Flags:

```text
Z = unchanged
N = 1
H = 1
C = unchanged
```

Takes 1 M-cycle.

---

## 4A.24 Set carry

### `SCF`

*(Opcode: `37`)*

Sets the carry flag.

```text
C <- 1
```

Flags:

```text
Z = unchanged
N = 0
H = 0
C = 1
```

Takes 1 M-cycle.

---

## 4A.25 Complement carry

### `CCF`

*(Opcode: `3F`)*

Complements the carry flag.

```text
C <- NOT C
```

Flags:

```text
Z = unchanged
N = 0
H = 0
C = inverted
```

Takes 1 M-cycle.

---

## 4A.26 Rotate and shift A

These four instructions operate specifically on A and have special Z-flag behavior.

### `RLCA`

*(Opcode: `07`)*

Rotate A left.

```text
old bit 7 -> C
old bit 7 -> bit 0
```

Flags:

```text
Z = 0
N = 0
H = 0
C = old bit 7
```

### `RLA`

*(Opcode: `17`)*

Rotate A left through carry.

```text
old bit 7 -> C
old C -> bit 0
```

Z is always cleared.

### `RRCA`

*(Opcode: `0F`)*

Rotate A right.

```text
old bit 0 -> C
old bit 0 -> bit 7
```

Z is always cleared.

### `RRA`

*(Opcode: `1F`)*

Rotate A right through carry.

```text
old bit 0 -> C
old C -> bit 7
```

Z is always cleared.

All four instructions take 1 M-cycle.

---

## 4A.27 Conditional and unconditional relative jumps

### `JR e8`

*(Opcode: `18`)*

Adds a signed 8-bit displacement to PC.

```text
PC <- PC + sign_extend(e8)
```

Takes 3 M-cycles.

### `JR NZ,e8`

*(Opcode: `20`)*

Branches when Z is clear.

```text
if Z == 0:
    PC <- PC + sign_extend(e8)
```

Takes 3 M-cycles when taken and 2 when not taken.

### `JR Z,e8`

*(Opcode: `28`)*

Branches when Z is set.

### `JR NC,e8`

*(Opcode: `30`)*

Branches when C is clear.

### `JR C,e8`

*(Opcode: `38`)*

Branches when C is set.

All conditional JR instructions use 3/2 M-cycles for taken/not-taken execution.

---

## 4A.28 Conditional and unconditional absolute jumps

### `JP a16`

*(Opcode: `C3`)*

```text
PC <- a16
```

Takes 4 M-cycles.

### `JP NZ,a16` *(Opcode: `C2`)*
### `JP Z,a16` *(Opcode: `CA`)*
### `JP NC,a16` *(Opcode: `D2`)*
### `JP C,a16` *(Opcode: `DA`)*

Conditional absolute jumps.

Taken: 4 M-cycles.  
Not taken: 3 M-cycles.

### `JP HL`

*(Opcode: `E9`)*

```text
PC <- HL
```

Takes 1 M-cycle.

---

## 4A.29 Calls

### `CALL a16`

*(Opcode: `CD`)*

Pushes the address of the next instruction and jumps to `a16`.

Takes 6 M-cycles.

### Conditional CALL

```asm
CALL NZ,a16  ; (Opcode: C4)
CALL Z,a16   ; (Opcode: CC)
CALL NC,a16  ; (Opcode: D4)
CALL C,a16   ; (Opcode: DC)
```

Taken: 6 M-cycles.  
Not taken: 3 M-cycles.

---

## 4A.30 Returns

### `RET`

*(Opcode: `C9`)*

Pops the return address from the stack.

Takes 4 M-cycles.

### Conditional RET

```asm
RET NZ  ; (Opcode: C0)
RET Z   ; (Opcode: C8)
RET NC  ; (Opcode: D0)
RET C   ; (Opcode: D8)
```

Taken: 5 M-cycles.  
Not taken: 2 M-cycles.

### `RETI`

*(Opcode: `D9`)*

Returns from an interrupt and enables maskable interrupts.

Takes 4 M-cycles.

---

## 4A.31 Restart instructions

### `RST t`

*(Opcodes: `C7` [$00], `CF` [$08], `D7` [$10], `DF` [$18], `E7` [$20], `EF` [$28], `F7` [$30], `FF` [$38])*

Performs a one-byte call to a fixed address.

Valid targets:

```text
RST $00
RST $08
RST $10
RST $18
RST $20
RST $28
RST $30
RST $38
```

The current PC is pushed onto the stack.

Each instruction takes 4 M-cycles.

---

## 4A.32 Interrupt control

### `DI`

*(Opcode: `F3`)*

Disables maskable interrupts.

```text
IME <- 0
```

Takes 1 M-cycle.

### `EI`

*(Opcode: `FB`)*

Requests that maskable interrupts become enabled after the documented EI delay.

```text
IME <- 1
```

Takes 1 M-cycle.

For an emulator, `EI` should not be implemented as an immediate same-cycle change to interrupt acceptance.

---

## 4A.33 HALT

### `HALT`

*(Opcode: `76`)*

Stops normal instruction execution until the CPU receives the condition that resumes it.

HALT behavior is affected by the interrupt state, including the well-known HALT bug behavior on the LR35902. A cycle-accurate emulator must model this rather than treating HALT as a permanently blocking instruction.

Takes 1 M-cycle when entering HALT.

---

## 4A.34 STOP

### `STOP 0`

*(Opcode: `10 00`)*

Stops the CPU and enters the hardware's low-power stop behavior.

The normal encoding is:

```text
10 00
```

The instruction occupies 2 bytes.

STOP behavior differs between DMG and CGB, particularly because CGB uses STOP in conjunction with speed switching. An emulator should implement the hardware-specific behavior rather than reducing STOP to a generic delay instruction.

---

## 4A.35 CB-prefixed rotate and shift

*(Opcodes: `CB 00` – `CB 3F`)*

The CB prefix provides:

```asm
RLC r8
RRC r8
RL r8
RR r8
SLA r8
SRA r8
SWAP r8
SRL r8
```

These instructions operate on one of:

```text
B C D E H L (HL) A
```

Except for `SWAP`, the operations use the carry flag as documented by their individual operation.

For CB-prefixed rotate/shift operations, Z is set if the result is zero.

---

## 4A.36 CB-prefixed bit test

### `BIT b,r8`

*(Opcodes: `CB 40` – `CB 7F`)*

Tests bit `b` without modifying the operand.

```text
Z <- NOT bit_b(r8)
N <- 0
H <- 1
C <- unchanged
```

For `(HL)`, the instruction takes 3 M-cycles. Register forms take 2 M-cycles.

---

## 4A.37 CB-prefixed bit reset

### `RES b,r8`

*(Opcodes: `CB 80` – `CB BF`)*

Clears bit `b`.

```text
bit_b(r8) <- 0
```

Flags are unaffected.

Register forms take 2 M-cycles. `(HL)` takes 4 M-cycles.

---

## 4A.38 CB-prefixed bit set

### `SET b,r8`

*(Opcodes: `CB C0` – `CB FF`)*

Sets bit `b`.

```text
bit_b(r8) <- 1
```

Flags are unaffected.

Register forms take 2 M-cycles. `(HL)` takes 4 M-cycles.

---

## 4A.39 Instruction-category summary

| Category | Instruction forms |
|---|---|
| Immediate loads | `LD r8,n8`, `LD (HL),n8`, `LD r16,n16` |
| Register loads | `LD r8,r8` |
| BC/DE memory loads | `LD (BC),A`, `LD A,(BC)`, `LD (DE),A`, `LD A,(DE)` |
| HL auto-index loads | `LD (HL+),A`, `LD A,(HL+)`, `LD (HL-),A`, `LD A,(HL-)` |
| Absolute loads | `LD (a16),A`, `LD A,(a16)` |
| High-memory loads | `LDH (a8),A`, `LDH A,(a8)`, `LD (C),A`, `LD A,(C)` |
| Stack transfers | `PUSH`, `POP` |
| Stack/HL transfers | `LD SP,HL`, `LD HL,SP+e8`, `LD (a16),SP` |
| 8-bit increment | `INC r8`, `INC (HL)` |
| 8-bit decrement | `DEC r8`, `DEC (HL)` |
| 16-bit increment | `INC r16` |
| 16-bit decrement | `DEC r16` |
| Addition | `ADD` |
| Add with carry | `ADC` |
| 16-bit addition | `ADD HL,r16`, `ADD SP,e8` |
| Subtraction | `SUB` |
| Subtraction with borrow | `SBC` |
| AND | `AND` |
| OR | `OR` |
| XOR | `XOR` |
| Compare | `CP` |
| Decimal adjust | `DAA` |
| Complement | `CPL` |
| Carry control | `SCF`, `CCF` |
| A rotates | `RLCA`, `RLA`, `RRCA`, `RRA` |
| Relative jumps | `JR` |
| Absolute jumps | `JP` |
| Calls | `CALL` |
| Returns | `RET`, `RETI` |
| Restarts | `RST` |
| Interrupt control | `DI`, `EI` |
| CPU control | `HALT`, `STOP` |
| CB rotates/shifts | `RLC`, `RRC`, `RL`, `RR`, `SLA`, `SRA`, `SWAP`, `SRL` |
| CB bit tests | `BIT` |
| CB bit reset | `RES` |
| CB bit set | `SET` |

# 4. LR35902 Instruction Set

## 4.1 Registers and Flags

The CPU registers are:

- `A`: accumulator
- `F`: flags
- `B`, `C`, `D`, `E`, `H`, `L`: general-purpose 8-bit registers

Register pairs:

- `AF`
- `BC`
- `DE`
- `HL`

Special registers:

- `SP`: stack pointer
- `PC`: program counter

### F register

Only the upper four bits are CPU flags:

| Bit | Name | Meaning |
|---:|---|---|
| 7 | Z | Zero |
| 6 | N | Subtract |
| 5 | H | Half-carry |
| 4 | C | Carry |
| 3-0 | — | Always zero |

### Z

Set when the relevant result is zero.

### N

Set by subtraction operations and cleared by addition operations.

### H

Indicates a half-carry/half-borrow across bit 3 for 8-bit operations, or the corresponding low-nibble/low-byte boundary for relevant operations.

**Correction:** H is not a flag that exists only for BCD operations.

### C

Indicates carry out of bit 7 for 8-bit operations or bit 15 for 16-bit additions, with instruction-specific definitions for operations such as `ADD SP,e8`.

### Unused F bits

Bits 3-0 of F read as zero. Software should not treat them as ordinary writable flags.

---

## 4.2 Timing Convention

This manual uses **M-cycles**, matching modern GBZ80 documentation.

On the original DMG:

```text
1 M-cycle = 4 clock periods
```

Therefore:

```text
1 M-cycle = 4 / 4,194,304 seconds
```

or approximately 0.9537 microseconds.

A table entry such as `3/2` means:

- 3 M-cycles if the condition is taken
- 2 M-cycles if the condition is not taken

This corrects Version 1.01's ambiguous use of "cycles."

RGBDS documents instruction timings at 1 MHz as CPU cycles/M-cycles and 2 MHz in CGB double-speed mode. citeturn0search0

---

# 4.3 Complete Base Opcode Table

Flags are listed in the order:

```text
Z N H C
```

`-` means unaffected.

The following table covers all 256 opcode values. Eleven base opcodes are unused on the LR35902.

| `00` | `NOP` | 1 | 1 | - - - - |
| `01` | `LD BC,d16` | 3 | 3 | - - - - |
| `02` | `LD (BC),A` | 1 | 2 | - - - - |
| `03` | `INC BC` | 1 | 2 | - - - - |
| `04` | `INC B` | 1 | 1 | Z 0 H - |
| `05` | `DEC B` | 1 | 1 | Z 1 H - |
| `06` | `LD B,d8` | 2 | 2 | - - - - |
| `07` | `RLCA` | 1 | 1 | 0 0 0 C |
| `08` | `LD (a16),SP` | 3 | 5 | - - - - |
| `09` | `ADD HL,BC` | 1 | 2 | - 0 H C |
| `0A` | `LD A,(BC)` | 1 | 2 | - - - - |
| `0B` | `DEC BC` | 1 | 2 | - - - - |
| `0C` | `INC C` | 1 | 1 | Z 0 H - |
| `0D` | `DEC C` | 1 | 1 | Z 1 H - |
| `0E` | `LD C,d8` | 2 | 2 | - - - - |
| `0F` | `RRCA` | 1 | 1 | 0 0 0 C |
| `10` | `STOP 0` | 2 | 1 | - - - - |
| `11` | `LD DE,d16` | 3 | 3 | - - - - |
| `12` | `LD (DE),A` | 1 | 2 | - - - - |
| `13` | `INC DE` | 1 | 2 | - - - - |
| `14` | `INC D` | 1 | 1 | Z 0 H - |
| `15` | `DEC D` | 1 | 1 | Z 1 H - |
| `16` | `LD D,d8` | 2 | 2 | - - - - |
| `17` | `RLA` | 1 | 1 | 0 0 0 C |
| `18` | `JR r8` | 2 | 3 | - - - - |
| `19` | `ADD HL,DE` | 1 | 2 | - 0 H C |
| `1A` | `LD A,(DE)` | 1 | 2 | - - - - |
| `1B` | `DEC DE` | 1 | 2 | - - - - |
| `1C` | `INC E` | 1 | 1 | Z 0 H - |
| `1D` | `DEC E` | 1 | 1 | Z 1 H - |
| `1E` | `LD E,d8` | 2 | 2 | - - - - |
| `1F` | `RRA` | 1 | 1 | 0 0 0 C |
| `20` | `JR NZ,r8` | 2 | 3/2 | - - - - |
| `21` | `LD HL,d16` | 3 | 3 | - - - - |
| `22` | `LD (HL+),A` | 1 | 2 | - - - - |
| `23` | `INC HL` | 1 | 2 | - - - - |
| `24` | `INC H` | 1 | 1 | Z 0 H - |
| `25` | `DEC H` | 1 | 1 | Z 1 H - |
| `26` | `LD H,d8` | 2 | 2 | - - - - |
| `27` | `DAA` | 1 | 1 | Z - 0 C |
| `28` | `JR Z,r8` | 2 | 3/2 | - - - - |
| `29` | `ADD HL,HL` | 1 | 2 | - 0 H C |
| `2A` | `LD A,(HL+)` | 1 | 2 | - - - - |
| `2B` | `DEC HL` | 1 | 2 | - - - - |
| `2C` | `INC L` | 1 | 1 | Z 0 H - |
| `2D` | `DEC L` | 1 | 1 | Z 1 H - |
| `2E` | `LD L,d8` | 2 | 2 | - - - - |
| `2F` | `CPL` | 1 | 1 | - 1 1 - |
| `30` | `JR NC,r8` | 2 | 3/2 | - - - - |
| `31` | `LD SP,d16` | 3 | 3 | - - - - |
| `32` | `LD (HL-),A` | 1 | 2 | - - - - |
| `33` | `INC SP` | 1 | 2 | - - - - |
| `34` | `INC (HL)` | 1 | 3 | Z 0 H - |
| `35` | `DEC (HL)` | 1 | 3 | Z 1 H - |
| `36` | `LD (HL),d8` | 2 | 3 | - - - - |
| `37` | `SCF` | 1 | 1 | - 0 0 1 |
| `38` | `JR C,r8` | 2 | 3/2 | - - - - |
| `39` | `ADD HL,SP` | 1 | 2 | - 0 H C |
| `3A` | `LD A,(HL-)` | 1 | 2 | - - - - |
| `3B` | `DEC SP` | 1 | 2 | - - - - |
| `3C` | `INC A` | 1 | 1 | Z 0 H - |
| `3D` | `DEC A` | 1 | 1 | Z 1 H - |
| `3E` | `LD A,d8` | 2 | 2 | - - - - |
| `3F` | `CCF` | 1 | 1 | - 0 0 C |
| `40` | `LD B,B` | 1 | 1 | - - - - |
| `41` | `LD B,C` | 1 | 1 | - - - - |
| `42` | `LD B,D` | 1 | 1 | - - - - |
| `43` | `LD B,E` | 1 | 1 | - - - - |
| `44` | `LD B,H` | 1 | 1 | - - - - |
| `45` | `LD B,L` | 1 | 1 | - - - - |
| `46` | `LD B,(HL)` | 1 | 2 | - - - - |
| `47` | `LD B,A` | 1 | 1 | - - - - |
| `48` | `LD C,B` | 1 | 1 | - - - - |
| `49` | `LD C,C` | 1 | 1 | - - - - |
| `4A` | `LD C,D` | 1 | 1 | - - - - |
| `4B` | `LD C,E` | 1 | 1 | - - - - |
| `4C` | `LD C,H` | 1 | 1 | - - - - |
| `4D` | `LD C,L` | 1 | 1 | - - - - |
| `4E` | `LD C,(HL)` | 1 | 2 | - - - - |
| `4F` | `LD C,A` | 1 | 1 | - - - - |
| `50` | `LD D,B` | 1 | 1 | - - - - |
| `51` | `LD D,C` | 1 | 1 | - - - - |
| `52` | `LD D,D` | 1 | 1 | - - - - |
| `53` | `LD D,E` | 1 | 1 | - - - - |
| `54` | `LD D,H` | 1 | 1 | - - - - |
| `55` | `LD D,L` | 1 | 1 | - - - - |
| `56` | `LD D,(HL)` | 1 | 2 | - - - - |
| `57` | `LD D,A` | 1 | 1 | - - - - |
| `58` | `LD E,B` | 1 | 1 | - - - - |
| `59` | `LD E,C` | 1 | 1 | - - - - |
| `5A` | `LD E,D` | 1 | 1 | - - - - |
| `5B` | `LD E,E` | 1 | 1 | - - - - |
| `5C` | `LD E,H` | 1 | 1 | - - - - |
| `5D` | `LD E,L` | 1 | 1 | - - - - |
| `5E` | `LD E,(HL)` | 1 | 2 | - - - - |
| `5F` | `LD E,A` | 1 | 1 | - - - - |
| `60` | `LD H,B` | 1 | 1 | - - - - |
| `61` | `LD H,C` | 1 | 1 | - - - - |
| `62` | `LD H,D` | 1 | 1 | - - - - |
| `63` | `LD H,E` | 1 | 1 | - - - - |
| `64` | `LD H,H` | 1 | 1 | - - - - |
| `65` | `LD H,L` | 1 | 1 | - - - - |
| `66` | `LD H,(HL)` | 1 | 2 | - - - - |
| `67` | `LD H,A` | 1 | 1 | - - - - |
| `68` | `LD L,B` | 1 | 1 | - - - - |
| `69` | `LD L,C` | 1 | 1 | - - - - |
| `6A` | `LD L,D` | 1 | 1 | - - - - |
| `6B` | `LD L,E` | 1 | 1 | - - - - |
| `6C` | `LD L,H` | 1 | 1 | - - - - |
| `6D` | `LD L,L` | 1 | 1 | - - - - |
| `6E` | `LD L,(HL)` | 1 | 2 | - - - - |
| `6F` | `LD L,A` | 1 | 1 | - - - - |
| `70` | `LD (HL),B` | 1 | 2 | - - - - |
| `71` | `LD (HL),C` | 1 | 2 | - - - - |
| `72` | `LD (HL),D` | 1 | 2 | - - - - |
| `73` | `LD (HL),E` | 1 | 2 | - - - - |
| `74` | `LD (HL),H` | 1 | 2 | - - - - |
| `75` | `LD (HL),L` | 1 | 2 | - - - - |
| `76` | `HALT` | 1 | 1 | - - - - |
| `77` | `LD (HL),A` | 1 | 2 | - - - - |
| `78` | `LD A,B` | 1 | 1 | - - - - |
| `79` | `LD A,C` | 1 | 1 | - - - - |
| `7A` | `LD A,D` | 1 | 1 | - - - - |
| `7B` | `LD A,E` | 1 | 1 | - - - - |
| `7C` | `LD A,H` | 1 | 1 | - - - - |
| `7D` | `LD A,L` | 1 | 1 | - - - - |
| `7E` | `LD A,(HL)` | 1 | 2 | - - - - |
| `7F` | `LD A,A` | 1 | 1 | - - - - |
| `80` | `ADD A,B` | 1 | 1 | Z 0 H C |
| `81` | `ADD A,C` | 1 | 1 | Z 0 H C |
| `82` | `ADD A,D` | 1 | 1 | Z 0 H C |
| `83` | `ADD A,E` | 1 | 1 | Z 0 H C |
| `84` | `ADD A,H` | 1 | 1 | Z 0 H C |
| `85` | `ADD A,L` | 1 | 1 | Z 0 H C |
| `86` | `ADD A,(HL)` | 1 | 2 | Z 0 H C |
| `87` | `ADD A,A` | 1 | 1 | Z 0 H C |
| `88` | `ADC A,B` | 1 | 1 | Z 0 H C |
| `89` | `ADC A,C` | 1 | 1 | Z 0 H C |
| `8A` | `ADC A,D` | 1 | 1 | Z 0 H C |
| `8B` | `ADC A,E` | 1 | 1 | Z 0 H C |
| `8C` | `ADC A,H` | 1 | 1 | Z 0 H C |
| `8D` | `ADC A,L` | 1 | 1 | Z 0 H C |
| `8E` | `ADC A,(HL)` | 1 | 2 | Z 0 H C |
| `8F` | `ADC A,A` | 1 | 1 | Z 0 H C |
| `90` | `SUB B` | 1 | 1 | Z 1 H C |
| `91` | `SUB C` | 1 | 1 | Z 1 H C |
| `92` | `SUB D` | 1 | 1 | Z 1 H C |
| `93` | `SUB E` | 1 | 1 | Z 1 H C |
| `94` | `SUB H` | 1 | 1 | Z 1 H C |
| `95` | `SUB L` | 1 | 1 | Z 1 H C |
| `96` | `SUB (HL)` | 1 | 2 | Z 1 H C |
| `97` | `SUB A` | 1 | 1 | Z 1 H C |
| `98` | `SBC A,B` | 1 | 1 | Z 1 H C |
| `99` | `SBC A,C` | 1 | 1 | Z 1 H C |
| `9A` | `SBC A,D` | 1 | 1 | Z 1 H C |
| `9B` | `SBC A,E` | 1 | 1 | Z 1 H C |
| `9C` | `SBC A,H` | 1 | 1 | Z 1 H C |
| `9D` | `SBC A,L` | 1 | 1 | Z 1 H C |
| `9E` | `SBC A,(HL)` | 1 | 2 | Z 1 H C |
| `9F` | `SBC A,A` | 1 | 1 | Z 1 H C |
| `A0` | `AND B` | 1 | 1 | Z 0 1 0 |
| `A1` | `AND C` | 1 | 1 | Z 0 1 0 |
| `A2` | `AND D` | 1 | 1 | Z 0 1 0 |
| `A3` | `AND E` | 1 | 1 | Z 0 1 0 |
| `A4` | `AND H` | 1 | 1 | Z 0 1 0 |
| `A5` | `AND L` | 1 | 1 | Z 0 1 0 |
| `A6` | `AND (HL)` | 1 | 2 | Z 0 1 0 |
| `A7` | `AND A` | 1 | 1 | Z 0 1 0 |
| `A8` | `XOR B` | 1 | 1 | Z 0 0 0 |
| `A9` | `XOR C` | 1 | 1 | Z 0 0 0 |
| `AA` | `XOR D` | 1 | 1 | Z 0 0 0 |
| `AB` | `XOR E` | 1 | 1 | Z 0 0 0 |
| `AC` | `XOR H` | 1 | 1 | Z 0 0 0 |
| `AD` | `XOR L` | 1 | 1 | Z 0 0 0 |
| `AE` | `XOR (HL)` | 1 | 2 | Z 0 0 0 |
| `AF` | `XOR A` | 1 | 1 | Z 0 0 0 |
| `B0` | `OR B` | 1 | 1 | Z 0 0 0 |
| `B1` | `OR C` | 1 | 1 | Z 0 0 0 |
| `B2` | `OR D` | 1 | 1 | Z 0 0 0 |
| `B3` | `OR E` | 1 | 1 | Z 0 0 0 |
| `B4` | `OR H` | 1 | 1 | Z 0 0 0 |
| `B5` | `OR L` | 1 | 1 | Z 0 0 0 |
| `B6` | `OR (HL)` | 1 | 2 | Z 0 0 0 |
| `B7` | `OR A` | 1 | 1 | Z 0 0 0 |
| `B8` | `CP B` | 1 | 1 | Z 1 H C |
| `B9` | `CP C` | 1 | 1 | Z 1 H C |
| `BA` | `CP D` | 1 | 1 | Z 1 H C |
| `BB` | `CP E` | 1 | 1 | Z 1 H C |
| `BC` | `CP H` | 1 | 1 | Z 1 H C |
| `BD` | `CP L` | 1 | 1 | Z 1 H C |
| `BE` | `CP (HL)` | 1 | 2 | Z 1 H C |
| `BF` | `CP A` | 1 | 1 | Z 1 H C |
| `C0` | `RET NZ` | 1 | 2/5 | - - - - |
| `C1` | `POP BC` | 1 | 3 | - - - - |
| `C2` | `JP NZ,a16` | 3 | 4/3 | - - - - |
| `C3` | `JP a16` | 3 | 4 | - - - - |
| `C4` | `CALL NZ,a16` | 3 | 6/3 | - - - - |
| `C5` | `PUSH BC` | 1 | 4 | - - - - |
| `C6` | `ADD A,d8` | 2 | 2 | Z 0 H C |
| `C7` | `RST $00` | 1 | 4 | - - - - |
| `C8` | `RET Z` | 1 | 2/5 | - - - - |
| `C9` | `RET` | 1 | 4 | - - - - |
| `CA` | `JP Z,a16` | 3 | 4/3 | - - - - |
| `CB` | `PREFIX CB` | 2 | see CB | varies |
| `CC` | `CALL Z,a16` | 3 | 6/3 | - - - - |
| `CD` | `CALL a16` | 3 | 6 | - - - - |
| `CE` | `ADC A,d8` | 2 | 2 | Z 0 H C |
| `CF` | `RST $08` | 1 | 4 | - - - - |
| `D0` | `RET NC` | 1 | 2/5 | - - - - |
| `D1` | `POP DE` | 1 | 3 | - - - - |
| `D2` | `JP NC,a16` | 3 | 4/3 | - - - - |
| `D3` | — | — | — | Unused opcode |
| `D4` | `CALL NC,a16` | 3 | 6/3 | - - - - |
| `D5` | `PUSH DE` | 1 | 4 | - - - - |
| `D6` | `SUB d8` | 2 | 2 | Z 1 H C |
| `D7` | `RST $10` | 1 | 4 | - - - - |
| `D8` | `RET C` | 1 | 2/5 | - - - - |
| `D9` | `RETI` | 1 | 4 | - - - - |
| `DA` | `JP C,a16` | 3 | 4/3 | - - - - |
| `DB` | — | — | — | Unused opcode |
| `DC` | `CALL C,a16` | 3 | 6/3 | - - - - |
| `DD` | — | — | — | Unused opcode |
| `DE` | `SBC A,d8` | 2 | 2 | Z 1 H C |
| `DF` | `RST $18` | 1 | 4 | - - - - |
| `E0` | `LDH (C8),A` | 2 | 3 | - - - - |
| `E1` | `POP HL` | 1 | 3 | - - - - |
| `E2` | `LD ($FF00+C),A` | 1 | 2 | - - - - |
| `E3` | — | — | — | Unused opcode |
| `E4` | — | — | — | Unused opcode |
| `E5` | `PUSH HL` | 1 | 4 | - - - - |
| `E6` | `AND d8` | 2 | 2 | Z 0 1 0 |
| `E7` | `RST $20` | 1 | 4 | - - - - |
| `E8` | `ADD SP,e8` | 2 | 4 | 0 0 H C |
| `E9` | `JP HL` | 1 | 1 | - - - - |
| `EA` | `LD (a16),A` | 3 | 4 | - - - - |
| `EB` | — | — | — | Unused opcode |
| `EC` | — | — | — | Unused opcode |
| `ED` | — | — | — | Unused opcode |
| `EE` | `XOR d8` | 2 | 2 | Z 0 0 0 |
| `EF` | `RST $28` | 1 | 4 | - - - - |
| `F0` | `LDH A,(C8)` | 2 | 3 | - - - - |
| `F1` | `POP AF` | 1 | 3 | Z N H C |
| `F2` | `LD A,($FF00+C)` | 1 | 2 | - - - - |
| `F3` | `DI` | 1 | 1 | - - - - |
| `F4` | — | — | — | Unused opcode |
| `F5` | `PUSH AF` | 1 | 4 | - - - - |
| `F6` | `OR d8` | 2 | 2 | Z 0 0 0 |
| `F7` | `RST $30` | 1 | 4 | - - - - |
| `F8` | `LD HL,SP+e8` | 2 | 3 | 0 0 H C |
| `F9` | `LD SP,HL` | 1 | 2 | - - - - |
| `FA` | `LD A,(a16)` | 3 | 4 | - - - - |
| `FB` | `EI` | 1 | 1 | - - - - |
| `FC` | — | — | — | Unused opcode |
| `FD` | — | — | — | Unused opcode |
| `FE` | `CP d8` | 2 | 2 | Z 1 H C |
| `FF` | `RST $38` | 1 | 4 | - - - - |

### Unused opcodes

The following base opcodes are not valid LR35902 instructions:

```text
D3 DB DD E3 E4 EB EC ED F4 FC FD
```

They must not be silently assigned Z80 semantics.

---

## Instruction semantics notes

### INC / DEC

`INC r8` affects Z, N, H and leaves C unchanged.

`DEC r8` affects Z, N, H and leaves C unchanged.

### 16-bit INC / DEC

`INC r16` and `DEC r16` do not affect the flags.

### ADD HL,r16

Affects N, H and C. Z is unchanged.

### DAA

`DAA` adjusts A for packed BCD arithmetic based on the current N, H and C flags. Its behavior is not equivalent to a generic decimal conversion routine.

### CPL

Complements A and sets N and H. C and Z are unchanged.

### SCF

Sets C and clears N and H. Z is unchanged.

### CCF

Complements C and clears N and H. Z is unchanged.

### JR

The operand is an 8-bit signed displacement relative to the instruction following the JR.

### JP

The target is an absolute 16-bit address.

### CALL

The CPU pushes the return address and jumps to the target.

### RET

The CPU pops the target address from the stack.

### RETI

Equivalent to RET followed by enabling maskable interrupts, subject to the CPU's interrupt behavior.

### RST

`RST` is a one-byte call to one of:

```text
00h
08h
10h
18h
20h
28h
30h
38h
```

---

# 4.4 CB-Prefixed Opcodes

A `CB` prefix selects a second opcode byte.

The encoding is:

```text
bits 7-6:
00 = rotate/shift
01 = BIT
10 = RES
11 = SET

bits 5-3:
bit number or operation selection

bits 2-0:
register selection
```

Register encoding:

```text
000 = B
001 = C
010 = D
011 = E
100 = H
101 = L
110 = (HL)
111 = A
```

### Rotate/shift operations

- `RLC r`: rotate left, old bit 7 enters C and bit 0
- `RRC r`: rotate right, old bit 0 enters C and bit 7
- `RL r`: rotate left through C
- `RR r`: rotate right through C
- `SLA r`: shift left, bit 0 becomes zero
- `SRA r`: shift right while retaining bit 7
- `SWAP r`: exchange high and low nibbles
- `SRL r`: logical right shift, bit 7 becomes zero

For the CB-prefixed rotate/shift instructions, Z is set when the result is zero, except for the accumulator-specific non-CB instructions `RLCA`, `RLA`, `RRCA`, and `RRA`, which always clear Z.

### BIT

`BIT b,r` tests bit b without changing the tested operand.

Flags:

```text
Z = inverse of tested bit
N = 0
H = 1
C = unchanged
```

### RES

Clears the selected bit. Flags are unchanged.

### SET

Sets the selected bit. Flags are unchanged.

## Complete CB opcode table

| CB Opcode | Instruction | Bytes | M-cycles | Flags (Z N H C) |
|---:|---|---:|---:|---|
| `00` | `RLC B` | 2 | 2 | Z 0 0 C |
| `01` | `RLC C` | 2 | 2 | Z 0 0 C |
| `02` | `RLC D` | 2 | 2 | Z 0 0 C |
| `03` | `RLC E` | 2 | 2 | Z 0 0 C |
| `04` | `RLC H` | 2 | 2 | Z 0 0 C |
| `05` | `RLC L` | 2 | 2 | Z 0 0 C |
| `06` | `RLC (HL)` | 2 | 4 | Z 0 0 C |
| `07` | `RLC A` | 2 | 2 | Z 0 0 C |
| `08` | `RRC B` | 2 | 2 | Z 0 0 C |
| `09` | `RRC C` | 2 | 2 | Z 0 0 C |
| `0A` | `RRC D` | 2 | 2 | Z 0 0 C |
| `0B` | `RRC E` | 2 | 2 | Z 0 0 C |
| `0C` | `RRC H` | 2 | 2 | Z 0 0 C |
| `0D` | `RRC L` | 2 | 2 | Z 0 0 C |
| `0E` | `RRC (HL)` | 2 | 4 | Z 0 0 C |
| `0F` | `RRC A` | 2 | 2 | Z 0 0 C |
| `10` | `RL B` | 2 | 2 | Z 0 0 C |
| `11` | `RL C` | 2 | 2 | Z 0 0 C |
| `12` | `RL D` | 2 | 2 | Z 0 0 C |
| `13` | `RL E` | 2 | 2 | Z 0 0 C |
| `14` | `RL H` | 2 | 2 | Z 0 0 C |
| `15` | `RL L` | 2 | 2 | Z 0 0 C |
| `16` | `RL (HL)` | 2 | 4 | Z 0 0 C |
| `17` | `RL A` | 2 | 2 | Z 0 0 C |
| `18` | `RR B` | 2 | 2 | Z 0 0 C |
| `19` | `RR C` | 2 | 2 | Z 0 0 C |
| `1A` | `RR D` | 2 | 2 | Z 0 0 C |
| `1B` | `RR E` | 2 | 2 | Z 0 0 C |
| `1C` | `RR H` | 2 | 2 | Z 0 0 C |
| `1D` | `RR L` | 2 | 2 | Z 0 0 C |
| `1E` | `RR (HL)` | 2 | 4 | Z 0 0 C |
| `1F` | `RR A` | 2 | 2 | Z 0 0 C |
| `20` | `SLA B` | 2 | 2 | Z 0 0 C |
| `21` | `SLA C` | 2 | 2 | Z 0 0 C |
| `22` | `SLA D` | 2 | 2 | Z 0 0 C |
| `23` | `SLA E` | 2 | 2 | Z 0 0 C |
| `24` | `SLA H` | 2 | 2 | Z 0 0 C |
| `25` | `SLA L` | 2 | 2 | Z 0 0 C |
| `26` | `SLA (HL)` | 2 | 4 | Z 0 0 C |
| `27` | `SLA A` | 2 | 2 | Z 0 0 C |
| `28` | `SRA B` | 2 | 2 | Z 0 0 C |
| `29` | `SRA C` | 2 | 2 | Z 0 0 C |
| `2A` | `SRA D` | 2 | 2 | Z 0 0 C |
| `2B` | `SRA E` | 2 | 2 | Z 0 0 C |
| `2C` | `SRA H` | 2 | 2 | Z 0 0 C |
| `2D` | `SRA L` | 2 | 2 | Z 0 0 C |
| `2E` | `SRA (HL)` | 2 | 4 | Z 0 0 C |
| `2F` | `SRA A` | 2 | 2 | Z 0 0 C |
| `30` | `SWAP B` | 2 | 2 | Z 0 0 0 |
| `31` | `SWAP C` | 2 | 2 | Z 0 0 0 |
| `32` | `SWAP D` | 2 | 2 | Z 0 0 0 |
| `33` | `SWAP E` | 2 | 2 | Z 0 0 0 |
| `34` | `SWAP H` | 2 | 2 | Z 0 0 0 |
| `35` | `SWAP L` | 2 | 2 | Z 0 0 0 |
| `36` | `SWAP (HL)` | 2 | 4 | Z 0 0 0 |
| `37` | `SWAP A` | 2 | 2 | Z 0 0 0 |
| `38` | `SRL B` | 2 | 2 | Z 0 0 C |
| `39` | `SRL C` | 2 | 2 | Z 0 0 C |
| `3A` | `SRL D` | 2 | 2 | Z 0 0 C |
| `3B` | `SRL E` | 2 | 2 | Z 0 0 C |
| `3C` | `SRL H` | 2 | 2 | Z 0 0 C |
| `3D` | `SRL L` | 2 | 2 | Z 0 0 C |
| `3E` | `SRL (HL)` | 2 | 4 | Z 0 0 C |
| `3F` | `SRL A` | 2 | 2 | Z 0 0 C |
| `40` | `BIT 0,B` | 2 | 2 | Z 0 1 - |
| `41` | `BIT 0,C` | 2 | 2 | Z 0 1 - |
| `42` | `BIT 0,D` | 2 | 2 | Z 0 1 - |
| `43` | `BIT 0,E` | 2 | 2 | Z 0 1 - |
| `44` | `BIT 0,H` | 2 | 2 | Z 0 1 - |
| `45` | `BIT 0,L` | 2 | 2 | Z 0 1 - |
| `46` | `BIT 0,(HL)` | 2 | 3 | Z 0 1 - |
| `47` | `BIT 0,A` | 2 | 2 | Z 0 1 - |
| `48` | `BIT 1,B` | 2 | 2 | Z 0 1 - |
| `49` | `BIT 1,C` | 2 | 2 | Z 0 1 - |
| `4A` | `BIT 1,D` | 2 | 2 | Z 0 1 - |
| `4B` | `BIT 1,E` | 2 | 2 | Z 0 1 - |
| `4C` | `BIT 1,H` | 2 | 2 | Z 0 1 - |
| `4D` | `BIT 1,L` | 2 | 2 | Z 0 1 - |
| `4E` | `BIT 1,(HL)` | 2 | 3 | Z 0 1 - |
| `4F` | `BIT 1,A` | 2 | 2 | Z 0 1 - |
| `50` | `BIT 2,B` | 2 | 2 | Z 0 1 - |
| `51` | `BIT 2,C` | 2 | 2 | Z 0 1 - |
| `52` | `BIT 2,D` | 2 | 2 | Z 0 1 - |
| `53` | `BIT 2,E` | 2 | 2 | Z 0 1 - |
| `54` | `BIT 2,H` | 2 | 2 | Z 0 1 - |
| `55` | `BIT 2,L` | 2 | 2 | Z 0 1 - |
| `56` | `BIT 2,(HL)` | 2 | 3 | Z 0 1 - |
| `57` | `BIT 2,A` | 2 | 2 | Z 0 1 - |
| `58` | `BIT 3,B` | 2 | 2 | Z 0 1 - |
| `59` | `BIT 3,C` | 2 | 2 | Z 0 1 - |
| `5A` | `BIT 3,D` | 2 | 2 | Z 0 1 - |
| `5B` | `BIT 3,E` | 2 | 2 | Z 0 1 - |
| `5C` | `BIT 3,H` | 2 | 2 | Z 0 1 - |
| `5D` | `BIT 3,L` | 2 | 2 | Z 0 1 - |
| `5E` | `BIT 3,(HL)` | 2 | 3 | Z 0 1 - |
| `5F` | `BIT 3,A` | 2 | 2 | Z 0 1 - |
| `60` | `BIT 4,B` | 2 | 2 | Z 0 1 - |
| `61` | `BIT 4,C` | 2 | 2 | Z 0 1 - |
| `62` | `BIT 4,D` | 2 | 2 | Z 0 1 - |
| `63` | `BIT 4,E` | 2 | 2 | Z 0 1 - |
| `64` | `BIT 4,H` | 2 | 2 | Z 0 1 - |
| `65` | `BIT 4,L` | 2 | 2 | Z 0 1 - |
| `66` | `BIT 4,(HL)` | 2 | 3 | Z 0 1 - |
| `67` | `BIT 4,A` | 2 | 2 | Z 0 1 - |
| `68` | `BIT 5,B` | 2 | 2 | Z 0 1 - |
| `69` | `BIT 5,C` | 2 | 2 | Z 0 1 - |
| `6A` | `BIT 5,D` | 2 | 2 | Z 0 1 - |
| `6B` | `BIT 5,E` | 2 | 2 | Z 0 1 - |
| `6C` | `BIT 5,H` | 2 | 2 | Z 0 1 - |
| `6D` | `BIT 5,L` | 2 | 2 | Z 0 1 - |
| `6E` | `BIT 5,(HL)` | 2 | 3 | Z 0 1 - |
| `6F` | `BIT 5,A` | 2 | 2 | Z 0 1 - |
| `70` | `BIT 6,B` | 2 | 2 | Z 0 1 - |
| `71` | `BIT 6,C` | 2 | 2 | Z 0 1 - |
| `72` | `BIT 6,D` | 2 | 2 | Z 0 1 - |
| `73` | `BIT 6,E` | 2 | 2 | Z 0 1 - |
| `74` | `BIT 6,H` | 2 | 2 | Z 0 1 - |
| `75` | `BIT 6,L` | 2 | 2 | Z 0 1 - |
| `76` | `BIT 6,(HL)` | 2 | 3 | Z 0 1 - |
| `77` | `BIT 6,A` | 2 | 2 | Z 0 1 - |
| `78` | `BIT 7,B` | 2 | 2 | Z 0 1 - |
| `79` | `BIT 7,C` | 2 | 2 | Z 0 1 - |
| `7A` | `BIT 7,D` | 2 | 2 | Z 0 1 - |
| `7B` | `BIT 7,E` | 2 | 2 | Z 0 1 - |
| `7C` | `BIT 7,H` | 2 | 2 | Z 0 1 - |
| `7D` | `BIT 7,L` | 2 | 2 | Z 0 1 - |
| `7E` | `BIT 7,(HL)` | 2 | 3 | Z 0 1 - |
| `7F` | `BIT 7,A` | 2 | 2 | Z 0 1 - |
| `80` | `RES 0,B` | 2 | 2 | - - - - |
| `81` | `RES 0,C` | 2 | 2 | - - - - |
| `82` | `RES 0,D` | 2 | 2 | - - - - |
| `83` | `RES 0,E` | 2 | 2 | - - - - |
| `84` | `RES 0,H` | 2 | 2 | - - - - |
| `85` | `RES 0,L` | 2 | 2 | - - - - |
| `86` | `RES 0,(HL)` | 2 | 4 | - - - - |
| `87` | `RES 0,A` | 2 | 2 | - - - - |
| `88` | `RES 1,B` | 2 | 2 | - - - - |
| `89` | `RES 1,C` | 2 | 2 | - - - - |
| `8A` | `RES 1,D` | 2 | 2 | - - - - |
| `8B` | `RES 1,E` | 2 | 2 | - - - - |
| `8C` | `RES 1,H` | 2 | 2 | - - - - |
| `8D` | `RES 1,L` | 2 | 2 | - - - - |
| `8E` | `RES 1,(HL)` | 2 | 4 | - - - - |
| `8F` | `RES 1,A` | 2 | 2 | - - - - |
| `90` | `RES 2,B` | 2 | 2 | - - - - |
| `91` | `RES 2,C` | 2 | 2 | - - - - |
| `92` | `RES 2,D` | 2 | 2 | - - - - |
| `93` | `RES 2,E` | 2 | 2 | - - - - |
| `94` | `RES 2,H` | 2 | 2 | - - - - |
| `95` | `RES 2,L` | 2 | 2 | - - - - |
| `96` | `RES 2,(HL)` | 2 | 4 | - - - - |
| `97` | `RES 2,A` | 2 | 2 | - - - - |
| `98` | `RES 3,B` | 2 | 2 | - - - - |
| `99` | `RES 3,C` | 2 | 2 | - - - - |
| `9A` | `RES 3,D` | 2 | 2 | - - - - |
| `9B` | `RES 3,E` | 2 | 2 | - - - - |
| `9C` | `RES 3,H` | 2 | 2 | - - - - |
| `9D` | `RES 3,L` | 2 | 2 | - - - - |
| `9E` | `RES 3,(HL)` | 2 | 4 | - - - - |
| `9F` | `RES 3,A` | 2 | 2 | - - - - |
| `A0` | `RES 4,B` | 2 | 2 | - - - - |
| `A1` | `RES 4,C` | 2 | 2 | - - - - |
| `A2` | `RES 4,D` | 2 | 2 | - - - - |
| `A3` | `RES 4,E` | 2 | 2 | - - - - |
| `A4` | `RES 4,H` | 2 | 2 | - - - - |
| `A5` | `RES 4,L` | 2 | 2 | - - - - |
| `A6` | `RES 4,(HL)` | 2 | 4 | - - - - |
| `A7` | `RES 4,A` | 2 | 2 | - - - - |
| `A8` | `RES 5,B` | 2 | 2 | - - - - |
| `A9` | `RES 5,C` | 2 | 2 | - - - - |
| `AA` | `RES 5,D` | 2 | 2 | - - - - |
| `AB` | `RES 5,E` | 2 | 2 | - - - - |
| `AC` | `RES 5,H` | 2 | 2 | - - - - |
| `AD` | `RES 5,L` | 2 | 2 | - - - - |
| `AE` | `RES 5,(HL)` | 2 | 4 | - - - - |
| `AF` | `RES 5,A` | 2 | 2 | - - - - |
| `B0` | `RES 6,B` | 2 | 2 | - - - - |
| `B1` | `RES 6,C` | 2 | 2 | - - - - |
| `B2` | `RES 6,D` | 2 | 2 | - - - - |
| `B3` | `RES 6,E` | 2 | 2 | - - - - |
| `B4` | `RES 6,H` | 2 | 2 | - - - - |
| `B5` | `RES 6,L` | 2 | 2 | - - - - |
| `B6` | `RES 6,(HL)` | 2 | 4 | - - - - |
| `B7` | `RES 6,A` | 2 | 2 | - - - - |
| `B8` | `RES 7,B` | 2 | 2 | - - - - |
| `B9` | `RES 7,C` | 2 | 2 | - - - - |
| `BA` | `RES 7,D` | 2 | 2 | - - - - |
| `BB` | `RES 7,E` | 2 | 2 | - - - - |
| `BC` | `RES 7,H` | 2 | 2 | - - - - |
| `BD` | `RES 7,L` | 2 | 2 | - - - - |
| `BE` | `RES 7,(HL)` | 2 | 4 | - - - - |
| `BF` | `RES 7,A` | 2 | 2 | - - - - |
| `C0` | `SET 0,B` | 2 | 2 | - - - - |
| `C1` | `SET 0,C` | 2 | 2 | - - - - |
| `C2` | `SET 0,D` | 2 | 2 | - - - - |
| `C3` | `SET 0,E` | 2 | 2 | - - - - |
| `C4` | `SET 0,H` | 2 | 2 | - - - - |
| `C5` | `SET 0,L` | 2 | 2 | - - - - |
| `C6` | `SET 0,(HL)` | 2 | 4 | - - - - |
| `C7` | `SET 0,A` | 2 | 2 | - - - - |
| `C8` | `SET 1,B` | 2 | 2 | - - - - |
| `C9` | `SET 1,C` | 2 | 2 | - - - - |
| `CA` | `SET 1,D` | 2 | 2 | - - - - |
| `CB` | `SET 1,E` | 2 | 2 | - - - - |
| `CC` | `SET 1,H` | 2 | 2 | - - - - |
| `CD` | `SET 1,L` | 2 | 2 | - - - - |
| `CE` | `SET 1,(HL)` | 2 | 4 | - - - - |
| `CF` | `SET 1,A` | 2 | 2 | - - - - |
| `D0` | `SET 2,B` | 2 | 2 | - - - - |
| `D1` | `SET 2,C` | 2 | 2 | - - - - |
| `D2` | `SET 2,D` | 2 | 2 | - - - - |
| `D3` | `SET 2,E` | 2 | 2 | - - - - |
| `D4` | `SET 2,H` | 2 | 2 | - - - - |
| `D5` | `SET 2,L` | 2 | 2 | - - - - |
| `D6` | `SET 2,(HL)` | 2 | 4 | - - - - |
| `D7` | `SET 2,A` | 2 | 2 | - - - - |
| `D8` | `SET 3,B` | 2 | 2 | - - - - |
| `D9` | `SET 3,C` | 2 | 2 | - - - - |
| `DA` | `SET 3,D` | 2 | 2 | - - - - |
| `DB` | `SET 3,E` | 2 | 2 | - - - - |
| `DC` | `SET 3,H` | 2 | 2 | - - - - |
| `DD` | `SET 3,L` | 2 | 2 | - - - - |
| `DE` | `SET 3,(HL)` | 2 | 4 | - - - - |
| `DF` | `SET 3,A` | 2 | 2 | - - - - |
| `E0` | `SET 4,B` | 2 | 2 | - - - - |
| `E1` | `SET 4,C` | 2 | 2 | - - - - |
| `E2` | `SET 4,D` | 2 | 2 | - - - - |
| `E3` | `SET 4,E` | 2 | 2 | - - - - |
| `E4` | `SET 4,H` | 2 | 2 | - - - - |
| `E5` | `SET 4,L` | 2 | 2 | - - - - |
| `E6` | `SET 4,(HL)` | 2 | 4 | - - - - |
| `E7` | `SET 4,A` | 2 | 2 | - - - - |
| `E8` | `SET 5,B` | 2 | 2 | - - - - |
| `E9` | `SET 5,C` | 2 | 2 | - - - - |
| `EA` | `SET 5,D` | 2 | 2 | - - - - |
| `EB` | `SET 5,E` | 2 | 2 | - - - - |
| `EC` | `SET 5,H` | 2 | 2 | - - - - |
| `ED` | `SET 5,L` | 2 | 2 | - - - - |
| `EE` | `SET 5,(HL)` | 2 | 4 | - - - - |
| `EF` | `SET 5,A` | 2 | 2 | - - - - |
| `F0` | `SET 6,B` | 2 | 2 | - - - - |
| `F1` | `SET 6,C` | 2 | 2 | - - - - |
| `F2` | `SET 6,D` | 2 | 2 | - - - - |
| `F3` | `SET 6,E` | 2 | 2 | - - - - |
| `F4` | `SET 6,H` | 2 | 2 | - - - - |
| `F5` | `SET 6,L` | 2 | 2 | - - - - |
| `F6` | `SET 6,(HL)` | 2 | 4 | - - - - |
| `F7` | `SET 6,A` | 2 | 2 | - - - - |
| `F8` | `SET 7,B` | 2 | 2 | - - - - |
| `F9` | `SET 7,C` | 2 | 2 | - - - - |
| `FA` | `SET 7,D` | 2 | 2 | - - - - |
| `FB` | `SET 7,E` | 2 | 2 | - - - - |
| `FC` | `SET 7,H` | 2 | 2 | - - - - |
| `FD` | `SET 7,L` | 2 | 2 | - - - - |
| `FE` | `SET 7,(HL)` | 2 | 4 | - - - - |
| `FF` | `SET 7,A` | 2 | 2 | - - - - |

---

# 5. Super Game Boy

The Super Game Boy provides Game Boy hardware through an SNES cartridge/adapter environment.

SGB communication uses the Game Boy joypad interface to transfer command packets. Commands are sent as structured packet data rather than ordinary serial-port transfers.

Common SGB command identifiers include:

| Command | Code | Purpose |
|---|---:|---|
| PAL01 | `00` | Set palettes 0 and 1 |
| PAL23 | `01` | Set palettes 2 and 3 |
| PAL03 | `02` | Set all four palettes |
| PAL12 | `03` | Set palettes 1 and 2 |
| ATTR_BLK | `04` | Attribute blocks |
| ATTR_LIN | `05` | Attribute lines |
| ATTR_DIV | `06` | Attribute divisions |
| ATTR_CHR | `07` | Character attributes |
| PAL_SET | `0A` | Select stored palettes |
| PAL_TRN | `0B` | Transfer palette data |
| CHR_TRN | `13` | Transfer character/tile data |
| PCT_TRN | `14` | Transfer border/picture data |
| MASK_EN | `17` | Screen mask |

SGB supports four-player input through its SNES controller infrastructure.

The SGB's SNES side uses a 15-bit RGB color representation, giving 32,768 possible color values.

This section should not be treated as a substitute for a complete SGB protocol specification. SGB packet timing, transfer protocol, border data, attribute maps, and controller multiplexing require additional detail for full SGB emulation.

---

# 6. Boot and Cartridge Checksums

## 6.1 Nintendo logo verification

During the DMG boot process, the built-in boot ROM checks the Nintendo logo data at `0104-0133`.

A mismatch causes the normal cartridge boot process not to continue.

This is a property of the boot ROM, not a generic CPU instruction.

## 6.2 Header checksum

The header checksum covers:

```text
0134-014C
```

The calculation can be implemented as:

```text
x = 0
for address from 0134h through 014Ch:
    x = x - cartridge[address] - 1

header_checksum = x & FF
```

The result is stored at `014D`.

An equivalent verification form is:

```text
sum(cartridge[0134h..014Ch]) + cartridge[014D] + 25
```

with the low 8 bits equal to zero.

## 6.3 Global checksum

The global checksum occupies `014E-014F`.

Its exact generation is a cartridge-level concern and is separate from the 8-bit header checksum used by the boot process.

---

# 7. Corrections from Version 1.01

The following are the substantive corrections made during the line-by-line review.

| Original area | Version 1.01 issue | Version 1.02 correction |
|---|---|---|
| CPU description | Called the LR35902 a Z80/8080 derivative without qualification | Describes it as an 8080-family-derived custom CPU with Z80-like features, not Z80 compatible |
| System RAM | DMG-only description | Adds CGB banking |
| VRAM | DMG-only description | Adds CGB bank selection |
| Memory map | Mostly correct | Clarifies CGB behavior and echo RAM |
| `0143` | "CBC flag" | Corrected to CGB flag |
| Cartridge title | Oversimplified | Clarifies shared title/CGB area |
| MBC1 | Incomplete | Adds banking-mode behavior |
| MBC2 | Minimal | Adds address-bit banking rule and 4-bit RAM |
| MBC3 | Mostly correct | Clarifies RTC mapping and latch sequence |
| MBC5 | Cartridge types listed but no implementation | Adds MBC5 banking |
| Joypad | Wording ambiguous | Clarifies active-low selection |
| Timer | DIV described too simplistically | Clarifies divider model and timing-sensitive behavior |
| LCDC | Tile-addressing description incomplete | Clarifies signed/unsigned tile indexing |
| Audio | "Quadrangle" | Corrected to square wave |
| F register | Correct basic layout | Clarifies unused bits |
| H flag | Incorrectly tied to BCD | Corrected to half-carry/borrow semantics |
| Instruction table | Not complete | All 256 base opcodes represented |
| Timing | "Clock cycles" ambiguous | Uses M-cycles explicitly |
| Conditional timing | Mixed notation | Defines taken/not-taken timing |
| CB instructions | Only encoding families | All 256 CB opcodes represented |
| SGB | Simplified | Clearly scoped as an overview |
| Checksum | Formula formatting/description inadequate | Gives implementable algorithm |
| RAM shutdown advice | Presented as a hardware rule | Removed as a general CPU requirement |

---

# Appendix A: Important Emulator-Development Notes

A functional emulator should distinguish at least the following layers:

1. CPU instruction execution
2. CPU flags and register state
3. Memory bus
4. Cartridge mapper
5. Timer
6. Interrupt controller
7. PPU/LCD timing
8. OAM DMA
9. APU
10. Joypad
11. Serial
12. CGB-specific registers and banking
13. SGB-specific behavior, if supported

The instruction table alone is not sufficient for cycle-accurate emulation.

In particular, the timer, PPU mode transitions, DMA, interrupt timing, HALT behavior, STOP behavior, and CGB speed switching have interactions that cannot be represented by a simple "execute opcode, add N cycles" model.

---

# Appendix B: Terminology

Use these terms consistently:

- **DMG**: original monochrome Game Boy hardware family
- **CGB**: Game Boy Color
- **LR35902**: Game Boy CPU
- **M-cycle**: CPU machine cycle, four clock periods at normal speed
- **T-cycle / clock period**: one CPU clock period
- **VRAM**: video RAM
- **WRAM**: work RAM
- **HRAM**: high RAM
- **OAM**: object attribute memory
- **APU**: audio processing unit
- **PPU**: commonly used emulator terminology for the LCD/video unit
- **MBC**: memory bank controller
- **RTC**: real-time clock
- **SGB**: Super Game Boy
- **CGB double speed**: approximately twice the normal CPU clock rate

---

## Source basis

This revision uses:

- Pan Docs, maintained Game Boy technical reference
- RGBDS `gbz80(7)`, current Game Boy CPU instruction reference

Pan Docs explicitly describes its current version as a maintained technical reference for Game Boy development, while RGBDS provides a complete LR35902 instruction reference including instruction sizes, flags, and cycle counts. citeturn0search13turn0search0
