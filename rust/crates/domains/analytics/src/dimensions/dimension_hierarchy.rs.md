<!-- Qualified hierarchy graph; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified hierarchy graph within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Reject cycles and competing unauthorized rollup routes; keep previous eligible graph.

# Integration

~~~text
Approved effective parent/child relationships
   ↓
Qualified hierarchy graph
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

Carry edge refs and hierarchy edition using typed versioned fields.

# Testing

**Proposed; NotRun.** Cyclic two-node candidate leaves prior graph usable.
