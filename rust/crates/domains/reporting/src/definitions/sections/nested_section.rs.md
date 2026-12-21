<!-- Nested section graph; planned design only, no implementation claimed. -->

# Ownership

This file owns nested section graph within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Reject unsupported cycles before materializing descendants; inherited visibility never bypasses scope.

# Integration

~~~text
Scoped definition and child relationships
   ↓
Nested section graph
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

Carry parent and ordered child refs using typed versioned fields.

# Testing

**Proposed; NotRun.** Self-referential definition fails before rendering.
