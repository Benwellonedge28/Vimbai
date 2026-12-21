<!-- Exact report section reference; planned design only, no implementation claimed. -->

# Ownership

This file owns exact report section reference within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Resolve compatible section revisions by stable identifier, never updated display label.

# Integration

~~~text
Scoped render plan
   ↓
Exact report section reference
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

Carry scoped section and definition edition using typed versioned fields.

# Testing

**Proposed; NotRun.** Renaming a section does not break lookup at the original cutoff.
