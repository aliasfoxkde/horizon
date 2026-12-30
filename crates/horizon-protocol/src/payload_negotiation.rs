//! Bounded configuration-only metadata negotiation. Application bodies never use this codec.
use crate::buf::{Codec, Ident, Reader, Writer};
use std::collections::BTreeMap;

/// Global raw transport revision, independent of application declaration versions.
pub const RAW_PROTOCOL: u8 = 1;
/// The negotiation channel.
pub const CHANNEL: &str = "horizon:payloads";
/// The most declarations one manifest may hold.
pub const MAX_RECORDS: usize = 4096;
/// The most bytes a manifest may take.
pub const MAX_MANIFEST_BYTES: usize = 1_048_576;
const MAX_STRING: usize = 32767;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
/// When a payload may be used.
pub enum Phase {
    /// During configuration.
    Configuration,
    /// During play.
    Play,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// When a payload is registered.
pub enum RegistrationPhase {
    /// During configuration.
    Configuration,
    /// During play.
    Play,
    /// In both.
    Common,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Which way a payload travels.
pub enum Flow {
    /// From the server.
    ToClient,
    /// To it.
    ToServer,
    /// Both ways.
    Bidirectional,
}
#[derive(Clone, Debug, PartialEq, Eq)]
/// Why negotiation failed.
pub enum Error {
    /// The manifest could not be decoded.
    Codec(String),
    /// The metadata is too large.
    MetadataTooLarge,
    /// It holds too many declarations.
    TooManyRecords,
    /// A declaration's flags are invalid.
    InvalidFlags,
    /// A payload id is invalid.
    InvalidId(String),
    /// A version is invalid.
    InvalidVersion,
    /// A payload was declared twice.
    Duplicate {
        /// The phase it was declared in.
        phase: Phase,
        /// Its id.
        id: String,
    },
    /// Bytes followed the manifest.
    TrailingBytes,
    /// An offer was not expected.
    UnexpectedOffer,
    /// The negotiation already finished.
    Frozen,
    /// The peer sent no protocol response.
    MissingProtocolResponse,
    /// The peer speaks another protocol version.
    ProtocolVersion {
        /// The peer's, if it named one.
        peer: Option<u8>,
    },
    /// A declaration the peer cannot use.
    Incompatible {
        /// The phase.
        phase: Phase,
        /// The payload id.
        id: String,
        /// Why.
        reason: Mismatch,
        /// What we declared: flow and version.
        local: Option<(String, Flow)>,
        /// What the peer declared.
        peer: Option<(String, Flow)>,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Why a declaration does not match the peer's.
pub enum Mismatch {
    /// The peer does not have it.
    Missing,
    /// Its version differs.
    Version,
    /// Its direction differs.
    Direction,
    /// Typed declarations of one version whose value types have other schemas.
    Schema,
}

/// What a typed declaration's version holds after the application version, before its
/// schema fingerprint (mod_api's `PAYLOAD_SCHEMA_MARKER`).
pub const SCHEMA_MARKER: &str = "+payload-schema.";

/// Whether two versions are typed declarations of one application version with other schemas.
fn schema_differs(local: &str, peer: &str) -> bool {
    match (
        local.rsplit_once(SCHEMA_MARKER),
        peer.rsplit_once(SCHEMA_MARKER),
    ) {
        (Some((local, a)), Some((peer, b))) => local == peer && a != b,
        _ => false,
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Incompatible {
                phase,
                id,
                reason,
                local,
                peer,
            } => {
                write!(
                    f,
                    "incompatible payload {id} ({phase:?}): {reason:?}; local {local:?}, peer {peer:?}"
                )
            }
            Self::MissingProtocolResponse => write!(
                f,
                "Horizon raw protocol: missing response on horizon:payloads"
            ),
            Self::ProtocolVersion { peer } => write!(
                f,
                "Horizon raw protocol version mismatch: local {RAW_PROTOCOL}, peer {peer:?}"
            ),
            Self::Duplicate { phase, id } => write!(f, "duplicate payload {id} ({phase:?})"),
            Self::InvalidId(id) => write!(f, "invalid payload id {id}"),
            Self::Codec(reason) => write!(f, "payload manifest codec: {reason}"),
            other => write!(f, "payload negotiation: {other:?}"),
        }
    }
}
impl std::error::Error for Error {}
impl From<crate::Error> for Error {
    fn from(e: crate::Error) -> Self {
        Self::Codec(e.to_string())
    }
}

/// Validated immutable phase/id declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    phase: Phase,
    id: String,
    flow: Flow,
    version: String,
    optional: bool,
}
impl Entry {
    /// When it may be used.
    pub fn phase(&self) -> Phase {
        self.phase
    }
    /// Its id.
    pub fn id(&self) -> &str {
        &self.id
    }
    /// Which way it travels.
    pub fn flow(&self) -> Flow {
        self.flow
    }
    /// Its version.
    pub fn version(&self) -> &str {
        &self.version
    }
    /// Whether it is optional.
    pub fn optional(&self) -> bool {
        self.optional
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
/// A set of declarations to negotiate.
pub struct Manifest {
    entries: Vec<Entry>,
}
impl Manifest {
    /// Its declarations, by phase and id.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }
    /// Starts building one.
    pub fn builder() -> ManifestBuilder {
        ManifestBuilder::default()
    }
}
#[derive(Default)]
/// Builds a manifest.
pub struct ManifestBuilder {
    entries: BTreeMap<(Phase, String), Entry>,
    record_bytes: usize,
}
fn varint_bytes(n: usize) -> usize {
    if n < 128 {
        1
    } else if n < 16384 {
        2
    } else {
        3
    }
}
impl ManifestBuilder {
    /// Adds a declaration.
    pub fn register(
        &mut self,
        phase: RegistrationPhase,
        id: &str,
        flow: Flow,
        version: &str,
        optional: bool,
    ) -> Result<(), Error> {
        if id.encode_utf16().count() > MAX_STRING {
            return Err(Error::InvalidId(id.into()));
        }
        let mut w = Writer::new();
        w.string(id);
        let parsed =
            Ident::read(&mut Reader::new(&w.data)).map_err(|_| Error::InvalidId(id.into()))?;
        if parsed != id
            || id
                .split_once(':')
                .is_none_or(|(n, p)| n.is_empty() || p.is_empty())
        {
            return Err(Error::InvalidId(id.into()));
        }
        if version.trim().is_empty() || version.encode_utf16().count() > MAX_STRING {
            return Err(Error::InvalidVersion);
        }
        let phases: &[Phase] = match phase {
            RegistrationPhase::Configuration => &[Phase::Configuration],
            RegistrationPhase::Play => &[Phase::Play],
            RegistrationPhase::Common => &[Phase::Configuration, Phase::Play],
        };
        if self.entries.len() + phases.len() > MAX_RECORDS {
            return Err(Error::TooManyRecords);
        }
        let record_bytes = self.record_bytes
            + phases.len()
                * (3 + varint_bytes(id.len())
                    + id.len()
                    + varint_bytes(version.len())
                    + version.len());
        if 2 + varint_bytes(self.entries.len() + phases.len()) + record_bytes > MAX_MANIFEST_BYTES {
            return Err(Error::MetadataTooLarge);
        }
        for &phase in phases {
            if self.entries.contains_key(&(phase, id.into())) {
                return Err(Error::Duplicate {
                    phase,
                    id: id.into(),
                });
            }
        }
        self.record_bytes = record_bytes;
        for &phase in phases {
            self.entries.insert(
                (phase, id.into()),
                Entry {
                    phase,
                    id: id.into(),
                    flow,
                    version: version.into(),
                    optional,
                },
            );
        }
        Ok(())
    }
    /// Builds it.
    pub fn finish(self) -> Result<Manifest, Error> {
        let manifest = Manifest {
            entries: self.entries.into_values().collect(),
        };
        Ok(manifest)
    }
}

/// Wire: byte tag (Query = 0, Offer = 1), byte global RAW_PROTOCOL.
/// Offer then carries VarInt count and phase/id/flow/version/optional records.
/// Phase: 0 configuration, 1 play; flow: 0 to client, 1 to server, 2 bidirectional.
/// IDs and application versions are VarInt-length UTF-8 strings; optional is byte 0/1.
/// No old envelope or unmarked control compatibility is supported.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Control {
    /// Asks the peer for its manifest.
    Query,
    /// Sends one's own.
    Offer(Manifest),
}
impl Control {
    /// Its wire form.
    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        let mut w = Writer::new();
        match self {
            Self::Query => {
                w.u8(0);
                w.u8(RAW_PROTOCOL);
            }
            Self::Offer(m) => {
                w.u8(1);
                w.u8(RAW_PROTOCOL);
                w.varint(m.entries.len() as i32);
                for e in &m.entries {
                    w.u8(e.phase as u8);
                    w.string(&e.id);
                    w.u8(e.flow as u8);
                    w.string(&e.version);
                    w.bool(e.optional);
                    if w.data.len() > MAX_MANIFEST_BYTES {
                        return Err(Error::MetadataTooLarge);
                    }
                }
            }
        }
        Ok(w.data)
    }
    /// From its wire form.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        // Bound the complete borrowed input before allocating any metadata.
        if bytes.len() > MAX_MANIFEST_BYTES {
            return Err(Error::MetadataTooLarge);
        }
        let mut r = Reader::new(bytes);
        let tag = r.u8()?;
        if tag > 1 {
            return Err(Error::InvalidFlags);
        }
        let peer = r.u8().ok();
        if peer != Some(RAW_PROTOCOL) {
            return Err(Error::ProtocolVersion { peer });
        }
        let message = match tag {
            0 => Self::Query,
            1 => {
                let count = r.varint()?;
                if count < 0 || count as usize > MAX_RECORDS {
                    return Err(Error::TooManyRecords);
                }
                let mut b = Manifest::builder();
                for _ in 0..count {
                    let phase = match r.u8()? {
                        0 => RegistrationPhase::Configuration,
                        1 => RegistrationPhase::Play,
                        _ => return Err(Error::InvalidFlags),
                    };
                    let id = r.string(MAX_STRING)?;
                    let flow = match r.u8()? {
                        0 => Flow::ToClient,
                        1 => Flow::ToServer,
                        2 => Flow::Bidirectional,
                        _ => return Err(Error::InvalidFlags),
                    };
                    let version = r.string(MAX_STRING)?;
                    let optional = match r.u8()? {
                        0 => false,
                        1 => true,
                        _ => return Err(Error::InvalidFlags),
                    };
                    b.register(phase, &id, flow, &version, optional)?;
                }
                Self::Offer(b.finish()?)
            }
            _ => return Err(Error::InvalidFlags),
        };
        if r.remaining() != 0 {
            return Err(Error::TrailingBytes);
        }
        Ok(message)
    }
}

/// One instance per configuration epoch. Errors are admission failures; discard the instance.
pub struct Negotiation {
    local: Manifest,
    offered: bool,
    /// Whether this end sent a Query.
    queried: bool,
    protocol_required: bool,
    /// Whether the peer sent any control message.
    heard: bool,
    frozen: Option<Vec<Entry>>,
}
impl Negotiation {
    /// Over our own manifest.
    pub fn new(local: Manifest) -> Self {
        Self {
            local,
            offered: false,
            queried: false,
            protocol_required: false,
            heard: false,
            frozen: None,
        }
    }
    /// Call once at setup, or not at all: empty installations emit no control traffic, and
    /// an endpoint may leave the first Query to its peer.
    pub fn initial(&mut self) -> Option<Control> {
        let query = !self.local.entries.is_empty();
        self.queried |= query;
        query.then_some(Control::Query)
    }
    /// Require a marked response for Horizon-branded peers, including empty installations.
    /// Both endpoints announce this before their existing configuration barrier: a Query
    /// when this end has sent none and neither offered nor froze yet.
    pub fn require_protocol(&mut self) -> Option<Control> {
        self.protocol_required = true;
        let query = !self.queried && !self.offered && self.frozen.is_none();
        self.queried |= query;
        query.then_some(Control::Query)
    }
    /// The declarations both sides accepted, once frozen.
    pub fn accepted(&self) -> Option<&[Entry]> {
        self.frozen.as_deref()
    }
    /// Takes a message and answers it, if it needs an answer.
    pub fn receive(&mut self, control: Control) -> Result<Option<Control>, Error> {
        self.heard = true;
        if self.frozen.is_some() {
            return Err(match control {
                Control::Offer(_) => Error::UnexpectedOffer,
                Control::Query => Error::Frozen,
            });
        }
        match control {
            Control::Query => Ok(self.offer()),
            Control::Offer(peer) => {
                let accepted = intersect(&self.local, &peer)?;
                let reply = self.offer();
                self.frozen = Some(accepted);
                Ok(reply)
            }
        }
    }
    fn offer(&mut self) -> Option<Control> {
        if self.offered {
            None
        } else {
            self.offered = true;
            Some(Control::Offer(self.local.clone()))
        }
    }
    /// Invoke only at the real known-packs/FinishConfiguration ordering barrier.
    pub fn finish_without_offer(&mut self) -> Result<(), Error> {
        if self.frozen.is_none() {
            if self.protocol_required {
                return Err(Error::MissingProtocolResponse);
            }
            self.frozen = Some(intersect(&self.local, &Manifest::default())?);
        }
        Ok(())
    }
    /// [`Self::finish_without_offer`] for a client meeting a Horizon server that predates
    /// this negotiation (servers before 2026-11-16 never send on [`CHANNEL`]). A required
    /// peer that sent nothing at all is admitted like a vanilla peer, with only optional
    /// declarations dropped, and this returns `true`. A peer that sent anything keeps every
    /// check: without its Offer it is still `MissingProtocolResponse`.
    pub fn finish_allowing_silent_peer(&mut self) -> Result<bool, Error> {
        let silent = self.protocol_required && !self.heard && self.frozen.is_none();
        if silent {
            self.frozen = Some(intersect(&self.local, &Manifest::default())?);
        }
        self.finish_without_offer()?;
        Ok(silent)
    }
}
fn intersect(local: &Manifest, peer: &Manifest) -> Result<Vec<Entry>, Error> {
    let l: BTreeMap<_, _> = local
        .entries
        .iter()
        .map(|e| ((e.phase, e.id.as_str()), e))
        .collect();
    let p: BTreeMap<_, _> = peer
        .entries
        .iter()
        .map(|e| ((e.phase, e.id.as_str()), e))
        .collect();
    let mut accepted = Vec::new();
    for (key, a) in &l {
        let b = p.get(key);
        let mismatch = match b {
            None => Some(Mismatch::Missing),
            Some(b) if schema_differs(&a.version, &b.version) => Some(Mismatch::Schema),
            Some(b) if a.version != b.version => Some(Mismatch::Version),
            Some(b) if a.flow != b.flow => Some(Mismatch::Direction),
            _ => None,
        };
        if let Some(reason) = mismatch {
            // Optional permits absence, not contradictory declarations at both ends. Another
            // value schema on both optional ends is absence: neither end can read the other.
            let absent = match b {
                None => a.optional,
                Some(b) => reason == Mismatch::Schema && a.optional && b.optional,
            };
            if !absent {
                return Err(Error::Incompatible {
                    phase: a.phase,
                    id: a.id.clone(),
                    reason,
                    local: Some((a.version.clone(), a.flow)),
                    peer: b.map(|b| (b.version.clone(), b.flow)),
                });
            }
        } else {
            accepted.push((*a).clone());
        }
    }
    for (key, b) in &p {
        if !l.contains_key(key) && !b.optional {
            return Err(Error::Incompatible {
                phase: b.phase,
                id: b.id.clone(),
                reason: Mismatch::Missing,
                local: None,
                peer: Some((b.version.clone(), b.flow)),
            });
        }
    }
    Ok(accepted)
}

#[cfg(test)]
mod tests;
