//! The Minecraft Java Edition network protocol (of the version in `horizon_core::version`):
//! primitive codecs, framing, compression, encryption, and typed packets for
//! every connection state, shared by the Horizon client and (later) server.
// `deny`, not `forbid`: crypto/blocks.rs allows the ARMv8 AES intrinsics, nothing else.
#![deny(unsafe_code)]
/// Speaking to servers of an older release: the first layer of the native protocol adapter.
pub mod adapter;
/// An anvil level cost that does not fit in `ClientboundContainerSetDataPacket`.
pub mod anvil_cost;
/// Attachment sync: the values of a native mod's synced attachments.
pub mod attachment_sync;
/// Byte buffers with vanilla's primitive encodings (FriendlyByteBuf, VarInt, and friends).
pub mod buf;
/// Chunk column payloads: ClientboundLevelChunkPacketData (heightmaps, the block data).
pub mod chunk;
/// A blocking connection with vanilla's pipeline: optional AES/CFB8 encryption.
pub mod connection;
/// Connection encryption (Crypt.getCipher: AES/CFB8/NoPadding with the shared secret).
pub mod crypto;
/// Private custom recipe-book synchronization capability, independent of mod payloads.
pub mod custom_book;
/// SynchedEntityData values (ClientboundSetEntityDataPacket).
pub mod entity_data;
/// Packet framing (Varint21FrameDecoder / Varint21LengthFieldPrepender).
pub mod frame;
/// `net.minecraft.util.HashOps` over Guava's CRC32C: the canonical hash of a payload.
pub mod hash_ops;
/// Packet ids per connection state and direction for protocol 777 (26.3).
pub mod ids;
/// Item stacks on the wire (ItemStack.OPTIONAL_STREAM_CODEC).
pub mod item;
/// Menu extra data: what a Horizon server tells a Horizon client about a menu.
pub mod menu_extra;
/// Configuration-phase mod compatibility: only both-side ids and versions cross.
pub mod mod_list;
/// Typed packets per connection state and direction.
pub mod packets;
/// Passage sync: the passages a native mod registered in a level.
pub mod passage_sync;
/// Bounded configuration-only metadata negotiation.
pub mod payload_negotiation;
/// Quiet commands: a client mod's batch of commands that a Horizon server runs.
pub mod quiet;
/// Registry id tables: built-in registries and data-driven ones.
pub mod registry;
mod resolver;
pub use resolver::server_redirect;
/// RSA for the online-mode login: the server's X.509 public key.
pub mod rsa;
/// Secure chat as vanilla 26.3's server keeps it: a player's profile key.
pub mod secure_chat;
/// How many play on a Minecraft server, by the server-list status ping.
pub mod server_status;
/// The multiplayer server list, stored like vanilla's ServerList.
pub mod servers;
/// Chat components as sent on the network (ComponentSerialization in NBT form).
pub mod text;
/// Viewed levels: a client that keeps levels besides its own.
pub mod viewed_levels;

/// SharedConstants.getProtocolVersion().
pub const PROTOCOL_VERSION: i32 = horizon_core::version::PROTOCOL_VERSION;
/// The game version servers report in their status.
pub const GAME_VERSION: &str = horizon_core::VANILLA_VERSION;

/// Connection protocol states (ConnectionProtocol).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum State {
    /// Before anything else.
    Handshake,
    /// Asking for the server's status.
    Status,
    /// Logging in.
    Login,
    /// Configuring before play.
    Configuration,
    /// In the game.
    Play,
}
/// PacketFlow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    /// From the server.
    Clientbound,
    /// To it.
    Serverbound,
}

/// A malformed or unsupported packet, or a failed connection. The second field
/// classifies the failures callers act on; a unit variant costs no size, which
/// matters here: `Error` rides in every recursive decode frame, and growing it
/// overflowed `deeply_nested_bundles_still_decode`'s network stack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String, Option<SizeRefusal>);
#[derive(Clone, Debug, PartialEq, Eq)]
enum SizeRefusal {
    Payload(packets::custom_payload::PayloadTooLarge),
    Frame(frame::FrameTooLarge),
    /// The server's host name has no addresses (`ServerNameResolver.resolveAddress` empty).
    UnknownHost,
}
impl Error {
    const TIMED_OUT: &str = "Timed out";
    const END_OF_STREAM: &str = "Connection closed by the server";
    /// From a message.
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into(), None)
    }
    /// A directional custom payload exceeded its body capacity.
    pub fn payload_too_large(id: &str, size: usize, limit: usize) -> Self {
        let detail = packets::custom_payload::PayloadTooLarge {
            id: id.into(),
            size,
            limit,
        };
        Self(
            format!("PayloadTooLarge {{ id: {id}, size: {size}, limit: {limit} }}"),
            Some(SizeRefusal::Payload(detail)),
        )
    }
    /// Structured size refusal, retained for callers that expose their own error vocabulary.
    pub fn payload_limit(&self) -> Option<&packets::custom_payload::PayloadTooLarge> {
        match &self.1 {
            Some(SizeRefusal::Payload(detail)) => Some(detail),
            _ => None,
        }
    }
    /// A packet cannot fit the connection's framing or compression pipeline.
    pub fn frame_too_large(detail: frame::FrameTooLarge) -> Self {
        Self(
            format!("FrameTooLarge {detail:?}"),
            Some(SizeRefusal::Frame(detail)),
        )
    }
    /// Structured whole-packet refusal, before any bytes are written.
    pub fn frame_limit(&self) -> Option<&frame::FrameTooLarge> {
        match &self.1 {
            Some(SizeRefusal::Frame(detail)) => Some(detail),
            _ => None,
        }
    }
    /// The read timeout passed with nothing received (netty's
    /// `ReadTimeoutException`, which `Connection.exceptionCaught` reports as
    /// `disconnect.timeout`).
    pub fn timed_out() -> Self {
        Self::new(Self::TIMED_OUT)
    }
    /// Whether a read timed out.
    pub fn is_timed_out(&self) -> bool {
        self.0 == Self::TIMED_OUT
    }
    /// The peer closed the stream (`Connection.channelInactive`).
    pub fn end_of_stream() -> Self {
        Self::new(Self::END_OF_STREAM)
    }
    /// Whether the peer closed the connection.
    pub fn is_end_of_stream(&self) -> bool {
        self.0 == Self::END_OF_STREAM
    }
    /// A host name that resolved to no address: vanilla's empty
    /// `ServerNameResolver.resolveAddress`, which a join shows as
    /// `disconnect.unknownHost` and the server list as `cannot_connect` (via
    /// `ServerStatusPinger.onPingFailed`). `detail` is the resolver's message, for logs.
    pub fn unknown_host(host: &str, detail: Option<&dyn std::fmt::Display>) -> Self {
        let text = match detail {
            Some(detail) => format!("Unknown host {host}: {detail}"),
            None => format!("Unknown host {host}"),
        };
        Self(text, Some(SizeRefusal::UnknownHost))
    }
    /// Whether the host had no addresses.
    pub fn is_unknown_host(&self) -> bool {
        matches!(self.1, Some(SizeRefusal::UnknownHost))
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::new(e.to_string())
    }
}
/// A protocol result.
pub type Result<T> = std::result::Result<T, Error>;

/// Engine-owned packet allocation accounting.
pub mod retained;
