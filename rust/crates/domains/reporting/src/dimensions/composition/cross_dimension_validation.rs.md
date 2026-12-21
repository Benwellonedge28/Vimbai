<!-- Comparable grouping dimensions; planned design only, no implementation claimed. -->

# Ownership

This file owns comparable grouping dimensions within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Align scopes, units and effective dates before composition. Never implicitly convert across currency groups.

# Integration

~~~text
Qualified grouping request and source cuts
   ↓
Comparable grouping dimensions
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

Carry ordered dimensions, scope and comparable cut vector using typed versioned fields.

# Testing

**Proposed; NotRun.** A cross-currency grouping without compatible basis refuses aggregate.
