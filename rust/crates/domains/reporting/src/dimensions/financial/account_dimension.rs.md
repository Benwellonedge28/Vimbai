<!-- Scoped account reporting dimension; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped account reporting dimension within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Group by stable chart/account at selected cut, never current display label.

# Integration

~~~text
Qualified chart snapshot
   ↓
Scoped account reporting dimension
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

Carry chart revision, stable account identity and cutoff using typed versioned fields.

# Testing

**Proposed; NotRun.** Identical account names in one scope retain separate groups.
