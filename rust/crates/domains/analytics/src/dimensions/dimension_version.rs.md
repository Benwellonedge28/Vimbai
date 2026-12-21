<!-- Immutable dimension revision history; planned design only, no implementation claimed. -->

# Ownership

This file owns immutable dimension revision history within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Pin predecessor; publish new dimension edition instead of changing past result.

# Integration

~~~text
Qualified scoped change
   ↓
Immutable dimension revision history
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

Carry version, predecessor, and knowledge cutoff using typed versioned fields.

# Testing

**Proposed; NotRun.** Late dimension correction leaves issued results reproducible.
