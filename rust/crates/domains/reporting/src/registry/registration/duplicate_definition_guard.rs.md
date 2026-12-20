<!-- Duplicate definition guard; planned design only, no implementation claimed. -->

# Ownership

This file owns duplicate definition guard within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

An exact replay resolves the original result; changed content under same revision conflicts.

# Integration

~~~text
Scoped registration request
   ↓
Duplicate definition guard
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

Carry scope, request identity and definition edition using typed versioned fields.

# Testing

**Proposed; NotRun.** Changed field in same revision does not overwrite original.
