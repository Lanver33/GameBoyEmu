use strum_macros::Display;

#[derive(Debug, PartialEq, Eq, Clone, Copy, Display)]
pub enum ErrorCode {
    #[strum(to_string = "Integer overflow")]
    IntegerOverflow,
    #[strum(to_string = "Segmentation fault")]
    SegmentationFault,
    #[strum(to_string = "Page fault")]
    PageFault,
    #[strum(to_string = "Unknown instruction: 0x{0:02X}")]
    UnknownInstruction(u8),
}

impl std::error::Error for ErrorCode {}