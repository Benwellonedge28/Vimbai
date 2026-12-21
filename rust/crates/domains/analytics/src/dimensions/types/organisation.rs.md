<!-- Organization dimension stability; planned design only, no implementation claimed. -->

# Ownership

This file owns organization dimension stability within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Resolve stable member IDs and effective intervals under frozen hierarchy.

# Integration

~~~text
Qualified organization directory
   ↓
Organization dimension stability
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

Carry organization identity, membership cut and hierarchy edition using typed versioned fields.

# Testing

**Proposed; NotRun.** Later reorganization cannot change already issued data.
