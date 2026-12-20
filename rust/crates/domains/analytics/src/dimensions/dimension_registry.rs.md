<!-- Scoped dimension registry evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped dimension registry evidence within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

A different owner cannot use an existing scoped ID to overwrite its current edition.

# Integration

~~~text
Qualified owner revision
   ↓
Scoped dimension registry evidence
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

Carry registry receipt and definition revision using typed versioned fields.

# Testing

**Proposed; NotRun.** Same identity from another owner is conflict.
