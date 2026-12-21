<!-- Named custom typed dimension; planned design only, no implementation claimed. -->

# Ownership

This file owns named custom typed dimension within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Use namespaced keys and qualified profile, not executable extension values.

# Integration

~~~text
Registered schema and owner scope
   ↓
Named custom typed dimension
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

Carry namespace, schema edition and member identity using typed versioned fields.

# Testing

**Proposed; NotRun.** Equal labels in unrelated extensions never collide.
