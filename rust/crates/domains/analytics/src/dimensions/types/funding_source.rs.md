<!-- Funds grouping restricts inference; planned design only, no implementation claimed. -->

# Ownership

This file owns funds grouping restricts inference within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Unrestricted, restricted and unresolved remain distinct; unassigned evidence cannot be unrestricted by default.

# Integration

~~~text
Qualified fund allocation evidence
   ↓
Funds grouping restricts inference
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

Carry fund ID, restriction state and cut using typed versioned fields.

# Testing

**Proposed; NotRun.** Unmapped contribution stays unresolved.
