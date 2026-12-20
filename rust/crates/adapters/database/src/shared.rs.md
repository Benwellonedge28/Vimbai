# shared.rs design contract

**Contract:** TRUST6-020 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/shared.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Define backend-neutral scope and codec behavior producing exact typed records; keep unsupported required versions unqualified.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StoredRecordVersionUnsupported cannot be silently normalized. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-020-A1

Equivalent malformed typed fixture fails in same semantic class across two qualified backends. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Keep shared purchase custody separate from membership admission

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `3023366ff91ec887d2e3b67914599c8458152404`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Book-keyed storage; upstream service owns tenant/grant verification

**Typed input and preconditions:** BookScope, ActorId, current membership proof, revision and immutable supplier reference; pinned SharedRecords only filters Book and explicitly relies on caller gate..

**Required result:** Validate current actor and Book binding for protected reads/writes before shared path, and preserve writer identity as event fact not ownership substitution.

**Failure/no-effect boundary:** No support for untrusted Book selector or user-scope fallback. Same vendor ID across Books stays separate.

**Acceptance cases (NotRun):**

- B114-05-A: Eligible member reads scoped shared receipt under current grant.
- B114-05-B: Different Book with same vendor display reference cannot read or change original record.


## Reconciled implementation contract: Shared source evidence

### Ownership

This file owns scoped contract and observable outcome at struct SharedRecords.

### Does not own

This file does not own feature approval, runtime test qualification, permission changes or owner writes.

### Invariants

Require a verified Book membership decision before selecting shared scope; no fallback from unavailable grant to caller row. Pinned source observation: Module distinguishes shared Book records from per-caller records.

### Integration

~~~text
Pinned scoped repository or exact typed owner evidence
   ↓
Shared source evidence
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

**Proposed; NotRun.** SR08 (NotRun): Recovered copy contains former owner and old device epoch Expected: Read only for authorized users; new activation authority required; old epoch cannot write.. Check this module at the exact named source and applicable state; do not treat a static match as a runtime success.
