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
