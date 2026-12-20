<!-- Book aggregation dimension; planned design only, no implementation claimed. -->

# Ownership

This file owns book aggregation dimension within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

A grouping key confers no actor access or commercial entitlement.

# Integration

~~~text
Qualified Books scope references
   ↓
Book aggregation dimension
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

Carry scoped tenant/Book ID and cutoff using typed versioned fields.

# Testing

**Proposed; NotRun.** Same-named foreign Book stays outside the authorized slice.
