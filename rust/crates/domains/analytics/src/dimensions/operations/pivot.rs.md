<!-- Sparse analytical matrix pivot; planned design only, no implementation claimed. -->

# Ownership

This file owns sparse analytical matrix pivot within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Preserve original value/presence for each coordinate after permutation.

# Integration

~~~text
Qualified typed cells
   ↓
Sparse analytical matrix pivot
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

Carry ordered axis IDs, typed cells and schema edition using typed versioned fields.

# Testing

**Proposed; NotRun.** Transposing sparse matrix preserves missing and explicit zero distinctly.
