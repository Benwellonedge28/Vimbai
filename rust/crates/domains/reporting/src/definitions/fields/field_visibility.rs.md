<!-- Field disclosure projection; planned design only, no implementation claimed. -->

# Ownership

This file owns field disclosure projection within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Display and exported metadata obey current field-level release. Original authoritative data remains unchanged.

# Integration

~~~text
Current scoped permission and report edition
   ↓
Field disclosure projection
   ↓
scoped analytical and reporting readers
~~~

# Scalability

Traverse eligible references with configuration-bounded pagination rather than a semantic cardinality ceiling.

# Determinism

Pin cutoff, exact versions and stable identities; report partial execution explicitly.

# Resource safety

Use Safe Rust; do not expose protected source data, mutate owners or trigger external effects.

# Errors

SourceUnavailable, IncompatibleVersion and ScopeDenied stay distinct and do not qualify a result.

# Serialization

Carry field policy edition and release outcome using typed versioned fields.

# Testing

**Proposed; NotRun.** Revoked field appears neither in export metadata nor content.
