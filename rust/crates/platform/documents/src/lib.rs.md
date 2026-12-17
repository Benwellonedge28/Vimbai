# lib.rs design contract

**Contract:** TRUST7-123 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose document lifecycle separately from Book associations and ledger effects.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DocumentCapabilityUnsupported cannot masquerade as document acceptance. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-123-A1

Upload receipt provides document evidence only, never posting proof. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Keep scoped document identity distinct from capture

[Review scope](../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f206f21c7c1ba88ebf9716aac4c14ecf14896609`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Documents owns artifact identity

**Typed input and preconditions:** DocumentId, immutable bytes reference, BookScope, EntityRef and authorization; pinned façade delegates scoped store..

**Required result:** Capture references only independently validated artifact custody and authorized attachment ownership.

**Failure/no-effect boundary:** No attachment or existence disclosure across Book; transport does not create ledger effect.

**Acceptance cases (NotRun):**

- B112-07-A: B1 reviewer resolves scoped artifact and original identity.
- B112-07-B: B2 cannot access B1 document by its ID.
