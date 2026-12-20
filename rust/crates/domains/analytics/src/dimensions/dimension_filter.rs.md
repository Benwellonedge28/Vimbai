<!-- Scoped typed dimension filtering; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped typed dimension filtering within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Evaluate only qualified visible member values; cannot widen view to foreign rows.

# Integration

~~~text
Authorized query and immutable dimension cut
   ↓
Scoped typed dimension filtering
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

Carry predicate edition and typed operands using typed versioned fields.

# Testing

**Proposed; NotRun.** Foreign member cannot affect emitted aggregate count.
