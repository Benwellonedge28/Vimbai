# export_requirements.rs design contract

**Batch 076 implementation handoff reconciliation.** Retain existing evidence checks; a minimized projected export still needs current scoped permission and cannot substitute for full Book export evidence. See [operation contracts](../../../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST10-038 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/book_security/export_requirements.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind export to exact Book scope, recipient, revision, payload policy and current disclosure before release.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BookExportProofStale leaves archive private. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-038-A1

Revoke after staging; no external archive release. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Checkpoint candidate requires complete journal walk

[Review scope](../../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `772fa7c023b94967025648506097fd6be827725e`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Book Security and ledger verifier

**Typed input and preconditions:** BookScope, completed validation report, captured entries, observed head and exact evidence revision; pinned requires complete valid walk..

**Required result:** Export minimal scoped checkpoint candidate; distinguish trusted operator pin, actual archive and activation later.

**Failure/no-effect boundary:** Valid observed partial walk or expected count alone cannot produce checkpoint candidate.

**Acceptance cases (NotRun):**

- B112-05-A: Complete valid synthetic walk produces minimal prefix candidate tied to Book.
- B112-05-B: Hex-looking head and incomplete covered count yields no checkpoint candidate.
