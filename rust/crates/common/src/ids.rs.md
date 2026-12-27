# Service response identity

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`service_id` is the short way to a new version 4 UUID. The digits are random numbers of the operating system. An identifier that is already stored is not touched.

| Rule | Where it is tested |
| --- | --- |
| It has five parts and says version 4 | `the_identifier_keeps_the_five_part_shape_and_a_version_four_marker` |

Pinned source: [rust/crates/common/src/ids.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/ids.rs). Git blob `15163aa4bfbf170f18c5845733a2be5b1c3f4512`.

**Observed at the pin.** service_id supplies an identifier deliberately minted outside pure arithmetic when a service requires one.

**Implementation and preservation contract.** Preserve public format. Identifier generation is not a durable idempotency reservation, identity permission or a substitute for original replay ID.

**Acceptance and floor.** Check shape and explicit preservation when callers replay original ID; tests use no real user values.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Scoped record key versus correlation label

### Ownership

This file owns typed namespace comparison and replay identity representation.

### Does not own

This file does not own authorization, trust decisions or treating opaque labels as credentials.

### Invariants

Keep legacy generated labels for compatibility. Qualified record and operation keys explicitly carry namespace and owner scope; matching text from another scope is not equality. Do not mint a new replay identity from a fresh label or wall clock. A sequence presented as monotonic reports exhaustion rather than wrapping into old identity.

### Integration

~~~text
Declared namespace, owner and existing identifier
   ↓
Scoped record key versus correlation label
   ↓
Store and interoperability consumers
~~~

### Scalability

Bound parsing work but not supported numbers of legitimate records; support safe sequence rollover via new declared generation.

### Determinism

Reruns compare the same scope/namespace/generation tuple independent of when the label was issued.

### Resource safety

Avoid sensitive inputs in external labels and do not rely on ID shape for any authorization.

### Errors

NamespaceMismatch, SequenceExhausted, ScopeUnknown.

### Serialization

Typed record/operation ID, namespace and scope, opaque label and optional generation.

### Testing

**Proposed; NotRun.** Two Books with equal text remain different scoped IDs; after sequence exhaustion a new approved generation is needed instead of returning an old key.

---

## Reconciled contract: src/ids.rs — implementation contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## src/ids.rs — implementation contract

Status: D2 candidate; unclaimed local design, not frozen.
Source: `rust/crates/common/src/ids.rs`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `15163aa4bfbf170f18c5845733a2be5b1c3f4512`. Complete source inspected. Proposed interfaces below are not existing APIs.

### Authority and observed behavior
service_id combines wall-clock nanoseconds with process-local AtomicU64 counter and overwrites version/variant digits. Shape test alone proves neither randomness nor uniqueness across processes, devices, restart or rollback. Own identifier representation and generation interface, not membership or authorization.

### Proposed contract
RecordId opaque validated UUID; ScopedRecordKey {deployment, book, kind, id}; IdGenerator::generate(&mut self) -> Result<RecordId, IdError>; injected entropy provider returns fallible bytes. Generate 16 independent cryptographically random bytes, set version nibble to 4 and variant bits to 10, preserve remaining 122 random bits. Parse canonical UUID and support legacy identifiers through explicit versioned import mapping. Never rewrite existing references silently. Production provider uses OS entropy through reviewed portable dependency; deterministic test provider cannot be enabled by production request. No time-based fallback. Generation is not uniqueness proof: repository enforces unique scoped key atomically; collision retries bounded by deployment work budget, then typed error. Client-supplied IDs are validated and checked against scope, operation and idempotency contract. Deterministic calculations accept caller-provided operation identity or omit identity until persistence.

### Security and resilience
No central allocation dependency. Offline devices mint independently; sync detects collisions and quarantines conflicting records rather than overwriting. Authentication tokens and recovery codes use separate security-owned generators, never RecordId. Preserve old identifiers and reference mappings during restore; enforce deployment epoch and scoped uniqueness. Avoid logging sensitive correlation identifiers outside authorized diagnostics. Safe Rust; no fixed business record ceiling. D4 requires actual consumers, schema and sync reconciliation.

### Acceptance criteria
1. Generated bytes have correct version and variant.
2. Entropy failure returns error without fallback.
3. Injected duplicate cannot overwrite committed record.
4. Retry budget exhaustion terminates with typed error.
5. Clock rollback does not influence generation.
6. Restart and independent device tests preserve scoped uniqueness enforcement.
7. Legacy identifiers round-trip through migration mapping.
8. Cross-Book lookup cannot resolve unauthorized records.
9. Deterministic replay does not generate fresh IDs implicitly.
10. Authentication APIs reject RecordId as credential type.
