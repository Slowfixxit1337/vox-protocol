//! The public signaling contract. Media keys never appear on this wire.
use serde::{Deserialize, Serialize, de::DeserializeOwned};
pub mod auth;
pub mod calls;
pub mod community;
pub mod direct;
pub mod presence;
pub mod social;

pub const MAJOR: u16 = 1;
pub const MINOR: u16 = 0;
pub const CAP_FRAME_E2EE: u64 = 1;
pub const CAP_SFU_TRANSPORT: u64 = 1 << 1;
pub const CAP_AUTH: u64 = 1 << 2;
pub const CAP_PASSWORD_RESET: u64 = 1 << 3;
pub const CAP_CHANGE_PASSWORD: u64 = 1 << 4;
pub const CAP_TWO_FACTOR: u64 = 1 << 5;
pub const CAP_TWO_FACTOR_MANAGE: u64 = 1 << 6;
pub const CAP_DEVICE_DIRECTORY: u64 = 1 << 7;
pub const CAP_ACCOUNT_EVENTS: u64 = 1 << 8;
pub const CAP_SOCIAL: u64 = 1 << 9;
pub const CAP_PRESENCE: u64 = 1 << 10;
pub const CAP_CONTACT_PRIVACY: u64 = 1 << 11;
pub const CAP_COMMUNITIES: u64 = 1 << 12;
pub const CAP_DM_REQUESTS: u64 = 1 << 13;
pub const CAP_COMMUNITY_MARKS: u64 = 1 << 14;
pub const CAP_COMMUNITY_OWNERSHIP: u64 = 1 << 15;
pub const CAP_DM_PEER_DEVICES: u64 = 1 << 16;
pub const CAP_DM_RELAY: u64 = 1 << 17;
pub const CAP_GROUP_DM: u64 = 1 << 18;
pub const CAP_DM_ATTACHMENTS: u64 = 1 << 19;
pub const CAP_VOICE_MLS: u64 = 1 << 20;
pub const CAP_DIRECT_CALLS: u64 = 1 << 21;
pub const MAX_VOICE_MLS_PACKET: usize = 24 * 1024;
pub const VOICE_MLS_PAGE: usize = 4;
pub const HEADER_LEN: usize = 19;
pub const MAX_PAYLOAD: usize = 256 * 1024;
pub const MAX_FRAME: usize = HEADER_LEN + MAX_PAYLOAD;
const REQUIRED: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireError {
    InvalidLength,
    TooLarge,
    UnsupportedVersion,
    UnsupportedFeature,
    InvalidBody,
    WrongKind,
}
impl std::fmt::Display for WireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for WireError {}

pub trait Message: Serialize + DeserializeOwned {
    const KIND: u16;
}

macro_rules! messages {
    ($($kind:literal => $name:ident { $($field:ident: $ty:ty),* $(,)? }),+ $(,)?) => {
        $(
            #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
            pub struct $name { $(pub $field: $ty),* }
            impl Message for $name { const KIND: u16 = $kind; }
        )+
        fn known(kind: u16) -> bool {
            [$($kind),+].contains(&kind)
                || matches!(kind, auth::AuthRequest::KIND | auth::AuthReply::KIND | Resume::KIND | GetAccountSnapshot::KIND | presence::PollPresence::KIND)
        }
    };
}

