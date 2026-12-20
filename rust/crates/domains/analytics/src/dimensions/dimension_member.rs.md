<!-- Exact dimension member identity; planned design only, no implementation claimed. -->

# Ownership

This file owns exact dimension member identity within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Membership identity binds native scoped source key and as-of definition.

# Integration

~~~text
Qualified source row
   ↓
Exact dimension member identity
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

Carry member ID, scope and source revision using typed versioned fields.

# Testing

**Proposed; NotRun.** Equal names for two source keys preserve two members.
