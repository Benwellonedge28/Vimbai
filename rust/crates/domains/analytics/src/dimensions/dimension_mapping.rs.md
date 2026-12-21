<!-- Explicit source-to-dimension map; planned design only, no implementation claimed. -->

# Ownership

This file owns explicit source-to-dimension map within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Missing target remains unresolved; default labels do not fill missing mappings.

# Integration

~~~text
Qualified scoped join plan
   ↓
Explicit source-to-dimension map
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

Carry stable source, target, mapping ref using typed versioned fields.

# Testing

**Proposed; NotRun.** Missing crosswalk never defaults to first match.
