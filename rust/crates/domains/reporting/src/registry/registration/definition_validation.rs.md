<!-- Definition validation before registration; planned design only, no implementation claimed. -->

# Ownership

This file owns definition validation before registration within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Require known versions and unique section references before advancing registry head.

# Integration

~~~text
Typed report definition candidate
   ↓
Definition validation before registration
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

Carry schema revision and scoped diagnostic keys using typed versioned fields.

# Testing

**Proposed; NotRun.** An invalid section ref rejects a definition without changing current head.
