# verification.rs design contract

**Contract:** TRUST6-053 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/access_evidence/export/verification.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify signed proposal binding and each independently required approval constituent.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EvidenceBundleIncomplete cannot prove quorum. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-053-A1

Remove one required approver and observe no qualified approval. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Use external trust anchor and expected scope

[Review scope](../../../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0d262255810fd610f6d45c9c06b75eef6b8d9ec0`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Receipt verifier

**Typed input and preconditions:** Expected archival scope, immutable policy digest, trusted independently obtained key and encoded original approval; pinned verifies signature, scope, revision and approval binding..

**Required result:** Produce VerifiedApproval tied to exact original archival revision; current authorization is a separately evaluated state.

**Failure/no-effect boundary:** Trusted signature alone not permission to displace active policy; no wider purpose allowed.

**Acceptance cases (NotRun):**

- B112-04-A: Same-scope authentic historical approval verifies and remains historical.
- B112-04-B: Authentic approval for different policy fails expected-scope check before summary use.
