use crate::social::SocialError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DmPolicy {
    FriendsOnly,
    AllowRequests,
    Nobody,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RequestState {
    Incoming,
    Outgoing,
    Accepted,
    Declined,
    Canceled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decision {
    Accept,
    Decline,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectRequest {
    pub id: [u8; 16],
    pub username: String,
    pub state: RequestState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DirectAction {
    List,
    SetPolicy(DmPolicy),
    Request {
        username: String,
        client_op_id: [u8; 16],
    },
    Resolve {
        id: [u8; 16],
        decision: Decision,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DirectResult {
    Directory {
        policy: DmPolicy,
        requests: Vec<DirectRequest>,
    },
    Updated(DirectRequest),
    PolicySet,
    Rejected(SocialError),
}
