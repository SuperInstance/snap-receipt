//! Hash a canonical occupancy-snap snapshot and refuse a later exclusive
//! or rate claim whose snap digest does not match.
//!
//! `occupancy-snap` returns holder pids, ports, util, and ollama emptiness.
//! A later process cannot cite that in-memory snap. This crate writes a
//! digest. It does not kill holders and does not emit a rate field.
//!
//! ```
//! use snap_receipt::{cite, digest, ClaimKind, Holder, SnapView};
//!
//! let snap_a = SnapView::with_holders(vec![Holder { pid: 2578, name: "queue".into() }]);
//! let snap_b = SnapView::with_holders(vec![Holder { pid: 2170, name: "python".into() }]);
//! assert_ne!(digest(&snap_a), digest(&snap_b));
//! let digest_a = digest(&snap_a);
//! assert!(cite(&digest_a, &snap_b, ClaimKind::Rate).is_err());
//! ```

#![forbid(unsafe_code)]

mod sha256;

use std::fmt;

/// GPU memory as copied from an occupancy snap. Unknown is not zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MemoryReading {
    Mib(u64),
    Unknown,
}

impl MemoryReading {
    fn canonical(&self) -> String {
        match self {
            MemoryReading::Mib(n) => format!("{n}"),
            MemoryReading::Unknown => "unknown".into(),
        }
    }
}

/// One compute holder copied from an occupancy snap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holder {
    pub pid: u32,
    pub name: String,
}

/// Listen or down for one named port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortState {
    Listen,
    Down,
}

impl PortState {
    fn canonical(self) -> &'static str {
        match self {
            PortState::Listen => "listen",
            PortState::Down => "down",
        }
    }
}

/// One named port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PortSnap {
    pub port: u16,
    pub state: PortState,
}

/// Canonical occupancy snapshot the caller copies from `occupancy-snap`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapView {
    pub compute_holders: Vec<Holder>,
    pub ports: Vec<PortSnap>,
    pub util_percent: Option<u8>,
    pub device_memory_used: MemoryReading,
    pub ollama_ps_empty: bool,
}

impl SnapView {
    /// Build a snap that names only holder pids. Ports stay empty.
    pub fn with_holders(compute_holders: Vec<Holder>) -> Self {
        Self {
            compute_holders,
            ports: Vec::new(),
            util_percent: None,
            device_memory_used: MemoryReading::Unknown,
            ollama_ps_empty: true,
        }
    }
}

/// Exclusive or rate claim. This crate checks the digest. It does not
/// measure a rate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimKind {
    Exclusive,
    Rate,
}

/// Successful cite. There is no rate field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CitePass {
    pub digest: String,
    pub kind: ClaimKind,
}

/// Why a digest or cite was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReceiptError {
    DigestMismatch { cited: String, found: String },
    BadDigest,
}

impl fmt::Display for ReceiptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReceiptError::DigestMismatch { cited, found } => {
                write!(f, "snap digest mismatch cited={cited} found={found}")
            }
            ReceiptError::BadDigest => write!(f, "digest is not 64 lowercase hex digits"),
        }
    }
}

impl std::error::Error for ReceiptError {}

/// Canonical text of a snapshot. Holders sort by pid. Ports sort by port.
pub fn canonical(snap: &SnapView) -> String {
    let mut holders = snap.compute_holders.clone();
    holders.sort_by_key(|holder| holder.pid);
    let mut ports = snap.ports.clone();
    ports.sort_by_key(|port| port.port);

    let mut out = String::from("occupancy-snap-v1\n");
    match snap.util_percent {
        Some(util) => out.push_str(&format!("util {util}\n")),
        None => out.push_str("util unknown\n"),
    }
    out.push_str(&format!(
        "device_memory_used {}\n",
        snap.device_memory_used.canonical()
    ));
    out.push_str(&format!("ollama_ps_empty {}\n", snap.ollama_ps_empty));
    out.push_str(&format!("compute_holders {}\n", holders.len()));
    for holder in holders {
        out.push_str(&format!("holder pid={} name={}\n", holder.pid, holder.name));
    }
    for port in ports {
        out.push_str(&format!("port {} {}\n", port.port, port.state.canonical()));
    }
    out
}

/// SHA-256 hex digest of the canonical snapshot.
pub fn digest(snap: &SnapView) -> String {
    sha256::sha256_hex(canonical(snap).as_bytes())
}

/// Cite a later exclusive or rate claim against a snap digest.
///
/// The presented snap must hash to the cited digest. A Rate claim against
/// digest A, presented with snap B, refuses. Success has no rate field.
pub fn cite(cited: &str, snap: &SnapView, kind: ClaimKind) -> Result<CitePass, ReceiptError> {
    if cited.len() != 64
        || !cited
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(ReceiptError::BadDigest);
    }
    let found = digest(snap);
    if found != cited {
        return Err(ReceiptError::DigestMismatch {
            cited: cited.to_string(),
            found,
        });
    }
    Ok(CitePass {
        digest: cited.to_string(),
        kind,
    })
}

/// This crate does not kill holders.
pub fn kill_holders() -> Result<(), &'static str> {
    Err("snap-receipt does not kill holders")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(pid: u32) -> SnapView {
        SnapView::with_holders(vec![Holder {
            pid,
            name: "holder".into(),
        }])
    }

    #[test]
    fn empty_sha256_matches_known_digest() {
        assert_eq!(
            sha256::sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn two_holder_pid_sets_emit_two_digests() {
        assert_ne!(digest(&snap(2578)), digest(&snap(2170)));
    }

    #[test]
    fn rate_claim_against_digest_a_with_snap_b_refuses() {
        let snap_a = snap(2578);
        let snap_b = snap(2170);
        let digest_a = digest(&snap_a);
        match cite(&digest_a, &snap_b, ClaimKind::Rate) {
            Err(ReceiptError::DigestMismatch { cited, found }) => {
                assert_eq!(cited, digest_a);
                assert_eq!(found, digest(&snap_b));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn matching_digest_cites_without_a_rate_field() {
        let snap_a = snap(2578);
        let digest_a = digest(&snap_a);
        let pass = cite(&digest_a, &snap_a, ClaimKind::Rate).unwrap();
        assert_eq!(pass.kind, ClaimKind::Rate);
        let debug = format!("{pass:?}");
        assert!(!debug.contains("rate_value"));
        assert!(!debug.contains("tok/s"));
    }

    #[test]
    fn crate_does_not_kill_holders() {
        assert!(kill_holders().is_err());
    }
}
