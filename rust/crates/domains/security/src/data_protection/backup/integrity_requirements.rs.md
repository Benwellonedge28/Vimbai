# integrity_requirements.rs design contract

**Contract:** TRUST6-068 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Protect staged archive integrity through qualified provider and exact archive binding; separate verified bytes from completeness and current authority.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BackupIntegrityUnverified leaves existing backup state unchanged. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-068-A1

Valid encoded chunks from two archives cannot be combined as verified complete. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Authenticate archive identity before consuming contents

[Review scope](../../../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d5161fdb293ae7770fae09863694ab24b4006e66`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Security owns archive cryptographic verification

**Typed input and preconditions:** Book scope, ArchiveId, key epoch, bounded encoded bytes and format revision; pinned seal/open binds key and archive..

**Required result:** Verify selected bytes and scope with entitled custodian before passing authenticated content to restore processor. A signed identity must still match actual bytes.

**Failure/no-effect boundary:** Wrong scope/key or malformed artifact yields no decoded business data, new custody receipt or recovery state.

**Acceptance cases (NotRun):**

- B110-08-A: Known valid authorized archive opens only under same scoped verification policy.
- B110-08-B: Archive bytes that differ from manifest fail qualification before staging durable rows.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs:45](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs#L45).

Observed source: The pinned source defines the backup integrity-qualification boundary. Static inspection is not acceptance execution, authority or an independent effect receipt.

Required boundary: Backup-integrity summary preserves original archive reference, declared integrity profile and independently reported coverage/verification result. A seal label does not prove complete bytes or successful restore.

**File-specific proposed acceptance (NotRun):** A fabricated archive report has seal marker but missing complete verification evidence. Keep unqualified and no actual archive, encryption or verification.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs). Start at the pinned review anchor **struct Envelope**, line 25; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs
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

## F1209 · rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs.md)

Source Git blob: d5161fdb293ae7770fae09863694ab24b4006e66. Companion SHA-256: ee1edc757484791e0e6dd6d8ef501efe7b7d0b08c3049f64931200e71d8caf0d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [struct Envelope, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs#L25)
- [fn binding, L32](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs#L32)
- [fn seal, L45](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs#L45)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
