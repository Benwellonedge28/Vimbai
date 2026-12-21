# device_requirements.rs design contract

**Contract:** TRUST7-107 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/recovery/device_requirements.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind independently admitted replacement device and distinguish exact prior incarnation; lineage alone grants nothing.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RecoveryDeviceUnqualified blocks preflight. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-107-A1

Legacy device record cannot be used where distinct new enrolment is required. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Require distinct enrolled replacement identity

[Review scope](../../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `1febef2b6475d44f9db490972fdc60668c08605f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Device lifecycle and recovery policy owners

**Typed input and preconditions:** OriginalDeviceId, ReplacementDeviceId, scoped registration proof and current generation; pinned requires distinct registration..

**Required result:** Retain original identity/history and require approved new device registration with fresh scope before any eligible sync.

**Failure/no-effect boundary:** A replacement cannot inherit sender authority, old receipt clock or eligibility from restored bytes.

**Acceptance cases (NotRun):**

- B110-11-A: Same device ID is not replacement proof.
- B110-11-B: Distinct newly enrolled device may open eligible recovered historical custody without claiming it originated old operations.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/security/src/recovery/device_requirements.rs:7](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/security/src/recovery/device_requirements.rs#L7).

Observed source: The pinned source defines the recovery registration qualification boundary. Static inspection is not acceptance execution, authority or an independent effect receipt.

Required boundary: Recovery registration summary preserves original and proposed registration references and independent distinction/eligibility outcome. Existing labels do not automatically qualify replacement.

**File-specific proposed acceptance (NotRun):** Two fabricated registration descriptors share display name but distinct reference IDs, comparison absent. Keep unresolved and no device or recovery action.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/security/src/recovery/device_requirements.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/recovery/device_requirements.rs). Start at the pinned review anchor **fn require_distinct_registration**, line 7; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/recovery/device_requirements.rs
   ↓
protected caller, owner, or authorized reader
```

## Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

## Serialization

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

## Testing

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1466 · rust/crates/domains/security/src/recovery/device_requirements.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/recovery/device_requirements.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/recovery/device_requirements.rs.md)

Source Git blob: 1febef2b6475d44f9db490972fdc60668c08605f. Companion SHA-256: 4781a6c6f3beeb069ba982b0aa9571573598a8f8a4435c2ef1358cba7a5b162f.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [fn require_distinct_registration, L7](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/recovery/device_requirements.rs#L7)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
