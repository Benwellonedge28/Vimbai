<!-- One-axis analytical slice; planned design only, no implementation claimed. -->

# Ownership

This file owns one-axis analytical slice within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Apply a typed dimension member; omitted filter differs from explicit null member.

# Integration

~~~text
Authorized analytical request
   ↓
One-axis analytical slice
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

Carry dimension ID and optional tagged member filter using typed versioned fields.

# Testing

**Proposed; NotRun.** No filter returns eligible members whereas explicit null selects only qualified null group.