messages! {
    1 => ClientHello { min_minor: u16, max_minor: u16, capabilities: u64, required: u64 },
    2 => ServerHello { minor: u16, capabilities: u64 },
    3 => JoinRoom { room: String, device: String, credential: String },
    4 => RoomJoined { generation: u64, ticket: String, sfu_url: String, ice: Vec<IceServer>, allowed_tracks: Vec<Track> },
    5 => SdpOffer { generation: u64, sdp: String },
    6 => SdpAnswer { generation: u64, sdp: String },
    7 => IceCandidate { generation: u64, mid: String, candidate: String },
    8 => TrackEnded { track: Track },
    9 => ProtocolError { code: ErrorCode },
    10 => AttachMedia { ticket: String, offer: SdpOffer },
    11 => GetTransportState { generation: u64 },
    12 => TransportState { generation: u64, connected: bool },
    16 => AccountEvents { stream: [u8; 16], events: Vec<AccountEvent> },
    17 => SnapshotRequired {},
    19 => AccountSnapshot { cursor: EventCursor, devices: Vec<auth::DeviceRecord> },
    21 => PresenceSnapshot { mode: presence::PresenceMode, friends: Vec<presence::FriendPresence> },
    22 => PublishVoiceMls { generation: u64, packet: Vec<u8> },
    23 => ReadVoiceMls { generation: u64, after: u64 },
    24 => VoiceMlsPublished { sequence: u64 },
    25 => VoiceMlsPage { generation: u64, participants: Vec<[u8; 16]>, packets: Vec<VoiceMlsPacket> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceMlsPacket {
    pub sequence: u64,
    pub device: [u8; 16],
    pub packet: Vec<u8>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resume {
    pub session: String,
    pub cursor: Option<EventCursor>,
}

impl Message for Resume {
    const KIND: u16 = 15;
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GetAccountSnapshot {
    pub session: String,
}

impl Message for GetAccountSnapshot {
    const KIND: u16 = 18;
}

/// Sequence zero is the initial state. Sequences are contiguous within a stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventCursor {
    pub stream: [u8; 16],
    pub sequence: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountEvent {
    pub sequence: u64,
    pub change: AccountChange,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccountChange {
    DeviceDirectoryChanged {
        devices: Vec<auth::DeviceRecord>,
    },
    /// Fetch the current directory of friends and requests after this revision.
    SocialChanged,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IceServer {
    pub urls: Vec<String>,
    pub username: Option<String>,
    pub credential: Option<String>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Track {
    Mic,
    ShareVideo,
    ShareAudio,
    Camera,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorCode {
    UnsupportedVersion,
    UnsupportedFeature,
    Unauthenticated,
    RoomUnavailable,
    InvalidRequest,
}

pub fn negotiate(major: u16, hello: &ClientHello) -> Result<ServerHello, WireError> {
    negotiate_with(major, hello, CAP_FRAME_E2EE | CAP_SFU_TRANSPORT)
}

pub fn negotiate_with(
    major: u16,
    hello: &ClientHello,
    supported: u64,
) -> Result<ServerHello, WireError> {
    if major != MAJOR {
        return Err(WireError::UnsupportedVersion);
    }
    let minor = common_minor(MINOR, hello.min_minor, hello.max_minor)?;
    let capabilities = hello.capabilities & supported;
    if capabilities & CAP_FRAME_E2EE == 0 || hello.required & !capabilities != 0 {
        return Err(WireError::UnsupportedFeature);
    }
    Ok(ServerHello {
        minor,
        capabilities,
    })
}

fn common_minor(server_max: u16, client_min: u16, client_max: u16) -> Result<u16, WireError> {
    let highest = server_max.min(client_max);
    if highest < client_min {
        return Err(WireError::UnsupportedVersion);
    }
    Ok(highest)
}

pub fn encode<M: Message>(minor: u16, request_id: u64, message: &M) -> Result<Vec<u8>, WireError> {
    let payload = postcard::to_allocvec(message).map_err(|_| WireError::InvalidBody)?;
    if payload.len() > MAX_PAYLOAD {
        return Err(WireError::TooLarge);
    }
    let mut frame = Vec::with_capacity(HEADER_LEN + payload.len());
    frame.extend_from_slice(&MAJOR.to_be_bytes());
    frame.extend_from_slice(&minor.to_be_bytes());
    frame.extend_from_slice(&M::KIND.to_be_bytes());
    frame.push(REQUIRED);
    frame.extend_from_slice(&request_id.to_be_bytes());
    frame.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    frame.extend_from_slice(&payload);
    Ok(frame)
}

pub struct Envelope<'a> {
    pub major: u16,
    pub minor: u16,
    pub kind: u16,
    pub request_id: u64,
    flags: u8,
    payload: &'a [u8],
}

impl Envelope<'_> {
    pub fn is_required(&self) -> bool {
        self.flags & REQUIRED != 0
    }

    pub fn is_known(&self) -> bool {
        known(self.kind)
    }

    pub fn body<M: Message>(&self) -> Result<M, WireError> {
        if self.kind != M::KIND {
            return Err(WireError::WrongKind);
        }
        let (message, remaining) =
            postcard::take_from_bytes(self.payload).map_err(|_| WireError::InvalidBody)?;
        if !remaining.is_empty() {
            return Err(WireError::InvalidBody);
        }
        Ok(message)
    }
}

pub fn decode(frame: &[u8]) -> Result<Envelope<'_>, WireError> {
    let (header, payload) = frame
        .split_at_checked(HEADER_LEN)
        .ok_or(WireError::InvalidLength)?;
    let length = u32::from_be_bytes(header[15..19].try_into().unwrap()) as usize;
    if length > MAX_PAYLOAD || frame.len() > MAX_FRAME {
        return Err(WireError::TooLarge);
    }
    if length != payload.len() {
        return Err(WireError::InvalidLength);
    }
    let major = u16::from_be_bytes([header[0], header[1]]);
    let minor = u16::from_be_bytes([header[2], header[3]]);
    let kind = u16::from_be_bytes([header[4], header[5]]);
    let flags = header[6];
    if flags & !REQUIRED != 0 || (!known(kind) && flags & REQUIRED != 0) {
        return Err(WireError::UnsupportedFeature);
    }
    Ok(Envelope {
        major,
        minor,
        kind,
        request_id: u64::from_be_bytes(header[7..15].try_into().unwrap()),
        flags,
        payload,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minor_selection_stays_within_both_ranges() {
        assert_eq!(common_minor(5, 1, 3), Ok(3));
        assert_eq!(common_minor(3, 1, 5), Ok(3));
        assert_eq!(common_minor(1, 2, 5), Err(WireError::UnsupportedVersion));
    }
}
