<!-- Attach observed assessed duty evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Attach observed assessed duty evidence.

# Does not own

This file does not own Official decisions, financial execution, legal characterization, or external actions.

# Invariants

An estimate or applicant input is not qualified duty fact

# Integration

~~~text
Scoped independent assessment ref
   ↓
Attach observed assessed duty evidence
   ↓
Costing candidate builder
~~~

# Scalability

Index or page qualified duty reference by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for duty reference; replay itself creates no new effect

# Resource safety

Filter duty reference by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched duty reference evidence cannot substantiate a qualified result

# Serialization

Typed Book and duty reference identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Wrong issuer even with matching exact value remains unresolved
