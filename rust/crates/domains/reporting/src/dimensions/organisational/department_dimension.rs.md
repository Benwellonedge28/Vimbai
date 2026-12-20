<!-- Effective department report grouping; planned design only, no implementation claimed. -->

# Ownership

This file owns effective department report grouping within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Resolve department by stable identity and effective tree at report cutoff, not current name.

# Integration

~~~text
Qualified historical organization tree
   ↓
Effective department report grouping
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

Carry department ID, effective cut and tree version using typed versioned fields.

# Testing

**Proposed; NotRun.** A later department rename does not change historical grouping.
