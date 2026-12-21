<!-- Report field owner binding; planned design only, no implementation claimed. -->

# Ownership

This file owns report field owner binding within the owning projection.

# Does not own

This file does not own granting rights, source mutations, financial posting or external issuance.

# Invariants

Use designated source field at frozen cutoff; equal observed values cannot qualify the wrong owner.

# Integration

~~~text
Scoped source evidence
   ↓
Report field owner binding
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

Carry source field ref, owner revision and cut using typed versioned fields.

# Testing

**Proposed; NotRun.** Equal amount from wrong source still blocks binding.
