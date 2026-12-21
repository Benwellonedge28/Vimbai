<!-- Typed report format input; planned design only, no implementation claimed. -->

# Ownership

This file owns typed report format input within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Amount, date, presentation text and unresolved type remain distinct.

# Integration

~~~text
Approved schema field definitions
   ↓
Typed report format input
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

Carry versioned tagged field types and exact representation using typed versioned fields.

# Testing

**Proposed; NotRun.** Currency-looking text cannot enter numerical results as an amount.
