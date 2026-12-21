# export_policy.rs design contract

**Batch 076 implementation handoff reconciliation.** Bind exact releasable fields and Book scope; exclude unauthorized third-party originals, derivatives and metadata before private publishing. See [operation contracts](../../../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST10-064 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/data_protection/export_policy.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve trusted placement and protected publication authority for exact export scope; no raw or fallback delivery.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ProtectedExportUnqualified retains data privately. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-064-A1

Unknown destination policy stops publication even after staging verified. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Bind processing placement, output and disclosure independently

[Review scope](../../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `91e1b5ad48245627c77beff0d96f728c787599af`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Security policy and authorized recovery host

**Typed input and preconditions:** KeyDomain, Book/Org, RecoveryOperation, trusted endpoint, residency, retention and exact destination digest; pinned verifies these separately..

**Required result:** Return processing eligibility, placement eligibility or limited authorized disclosure as distinct evidence. Bind output class and scope.

**Failure/no-effect boundary:** Processing permission does not authorize external recipient or destination substitution; expired archive fails current policy.

**Acceptance cases (NotRun):**

- B112-06-A: Eligible Verify in approved placement returns bounded, redacted evidence only.
- B112-06-B: Allowed decrypt but output destination missing appropriate protection: no publishable artifact.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/security/src/data_protection/export_policy.rs:22](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/security/src/data_protection/export_policy.rs#L22).

Observed source: A named recovery-protection descriptor is declared in the pinned source, distinct from export or recovery effects.

Required boundary: An export-readiness report retains stated protection profile and separately observed recovery/verification outcome. Declared profile cannot prove archive created, verified or disclosed.

**File-specific proposed acceptance (NotRun):** An inert export summary records protection profile P1 with no external validation or delivery evidence. Keep NotRun and no data access or export.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/security/src/data_protection/export_policy.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/data_protection/export_policy.rs). Start at the pinned review anchor **struct RecoveryProtection**, line 22; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/data_protection/export_policy.rs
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

## F1216 · rust/crates/domains/security/src/data_protection/export_policy.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/data_protection/export_policy.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/data_protection/export_policy.rs.md)

Source Git blob: 91e1b5ad48245627c77beff0d96f728c787599af. Companion SHA-256: 0d5252c66981363c19a37d3e65f56071a403479b8e0250a83204f3ecba81f573.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [struct RecoveryProtection, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/data_protection/export_policy.rs#L22)
- [fn require_processing, L33](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/data_protection/export_policy.rs#L33)
- [fn require_destination, L56](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/data_protection/export_policy.rs#L56)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
