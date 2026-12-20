<!-- Currency-safe grouping; planned design only, no implementation claimed. -->

# Ownership

This file owns currency-safe grouping within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Do not merge different denominations or assume exchange from display symbols.

# Integration

~~~text
Qualified Common semantics
   ↓
Currency-safe grouping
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

Carry currency, reference version and scope using typed versioned fields.

# Testing

**Proposed; NotRun.** Unsupported currency unit yields unavailable grouping, never equivalence.
