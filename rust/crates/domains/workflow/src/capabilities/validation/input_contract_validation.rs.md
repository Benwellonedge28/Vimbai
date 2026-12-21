<!-- Exact node input contract; planned design only, no implementation claimed. -->

# Ownership

This file owns validate manual review input types under capability edition.

# Does not own

This file does not own interpreting or running payload as executable.

# Invariants

Only known typed graph inputs pass; unsupported content remains inert.

# Integration

~~~text
Review node schema and scoped input
   ↓
Exact node input contract
   ↓
Graph admission
~~~

# Scalability

Validate bounded structured records.

# Determinism

Pin shape and revision.

# Resource safety

Refuse unsupported input before effect.

# Errors

UnsupportedInputShape, SchemaUnknown.

# Serialization

Record schema edition and safe validation status.

# Testing

**Proposed; NotRun.** Opaque executable field must be refused without dispatch.
