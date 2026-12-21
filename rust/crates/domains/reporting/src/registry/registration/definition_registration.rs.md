<!-- Definition registration; planned design only, no implementation claimed. -->

# Ownership

This file owns definition registration within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Admit one immutable definition revision under its scoped identity.

# Integration

~~~text
Approved descriptor
   ↓
Definition registration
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

Carry namespace, revision and immutable definition reference using typed versioned fields.

# Testing

**Proposed; NotRun.** An exact duplicate resolves the original registry result.
