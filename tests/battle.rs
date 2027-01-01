use snap_receipt::{
    cite, digest, kill_holders, ClaimKind, Holder, MemoryReading, PortSnap, PortState,
    ReceiptError, SnapView,
};

fn holders(pids: &[(u32, &str)]) -> SnapView {
    SnapView {
        compute_holders: pids
            .iter()
            .map(|(pid, name)| Holder {
                pid: *pid,
                name: (*name).to_string(),
            })
            .collect(),
        ports: vec![
            PortSnap {
                port: 8001,
                state: PortState::Down,
            },
            PortSnap {
                port: 11434,
                state: PortState::Listen,
            },
        ],
        util_percent: Some(97),
        device_memory_used: MemoryReading::Unknown,
        ollama_ps_empty: true,
    }
}

/// First falsifier: two snaps with different holder pid sets emit two digests.
#[test]
fn two_snaps_with_different_holder_pids_emit_two_digests() {
    let snap_a = holders(&[(2578, "thor_math_queue.py")]);
    let snap_b = holders(&[(2170, "python"), (122602, "godot")]);
    assert_ne!(digest(&snap_a), digest(&snap_b));
}

/// A Rate claim against digest A, presented with snap B, refuses.
#[test]
fn rate_claim_against_digest_a_presented_with_snap_b_refuses() {
    let snap_a = holders(&[(2578, "thor_math_queue.py")]);
    let snap_b = holders(&[(2170, "python")]);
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
fn exclusive_claim_against_digest_a_presented_with_snap_b_refuses() {
    let snap_a = holders(&[(2578, "thor_math_queue.py")]);
    let snap_b = holders(&[(2170, "python")]);
    assert!(cite(&digest(&snap_a), &snap_b, ClaimKind::Exclusive).is_err());
}

#[test]
fn matching_digest_admits_rate_claim_without_rate_field() {
    let snap_a = holders(&[(2578, "thor_math_queue.py")]);
    let pass = cite(&digest(&snap_a), &snap_a, ClaimKind::Rate).unwrap();
    let debug = format!("{pass:?}");
    assert!(!debug.contains("rate_value"));
    assert!(!debug.to_ascii_lowercase().contains("tok/s"));
    assert!(!debug.to_ascii_lowercase().contains("gflops"));
}

#[test]
fn holder_order_does_not_change_digest() {
    let left = holders(&[(2578, "queue"), (2170, "python")]);
    let right = holders(&[(2170, "python"), (2578, "queue")]);
    assert_eq!(digest(&left), digest(&right));
}

#[test]
fn unknown_memory_is_not_zero() {
    let mut unknown = holders(&[(2578, "queue")]);
    unknown.device_memory_used = MemoryReading::Unknown;
    let mut zero = holders(&[(2578, "queue")]);
    zero.device_memory_used = MemoryReading::Mib(0);
    assert_ne!(digest(&unknown), digest(&zero));
}

#[test]
fn crate_does_not_kill_holders() {
    assert_eq!(
        kill_holders(),
        Err("snap-receipt does not kill holders")
    );
}

#[test]
fn bad_digest_refuses() {
    let snap_a = holders(&[(2578, "queue")]);
    assert_eq!(
        cite("not-a-digest", &snap_a, ClaimKind::Rate),
        Err(ReceiptError::BadDigest)
    );
}

#[test]
fn digest_is_64_lowercase_hex() {
    let digest = digest(&holders(&[(2578, "queue")]));
    assert_eq!(digest.len(), 64);
    assert!(digest.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
}
