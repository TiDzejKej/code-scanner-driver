use serde::Serialize;
use crate::event::source::Source;

#[derive(Debug, Serialize)]
pub struct ScannerEvent {
    pub source: Source,
    pub text: Option<String>,
    pub raw: Vec<u8>,
    pub timestamp: u128,
}
