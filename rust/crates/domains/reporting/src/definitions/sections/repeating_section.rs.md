<!-- Repeated section pagination; planned design only, no implementation claimed. -->

# Ownership

This file owns repeated section pagination within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Bind repetition and continuation to the immutable source cut; repeated pages cannot duplicate rows.

# Integration

~~~text
Qualified ordered source rows
   ↓
Repeated section pagination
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

Carry stable row IDs, cut and continuation using typed versioned fields.

# Testing

**Proposed; NotRun.** Fetching next page at a boundary emits each eligible child once.
