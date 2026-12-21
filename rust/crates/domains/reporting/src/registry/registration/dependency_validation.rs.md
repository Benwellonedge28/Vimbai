<!-- Typed registration dependency validation; planned design only, no implementation claimed. -->

# Ownership

This file owns typed registration dependency validation within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Resolve all required typed dependencies at their exact versions or keep the definition blocked.

# Integration

~~~text
Qualified source catalogue
   ↓
Typed registration dependency validation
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

Carry ordered dependency IDs and revisions using typed versioned fields.

# Testing

**Proposed; NotRun.** A missing required source leaves the definition unresolved.
