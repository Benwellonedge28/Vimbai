<!-- Report section schema; planned design only, no implementation claimed. -->

# Ownership

This file owns report section schema within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Pin field ownership and supported nested sections to the versioned section definition.

# Integration

~~~text
Approved report definition
   ↓
Report section schema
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

Carry section ID, edition and field refs using typed versioned fields.

# Testing

**Proposed; NotRun.** An unqualified child section cannot be attached to a valid parent.
