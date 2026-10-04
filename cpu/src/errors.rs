#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ErrorCode {
    IntegerOverflow,
    SegmentationFault,
    PageFault,
    UnknownInstruction(u8),
}
