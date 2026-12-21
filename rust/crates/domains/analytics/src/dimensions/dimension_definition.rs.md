<!-- Analytical dimension definition; planned design only, no implementation claimed. -->

# Ownership

This file owns analytical dimension definition within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Explicit coverage and member types are prerequisites to qualification.

# Integration

~~~text
Approved schema declaration
   ↓
Analytical dimension definition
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

Carry definition edition, member type and coverage rule using typed versioned fields.

# Testing

**Proposed; NotRun.** Missing required member type blocks use.
