<!-- Stable report field declaration; planned design only, no implementation claimed. -->

# Ownership

This file owns stable report field declaration within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Preserve stable field identity, requiredness and nullability independently from label.

# Integration

~~~text
Approved definition edition
   ↓
Stable report field declaration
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

Carry field ID, schema edition and presence rule using typed versioned fields.

# Testing

**Proposed; NotRun.** Missing required amount must not render as a zero.
