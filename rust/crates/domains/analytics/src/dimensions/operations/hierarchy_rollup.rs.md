<!-- Qualified hierarchy rollup; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified hierarchy rollup within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Each eligible member counts once per authorized rollup basis and incompatible units never merge.

# Integration

~~~text
Approved scope, edges and metric cells
   ↓
Qualified hierarchy rollup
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

Carry hierarchy cut, metric revision and currency/unit basis using typed versioned fields.

# Testing

**Proposed; NotRun.** Overlapping paths cannot double-sum a qualified member.
