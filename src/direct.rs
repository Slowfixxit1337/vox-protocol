use crate::{auth::DeviceRecord, social::SocialError};
use serde::{Deserialize, Serialize};

pub const MAX_RELAY_PACKET: usize = 32 * 1024;
pub const RELAY_PAGE_SIZE: usize = 4;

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
    PeerDevices {
        id: [u8; 16],
    },
    Relay {
        id: [u8; 16],
        client_op_id: [u8; 16],
        packet: Vec<u8>,
    },
    RelayHistory {
        id: [u8; 16],
        after: u64,
    },
    Group(GroupAction),
    Attachment(AttachmentAction),
    RelayAttachment {
        id: [u8; 16],
        object: [u8; 16],
        packet: Vec<u8>,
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
    PeerDevices {
        username: String,
        devices: Vec<DeviceRecord>,
    },
    RelayStored {
        sequence: u64,
    },
    RelayPackets(Vec<RelayPacket>),
    Group(GroupResult),
    Attachment(AttachmentResult),
}

pub const ATTACHMENT_BLOCK: usize = 96 * 1024;
pub const MAX_ATTACHMENT_SIZE: usize = 8 * 1024 * 1024;
pub const MAX_ATTACHMENT_BLOCKS: u32 = MAX_ATTACHMENT_SIZE.div_ceil(ATTACHMENT_BLOCK) as u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttachmentScope {
    Direct([u8; 16]),
    Group([u8; 16]),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttachmentAction {
    Put {
        scope: AttachmentScope,
        object: [u8; 16],
        epoch: u64,
        count: u32,
        index: u32,
        ciphertext: Vec<u8>,
    },
    Read {
        scope: AttachmentScope,
        object: [u8; 16],
        index: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttachmentResult {
    Stored,
    Block(Vec<u8>),
    Rejected(SocialError),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelayPacket {
    pub sequence: u64,
    pub sender_device: [u8; 16],
    pub packet: Vec<u8>,
}

pub const MAX_GROUP_DEVICES: usize = 24;
pub const GROUP_PACKET_PAGE: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupAction {
    List,
    Create {
        title: String,
        operation: [u8; 16],
    },
    Open {
        id: [u8; 16],
    },
    Invite {
        id: [u8; 16],
        username: String,
    },
    Answer {
        id: [u8; 16],
        accept: bool,
    },
    Remove {
        id: [u8; 16],
        username: String,
    },
    PublishPackage {
        id: [u8; 16],
        packet: Vec<u8>,
    },
    Package {
        id: [u8; 16],
        device: [u8; 16],
    },
    Commit {
        id: [u8; 16],
        operation: [u8; 16],
        revision: u64,
        epoch: u64,
        devices: Vec<[u8; 16]>,
        commit: Vec<u8>,
        welcome: Option<Vec<u8>>,
    },
    Send {
        id: [u8; 16],
        operation: [u8; 16],
        epoch: u64,
        packet: Vec<u8>,
    },
    History {
        id: [u8; 16],
        after: u64,
    },
    SendAttachment {
        id: [u8; 16],
        object: [u8; 16],
        epoch: u64,
        packet: Vec<u8>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupListing {
    pub id: [u8; 16],
    pub title: String,
    pub owner: String,
    pub invited: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupDevice {
    pub username: String,
    pub id: [u8; 16],
    pub public_key: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupView {
    pub listing: GroupListing,
    pub owner_device: [u8; 16],
    pub revision: u64,
    pub epoch: u64,
    pub frozen: bool,
    pub members: Vec<String>,
    pub devices: Vec<GroupDevice>,
    pub epoch_devices: Vec<[u8; 16]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupPacket {
    pub sequence: u64,
    pub epoch: u64,
    pub device: [u8; 16],
    pub body: GroupPacketBody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupPacketBody {
    Commit {
        commit: Vec<u8>,
        welcome: Option<Vec<u8>>,
    },
    Application(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupResult {
    List(Vec<GroupListing>),
    Opened(GroupView),
    Package(Option<Vec<u8>>),
    Packets(Vec<GroupPacket>),
    Stored { sequence: u64 },
    Updated,
    RekeyRequired,
    Rejected(SocialError),
}
