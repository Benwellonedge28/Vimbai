<!-- Calendar-qualified time dimension; planned design only, no implementation claimed. -->

# Ownership

This file owns calendar-qualified time dimension within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Apply interval conventions pinned for the metric, not local host timezone.

# Integration

~~~text
Qualified Calendar period owner
   ↓
Calendar-qualified time dimension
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

Carry period ID, time convention and Calendar revision using typed versioned fields.

# Testing

**Proposed; NotRun.** A half-open end instant belongs to the next period in that policy.
