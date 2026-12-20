<!-- Compare frozen instrument facts and local references; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare frozen instrument facts and local references.

# Does not own

This file does not own Official decisions, financial execution, legal characterization, or external actions.

# Invariants

Mismatch stays unresolved and no action taken

# Integration

~~~text
Qualified source editions and local case proof
   ↓
Compare frozen instrument facts and local references
   ↓
Human review
~~~

# Scalability

Index or page qualified reconciliation by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for reconciliation; replay itself creates no new effect

# Resource safety

Filter reconciliation by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched reconciliation evidence cannot substantiate a qualified result

# Serialization

Typed Book and reconciliation identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Equal values with different instrument identity do not match
