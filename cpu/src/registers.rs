use parse_display::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromStr)]
pub enum ByteRegisterName {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromStr)]
pub enum WordRegisterName {
    SP,
    BC,
    DE,
    HL,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Flags {
    z : bool,
    n : bool,
    h : bool,
    c : bool
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Registers {
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    h: u8,
    l: u8,
    sp: u16,
    pc: u16,
    flags : Flags
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagName {
    Z,
    N,
    H,
    C
}

impl Registers {
    pub fn write_program_counter(&mut self, value : u16) {
        self.pc = value;
    }

    pub fn read_program_counter(&self) -> u16 {
        self.pc
    }

    pub fn write_byte(&mut self, register: ByteRegisterName, value: u8) {
        match register {
            ByteRegisterName::A => self.a = value,
            ByteRegisterName::B => self.b = value,
            ByteRegisterName::C => self.c = value,
            ByteRegisterName::D => self.d = value,
            ByteRegisterName::E => self.e = value,
            ByteRegisterName::H => self.h = value,
            ByteRegisterName::L => self.l = value,
        }
    }

    pub fn write_word(&mut self, register: WordRegisterName, value: u16) {
        let high = (value >> 8) as u8;
        let low = (value & 0xFF) as u8;

        match register {
            WordRegisterName::BC => {
                self.b = high;
                self.c = low;
            }
            WordRegisterName::DE => {
                self.d = high;
                self.e = low;
            }
            WordRegisterName::HL => {
                self.h = high;
                self.l = low;
            }
            WordRegisterName::SP => {
                self.sp = value;
            }
        }
    }

    pub fn write_flag(&mut self, flag: FlagName, value: bool) {
        match flag {
            FlagName::Z => self.flags.z = value,
            FlagName::N => self.flags.n = value,
            FlagName::H => self.flags.h = value,
            FlagName::C => self.flags.c = value,
        }
    }

    pub fn read_byte(&self, register: ByteRegisterName) -> u8 {
        match register {
            ByteRegisterName::A => self.a,
            ByteRegisterName::B => self.b,
            ByteRegisterName::C => self.c,
            ByteRegisterName::D => self.d,
            ByteRegisterName::E => self.e,
            ByteRegisterName::H => self.h,
            ByteRegisterName::L => self.l,
        }
    }

    pub fn read_word(&self, register: WordRegisterName) -> u16 {
        match register {
            WordRegisterName::SP => self.sp,
            WordRegisterName::BC => (self.b as u16) << 8 | self.c as u16,
            WordRegisterName::DE => (self.d as u16) << 8 | self.e as u16,
            WordRegisterName::HL => (self.h as u16) << 8 | self.l as u16,
        }
    }

    pub fn read_flag(&self, flag: FlagName) -> bool {
        match flag {
            FlagName::Z => self.flags.z,
            FlagName::N => self.flags.n,
            FlagName::H => self.flags.h,
            FlagName::C => self.flags.c,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_and_write_program_counter() {
        let mut reg = Registers::default();
        reg.write_program_counter(0x100);
        assert_eq!(reg.read_program_counter(), 0x100u16);
    }

    #[test]
    fn read_and_write_byte_tests() {
        let mut reg = Registers::default();

        reg.write_byte(ByteRegisterName::A, 0x12);
        reg.write_byte(ByteRegisterName::B, 0x34);
        reg.write_byte(ByteRegisterName::C, 0x56);
        reg.write_byte(ByteRegisterName::D, 0x78);
        reg.write_byte(ByteRegisterName::E, 0x9A);
        reg.write_byte(ByteRegisterName::H, 0xBC);
        reg.write_byte(ByteRegisterName::L, 0xDE);

        assert_eq!(reg.read_byte(ByteRegisterName::A), 0x12);
        assert_eq!(reg.read_byte(ByteRegisterName::B), 0x34);
        assert_eq!(reg.read_byte(ByteRegisterName::C), 0x56);
        assert_eq!(reg.read_byte(ByteRegisterName::D), 0x78);
        assert_eq!(reg.read_byte(ByteRegisterName::E), 0x9A);
        assert_eq!(reg.read_byte(ByteRegisterName::H), 0xBC);
        assert_eq!(reg.read_byte(ByteRegisterName::L), 0xDE);
    }

    #[test]
    fn read_and_write_word_tests() {
        let mut reg = Registers::default();

        reg.write_word(WordRegisterName::BC, 0x1234);
        reg.write_word(WordRegisterName::DE, 0x5678);
        reg.write_word(WordRegisterName::HL, 0x9ABC);
        reg.write_word(WordRegisterName::SP, 0xFFFE);
        assert_eq!(reg.read_word(WordRegisterName::BC), 0x1234);

        assert_eq!(reg.read_byte(ByteRegisterName::B), 0x12);
        assert_eq!(reg.read_byte(ByteRegisterName::C), 0x34);
        assert_eq!(reg.read_word(WordRegisterName::DE), 0x5678);
        assert_eq!(reg.read_word(WordRegisterName::HL), 0x9ABC);
        assert_eq!(reg.read_word(WordRegisterName::SP), 0xFFFE);
    }

    #[test]
    fn read_and_write_flag_tests() {
        let mut reg = Registers::default();

        reg.write_flag(FlagName::Z, true);
        reg.write_flag(FlagName::N, false);
        reg.write_flag(FlagName::H, true);
        reg.write_flag(FlagName::C, false);

        assert_eq!(reg.read_flag(FlagName::Z), true);
        assert_eq!(reg.read_flag(FlagName::N), false);
        assert_eq!(reg.read_flag(FlagName::H), true);
        assert_eq!(reg.read_flag(FlagName::C), false);
    }
}

