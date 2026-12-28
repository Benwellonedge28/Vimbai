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

---

## Reconciled contract: columns.rs — implementation contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## columns.rs — implementation contract

Status: D2 candidate; unclaimed local draft; not frozen.
Source: `rust/crates/adapters/database/src/columns.rs`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `fb56c3218a16ca95da14c46f1cf0ce67fc957ef3`. Full source inspected. Authority: database crate and comprehensive design; proposed interfaces require consumer reconciliation.

### Ownership and observed implementation
Own shared indexed projection and property validation for SQL adapters. `indexed` returns optional book_id/user_id/created_at strings, silently treating wrong types as absent. `unquote` parses JSON; `id_of` requires string but permits empty. `now_seq` uses wall-clock microseconds cast to i64, returning zero before epoch; not a monotonic sequence. `checked_property` accepts nonempty ASCII alphanumeric/underscore names, not schema authorization.
### Proposed interface and algorithm
`project(record: &ValidatedRecord, schema: &RecordSchema) -> Result<IndexedProjection, ProjectionFault>`; `decode_stored(raw: &[u8], expected: &IndexedProjection, schema: &RecordSchema, budget: &DecodeBudget) -> Result<ValidatedRecord, ProjectionFault>`; `resolve_property(schema: &RecordSchema, requested: &str, access: &VerifiedAccess) -> Result<QueryableProperty, ProjectionFault>`. Proposed opaque property token maps to trusted backend expression; values parameterized. Validate ownership variant Personal/Book/Platform, required IDs and canonical encoding; reject missing or conflicting protected fields. Derive indexes exclusively from validated record, compare on read, quarantine mismatch rather than repair silently. Strict JSON object, duplicate rejection and bounded decode. Allocate durable per-scope sequence in same transaction as mutation using checked increment or backend equivalent; wall time separate metadata, never ordering authority. Sequence exhaustion returns typed error; restore maintains watermark or advances fenced generation. Stable pagination key includes generation, sequence and record ID; cross-scope cursor rejected. Do not infer global order across disconnected replicas.
### Integration and resilience
Depends on canonical record schema, Graph transaction contract, verified authorization and trusted clock. Consumed by SQLite/PostgreSQL (full call-site audit pending). Schema registry owns allowed fields and visibility; this module only resolves them. Errors InvalidRecord, CorruptRecord, ScopeMismatch, ForbiddenProperty, SequenceExhausted, BudgetExceeded; public errors sanitized, protected audit references record digest. Migration scans indexed/payload discrepancies, preserves original evidence, requires explicit reconciliation before enabling writes. Safe Rust; no fixed record-count ceiling; configured decoding and scan budgets with resumable checkpoints.
### Acceptance criteria
1. Wrong-type scope field is rejected, not absent.
2. Empty ID rejected.
3. Indexed scope mismatch quarantines record.
4. Duplicate JSON keys reject.
5. Syntactically valid but unregistered property rejects.
6. Restricted property cannot be queried without authorization.
7. Concurrent committed writes receive distinct sequence keys.
8. Clock rollback does not regress sequence.
9. Restore cannot reuse committed sequence identity.
10. SQLite and PostgreSQL project identical canonical records.

### Freeze gate
Resolve actual callers, canonical types, nested instructions and backend conformance; execute acceptance tests and approve exact digest before D4/D5.
