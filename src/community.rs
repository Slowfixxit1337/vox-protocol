use serde::{Deserialize, Serialize};

pub type CommunityId = [u8; 16];
pub type ChannelId = [u8; 16];
pub type InviteCode = [u8; 16];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Member,
    Moderator,
    Owner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChannelKind {
    Text,
    Voice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Audience {
    Members,
    Moderators,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommunityAction {
    List,
    Create {
        name: String,
        rules: String,
        client_op_id: [u8; 16],
    },
    Open {
        community: CommunityId,
    },
    AcceptRules {
        community: CommunityId,
        version: u64,
    },
    SetRules {
        community: CommunityId,
        rules: String,
    },
    CreateInvite {
        community: CommunityId,
        max_uses: Option<u32>,
        lifetime_seconds: u32,
    },
    ListInvites {
        community: CommunityId,
    },
    RevokeInvite {
        community: CommunityId,
        code: InviteCode,
    },
    PreviewInvite {
        code: InviteCode,
    },
    Join {
        code: InviteCode,
    },
    Leave {
        community: CommunityId,
    },
    CreateChannel {
        community: CommunityId,
        name: String,
        kind: ChannelKind,
        audience: Audience,
    },
    SetAudience {
        channel: ChannelId,
        audience: Audience,
    },
    SetRole {
        community: CommunityId,
        username: String,
        role: Role,
    },
    History {
        channel: ChannelId,
        before: Option<u64>,
    },
    Post {
        channel: ChannelId,
        body: String,
        reply_to: Option<u64>,
        client_op_id: [u8; 16],
    },
    Edit {
        channel: ChannelId,
        message: u64,
        body: String,
    },
    Delete {
        channel: ChannelId,
        message: u64,
    },
    Search {
        channel: ChannelId,
        query: String,
    },
    Inbox,
    MarkRead {
        channel: ChannelId,
        through: u64,
    },
    RemoveMember {
        community: CommunityId,
        username: String,
    },
    Marks {
        channel: ChannelId,
        message: u64,
    },
    SetReaction {
        channel: ChannelId,
        message: u64,
        reaction: Reaction,
        active: bool,
    },
    SetPinned {
        channel: ChannelId,
        message: u64,
        pinned: bool,
    },
    Pinned {
        channel: ChannelId,
    },
    TransferOwnership {
        community: CommunityId,
        username: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Membership {
    pub id: CommunityId,
    pub name: String,
    pub role: Role,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Channel {
    pub id: ChannelId,
    pub name: String,
    pub kind: ChannelKind,
    pub audience: Audience,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityView {
    pub membership: Membership,
    pub rules: String,
    pub rules_version: u64,
    pub rules_accepted: bool,
    pub channels: Vec<Channel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invite {
    pub code: InviteCode,
    pub expires_at: u64,
    pub remaining: Option<u32>,
    pub revoked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelMessage {
    pub id: u64,
    pub author: String,
    pub body: Option<String>,
    pub reply_to: Option<u64>,
    pub edited: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InboxEntry {
    pub community: CommunityId,
    pub community_name: String,
    pub channel: ChannelId,
    pub channel_name: String,
    pub unread: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reaction {
    Like,
    Heart,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageMarks {
    pub id: u64,
    pub pinned: bool,
    pub likes: u32,
    pub hearts: u32,
    pub liked: bool,
    pub hearted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommunityError {
    InvalidInput,
    Unavailable,
    Forbidden,
    RulesRequired,
    RulesChanged,
    LimitReached,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommunityResult {
    Communities(Vec<Membership>),
    Opened(CommunityView),
    Invite(Invite),
    Invites(Vec<Invite>),
    InvitePreview { name: String },
    Messages(Vec<ChannelMessage>),
    Posted(u64),
    Updated,
    Rejected(CommunityError),
    Inbox(Vec<InboxEntry>),
    Marks(MessageMarks),
}
