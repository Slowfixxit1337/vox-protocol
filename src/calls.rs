use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallAction {
    List,
    Ring { peer: String, operation: [u8; 16] },
    Answer { id: [u8; 16], accept: bool },
    End { id: [u8; 16] },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallPhase {
    Ringing,
    Accepted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallView {
    pub id: [u8; 16],
    pub peer: String,
    pub incoming: bool,
    pub phase: CallPhase,
    pub on_this_device: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallResult {
    Calls(Vec<CallView>),
    Updated,
}
