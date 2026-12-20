# SCHEMA SPECIFICATION

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md), §58. No replacement, code or runtime claim.

## Design boundary

Bind stable field IDs, immutable versions, exact values, constraints and missing/null rules. Explicit migrations preserve old source evidence and preview mapping collisions.

## Acceptance and refusal

Old signed records remain verifiable. Unknown required facts stop publication, never default to zero or a guessed calendar/scale.


## Field presence and exact values survive schema migration

### Ownership

This file owns document-side field identity and admission mapping.

### Does not own

This file does not own monetary policy or transport codec.

### Invariants

Keep absent, explicit null, zero, unrecognized and conflicting source distinct. Migration matches stable field IDs, not same label, preserves prior edition and refuses unknown required fields before activation.

### Integration

~~~text
Admitted schema and original document version
   ↓
Field presence and exact values survive schema migration
   ↓
Documents validation and interchange
~~~

### Scalability

Page schema maps without filling gaps.

### Determinism

Pin source, target and mapping edition.

### Resource safety

Use exact values, no silent rounding.

### Errors

RequiredFieldUnknown, PresenceChanged, AmountInexact.

### Serialization

Field and version IDs, typed presence and exact value/unit.

### Testing

**Proposed; NotRun.** Long decimal 123456789012345678901.550001, absent, null and zero all survive without coercion.
