<!-- Book-scoped branch dimension; planned design only, no implementation claimed. -->

# Ownership

This file owns book-scoped branch dimension within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

An equal branch display name does not qualify a branch from another Book.

# Integration

~~~text
Approved branch relations
   ↓
Book-scoped branch dimension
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

Carry scoped branch ID and owner edition using typed versioned fields.

# Testing

**Proposed; NotRun.** Same branch label in Books A and B yields separate groups.
