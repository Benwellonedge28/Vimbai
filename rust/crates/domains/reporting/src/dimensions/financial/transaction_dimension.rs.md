<!-- Scoped transaction report dimension; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped transaction report dimension within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Link exact transaction and owner status. Pending or attempted is not Posted.

# Integration

~~~text
Approved transaction evidence
   ↓
Scoped transaction report dimension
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

Carry source operation/journal identity, status and cut using typed versioned fields.

# Testing

**Proposed; NotRun.** A pending USD25 journal remains separate from USD100 posted.
