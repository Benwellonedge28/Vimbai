# disclosure.rs design contract

**Contract:** TRUST6-052 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/access_evidence/export/disclosure.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Build only reader-authorized minimum summary of qualified bundle; omit private evidence.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EvidenceDisclosureUnqualified yields no private projection. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-052-A1

Authorized and unauthorized readers receive differing projections without any private leak. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Disclose narrow verified evidence to intended audience

[Review scope](../../../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `6adbaf8c7f8be86007d5a45d56ed5f2f53ad135f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Security disclosure and authorized export host

**Typed input and preconditions:** VerifiedApproval, current recipient authority and disclosure revision; pinned summary omits people, roles, network policy and signed payload..

**Required result:** Return minimum typed summary with original revision and proposal digest; no signed bytes included on summary path.

**Failure/no-effect boundary:** Authorized receipt verification alone does not authorize summary delivery or increase disclosure scope.

**Acceptance cases (NotRun):**

- B112-01-A: Eligible reviewer sees named revision and quorum without signed document or network policy.
- B112-01-B: Wrong audience obtains neither full bundle nor protected summary.
