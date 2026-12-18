# evidence_bundle.rs design contract

**Contract:** TRUST12-005 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Assemble exact historical approval and original receipt under scoped version, then verify and separately authorize.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EvidenceBundleIncomplete without match. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST12-005-A1

Unrelated receipt in same Book cannot qualify assembled proof. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Bound and scope exact archived evidence before export

[Review scope](../../../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `437c8241c3678414b5df4a563716b3de153d2ad1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Security archive; host applies permission

**Typed input and preconditions:** BookScope, PolicyId, ArchiveId, active context, byte budget; pinned rejects oversized JSON and checks scoped archive/receipt..

**Required result:** Assemble immutable archived revision and original receipt only after host disclosure check; track intent separately from bytes.

**Failure/no-effect boundary:** No fallback to latest policy, re-signing, or trust guessed from parsed shape.

**Acceptance cases (NotRun):**

- B112-02-A: Exact eligible archive returns original archived receipt at same revision.
- B112-02-B: Missing receipt or over-budget input yields no bundle result.
