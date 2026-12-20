<!-- Report presentation formatting; planned design only, no implementation claimed. -->

# Ownership

This file owns report presentation formatting within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Display rounding and locale do not mutate exact source. Do not turn absent input into formatted zero.

# Integration

~~~text
Qualified typed source field
   ↓
Report presentation formatting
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

Carry locale and format editions plus original value ref using typed versioned fields.

# Testing

**Proposed; NotRun.** Switch locale for exact amount; serialized original remains unchanged.
