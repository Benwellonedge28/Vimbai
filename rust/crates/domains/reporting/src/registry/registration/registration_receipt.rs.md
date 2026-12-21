<!-- Scoped definition registration receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped definition registration receipt within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Evidence binds the exact stored definition version, not issued or published artifacts.

# Integration

~~~text
Committed registry operation
   ↓
Scoped definition registration receipt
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

Carry operation ID, definition revision and registration result using typed versioned fields.

# Testing

**Proposed; NotRun.** Lost response resolves the same saved definition reference.
