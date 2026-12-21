<!-- Project grouping with explicit unknown; planned design only, no implementation claimed. -->

# Ownership

This file owns project grouping with explicit unknown within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Unlinked rows stay Unassigned; do not infer project from similar metadata.

# Integration

~~~text
Qualified project owner view
   ↓
Project grouping with explicit unknown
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

Carry project ref and mapping revision or typed unassigned using typed versioned fields.

# Testing

**Proposed; NotRun.** Without mapped scoped project, a row remains unassigned.
