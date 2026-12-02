use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SocialAction {
    List,
    Send {
        username: String,
        client_op_id: [u8; 16],
    },
    Resolve {
        request_id: [u8; 16],
        action: Resolution,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Resolution {
    Accept,
    Decline,
    Cancel,
    Remove,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Relationship {
    Incoming,
    Outgoing,
    Friend,
    Declined,
    Canceled,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contact {
    pub request_id: [u8; 16],
    pub username: String,
    pub relationship: Relationship,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SocialResult {
    Directory(Vec<Contact>),
    Updated(Contact),
    Rejected(SocialError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SocialError {
    InvalidUsername,
    OwnUsername,
    Unavailable,
    DirectoryFull,
    InvalidAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrivacyAction {
    ListBlocks,
    Block { username: String },
    Unblock { username: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrivacyResult {
    BlockedContacts(Vec<String>),
    Updated,
    Rejected(SocialError),
}
