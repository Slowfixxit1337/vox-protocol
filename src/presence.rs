use crate::Message;
use serde::{Deserialize, Serialize};

/// Refreshes the current authenticated connection's presence lease.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PollPresence {
    pub session: String,
}

impl Message for PollPresence {
    const KIND: u16 = 20;
}

/// The account's choice, visible only to its own devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PresenceMode {
    Online,
    Away,
    DoNotDisturb,
    Invisible,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PublicPresence {
    Online,
    Away,
    DoNotDisturb,
    Offline,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendPresence {
    pub username: String,
    pub status: PublicPresence,
}
