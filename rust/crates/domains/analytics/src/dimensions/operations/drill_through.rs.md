<!-- Current authorization for detail navigation; planned design only, no implementation claimed. -->

# Ownership

This file owns current authorization for detail navigation within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Aggregate visibility is not detail visibility; recheck row-level eligibility before pagination.

# Integration

~~~text
Qualified analytical slice
   ↓
Current authorization for detail navigation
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

Carry slice ref, current scope and page token using typed versioned fields.

# Testing

**Proposed; NotRun.** A revoked detail is withheld although aggregate was previously available.
