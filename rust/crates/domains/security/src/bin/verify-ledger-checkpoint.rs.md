# verify-ledger-checkpoint.rs design contract

**Contract:** TRUST12-023 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/bin/verify-ledger-checkpoint.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify declared scope, checkpoint content and separately admitted anchor, output integrity status only; no posting or activation.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

LedgerCheckpointUnqualified produces accurate failure and safe output. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST12-023-A1

Matching digest with wrong trusted Book anchor cannot qualify and leaves all target state unchanged. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/security/src/bin/verify-ledger-checkpoint.rs:87](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/security/src/bin/verify-ledger-checkpoint.rs#L87).

Observed source: The pinned source defines the checkpoint-verification CLI entry point. Static inspection is not acceptance execution, authority or an independent effect receipt.

Required boundary: CLI diagnostic summary reports exact artifact/reference selection and independent verification status without sensitive payload or inferred complete ledger coverage. Missing fixture/result remains NotRun.

**File-specific proposed acceptance (NotRun):** An isolated fictional CLI outcome report marks checkpoint reference present and verification not executed. Show NotRun and no claim of verified ledger or actual CLI execution.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the entry point’s registration and dispatch boundary in [`rust/crates/domains/security/src/bin/verify-ledger-checkpoint.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/bin/verify-ledger-checkpoint.rs). Start at the pinned review anchor **struct Trust**, line 20; an anchor is not a verified runtime effect.

## Does not own

This file does not own the business, policy or persistence rules delegated to authoritative providers. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/bin/verify-ledger-checkpoint.rs
   ↓
protected caller, owner, or authorized reader
```

## Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

## Determinism

Pin selected provider and configuration versions; do not use request arrival as durable ordering.

## Resource safety

Bound startup, cancellation and bounded dispatch; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

## Serialization

Preserve the external request/response adapter contract and internal typed boundaries.

## Testing

Check the exercised entry point with both available and unavailable dependencies. Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1110 · rust/crates/domains/security/src/bin/verify-ledger-checkpoint.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/bin/verify-ledger-checkpoint.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/bin/verify-ledger-checkpoint.rs.md)

Source Git blob: 874dedacb89f9c1eea7dc4e7305cce33c432c269. Companion SHA-256: 4b1a3b0b33b450ee24ff242bbe02df34d7cb89187167a71150d136963348677a.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: entry point. Static source verified; runtime NotRun.

#### Review anchors

- [struct Trust, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/bin/verify-ledger-checkpoint.rs#L20)
- [fn run, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/bin/verify-ledger-checkpoint.rs#L29)
- [fn main, L87](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/bin/verify-ledger-checkpoint.rs#L87)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
