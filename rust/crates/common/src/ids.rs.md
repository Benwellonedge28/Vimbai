# Service response identity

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
