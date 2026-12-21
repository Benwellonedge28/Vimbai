<!-- Report currency bases; planned design only, no implementation claimed. -->

# Ownership

This file owns report currency bases within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Do not merge currencies by symbol; record qualified view conversion separately from original denominations.

# Integration

~~~text
Qualified Common currency data
   ↓
Report currency bases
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

Carry currency ID and optional conversion basis reference using typed versioned fields.

# Testing

**Proposed; NotRun.** Two dollar-symbol currencies remain independent.
