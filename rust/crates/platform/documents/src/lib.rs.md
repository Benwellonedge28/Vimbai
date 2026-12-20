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


## Reconciled implementation contract: Documents crate export and receipt boundary

### Ownership

This file owns Preserve the public documents module while separating an edition or attachment reference from any owner effect.

### Does not own

This file does not own Uploading bytes, issuing invoices, ledger posting, or controlling recipient rights.

### Invariants

The checked root exports documents. Proposed: a document receipt identifies only the exact document edition and evidence class; it is never a posting receipt or proof of acceptance by an external recipient.

### Integration

~~~text
Immutable document edition and existing evidence class
   ↓
Documents crate export and receipt boundary
   ↓
Internal document metadata reader
~~~

### Scalability

Load only bounded scoped references and mark coverage incomplete instead of trimming silently.

### Determinism

An updated edition does not replace the selected historical edition; pin stable scoped document ID plus edition.

### Resource safety

Limit metadata materialization; do not read the content payload just to emit a reference.

### Errors

Return missing edition, invalid evidence class or owner status unknown without inferring a downstream result.

### Serialization

Preserve public module name, stable edition ID and distinct typed receipt categories.

### Testing

**Proposed; NotRun.** Present one synthetic document receipt but no durable journal receipt; only the document reference qualifies. Change the edition and verify the old receipt cannot qualify the new one.
