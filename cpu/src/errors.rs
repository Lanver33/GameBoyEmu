#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ErrorCode {
    SegmentationFault,
    PageFault,
    UnknownInstruction(u8),
}
