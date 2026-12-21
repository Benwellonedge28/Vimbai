<!-- Scoped hierarchy drilldown; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped hierarchy drilldown within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Expand exactly one approved grain under original cut and current reader scope.

# Integration

~~~text
Qualified aggregate cell and hierarchy
   ↓
Scoped hierarchy drilldown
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

Carry source cell, target grain and continuation using typed versioned fields.

# Testing

**Proposed; NotRun.** Revoked child content is not revealed while traversing parent.
