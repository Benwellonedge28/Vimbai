# columns.rs design contract

**Contract:** TRUST6-005 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/columns.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind schema edition, nullability and explicit exact column mappings; reject narrowing or silent defaults.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ColumnRepresentationUnsupported blocks mutation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-005-A1

Integers above 2^53 and exact decimal scale round-trip or explicitly refuse. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Verify indexed identity as well as restored fields

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `fb56c3218a16ca95da14c46f1cf0ce67fc957ef3`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Store owns indexed columns and Book scope invariants.

**Typed input and preconditions:** RecordKind, stable RecordId, historical BookId/UserId, raw property blob, index decoder revision, readback scope..

**Required result:** Cross-check decoded properties and typed scope columns both in full readback and indexed owner-scoped lookups; historical actor is never rebound to importer.

**Failure/no-effect boundary:** Conflicting Book or owner in record and index blocks readiness even if property digest matches. Do not infer a default owner.

**Acceptance cases (NotRun):**

- B105-07-A: Bytes match but target index says Book B instead of Book A: refuse cutover.
- B105-07-B: Two Books reuse the same business reference; scope-qualified reads still resolve each correct stable identity.


## Reconciled implementation contract: Columns source evidence

### Ownership

This file owns scoped contract and observable outcome at fn indexed.

### Does not own

This file does not own feature approval, runtime test qualification, permission changes or owner writes.

### Invariants

Prove migration equality for indexed fields and JSON body; repair or block on any scope mismatch. Pinned source observation: Book, caller, kind and ID are indexed dimensions.

### Integration

~~~text
Pinned scoped repository or exact typed owner evidence
   ↓
Columns source evidence
   ↓
Caller or reviewer of the scoped result
~~~

### Scalability

No semantic limit is imposed on the number of valid operations or size of recoverable history by this design. Existing limits remain visible compatibility behavior; meter in-flight attempts and recovery reads explicitly and report a capacity or incomplete outcome.

### Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

### Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

### Errors

Keep stable retry identity; return a typed conflict on divergent input and Unknown on incomplete evidence.

### Serialization

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence. Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

### Testing

**Proposed; NotRun.** SR06 (NotRun): Migrate identical total but missing record, changed precision or unknown schema Expected: Block activation until scoped ID and exact-value coverage agrees.. Check this module at the exact named source and applicable state; do not treat a static match as a runtime success.
