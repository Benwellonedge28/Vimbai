<!-- Exact account grouping; planned design only, no implementation claimed. -->

# Ownership

This file owns exact account grouping within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Use chart and stable account identity at the selected scope and edition.

# Integration

~~~text
Qualified chart evidence
   ↓
Exact account grouping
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

Carry chart, account and reference revision using typed versioned fields.

# Testing

**Proposed; NotRun.** Archived account remains in an eligible old cut but not inferred in current scope.
