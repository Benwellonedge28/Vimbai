# degraded_operation.rs design contract

**Contract:** TRUST7-106 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/recovery/degraded_operation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Differentiate read-only verification from publication or repaired state; disclose permitted diagnostics only.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RecoveryDegradedReadOnly prohibits writes. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-106-A1

Signed candidate verifies in degraded mode but publication does not reach owner. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Keep bounded verification non-publishing

[Review scope](../../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8d0ebebc0df5cdda90f443d1edf359082de3ad24`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Recovery policy owner

**Typed input and preconditions:** RecoveryKind, explicit destination kind, auth and operation evidence; pinned parser distinguishes verify and SQLite/Postgres restore selectors..

**Required result:** Treat Verify as a read-only evidence stage, with no publish/ref changes. Each restore target requires separately authorized destination and bounded verification.

**Failure/no-effect boundary:** Operator intent or optional output path does not grant permission to write or activate.

**Acceptance cases (NotRun):**

- B110-10-A: Valid verify operation produces check evidence and leaves candidate destination absent.
- B110-10-B: Mismatch operation/destination rejected before loading.


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/security/src/recovery/degraded_operation.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/recovery/degraded_operation.rs). Start at the pinned review anchor **enum RecoveryOperation**, line 6; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/domains/security/src/recovery/degraded_operation.rs:6` (`enum RecoveryOperation {`): Recovery operation vocabulary is declared as a distinct typed enum in the source.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: Administrative recovery intent metadata retains operation kind and source edition; merely recording a recovery operation does not imply it executed.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/recovery/degraded_operation.rs
   ↓
protected caller, owner, or authorized reader
```

# Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

# Serialization

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

# Testing

File-specific proposed acceptance (NotRun): Synthetic recovery operation descriptor O has a recorded plan and no independent result; view states requested only without asserting execution.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1465 · rust/crates/domains/security/src/recovery/degraded_operation.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/recovery/degraded_operation.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/recovery/degraded_operation.rs.md)

Source Git blob: 8d0ebebc0df5cdda90f443d1edf359082de3ad24. Companion SHA-256: 3abf98025ce676bb96d49391e9edbe8224d623f19106978d0ebb386371139c47.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [enum RecoveryOperation, L6](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/recovery/degraded_operation.rs#L6)
- [fn parse, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/recovery/degraded_operation.rs#L16)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
