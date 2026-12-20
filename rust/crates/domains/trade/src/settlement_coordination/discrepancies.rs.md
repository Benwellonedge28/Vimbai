<!-- Record variance between independently owned settlement facts; planned design only, no implementation claimed. -->

# Ownership

This file owns Record variance between independently owned settlement facts.

# Does not own

This file does not own Official decisions, financial execution, legal characterization, or external actions.

# Invariants

Equal totals not enough if external identities differ

# Integration

~~~text
External observations and scoped obligation
   ↓
Record variance between independently owned settlement facts
   ↓
Review queue
~~~

# Scalability

Index or page qualified discrepancies by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for discrepancies; replay itself creates no new effect

# Resource safety

Filter discrepancies by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched discrepancies evidence cannot substantiate a qualified result

# Serialization

Typed Book and discrepancies identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Matching amounts with foreign buyer scope remain unresolved
