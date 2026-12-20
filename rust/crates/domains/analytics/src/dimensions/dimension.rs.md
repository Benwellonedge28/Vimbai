<!-- Stable analytical dimension identity; planned design only, no implementation claimed. -->

# Ownership

This file owns stable analytical dimension identity within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Dimension key remains independent of mutable display label.

# Integration

~~~text
Approved source dataset
   ↓
Stable analytical dimension identity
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

Carry scope, dimension ID and edition using typed versioned fields.

# Testing

**Proposed; NotRun.** Renamed dimension still resolves through historical ID.
