<!-- Track evidence refs per named scheduled instalment; planned design only, no implementation claimed. -->

# Ownership

This file owns Track evidence refs per named scheduled instalment.

# Does not own

This file does not own Official decisions, financial execution, legal characterization, or external actions.

# Invariants

Due date is not settlement and counts cannot replace identity

# Integration

~~~text
Qualified instalment terms and independent observations
   ↓
Track evidence refs per named scheduled instalment
   ↓
Obligation timeline
~~~

# Scalability

Index or page qualified instalment reference by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for instalment reference; replay itself creates no new effect

# Resource safety

Filter instalment reference by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched instalment reference evidence cannot substantiate a qualified result

# Serialization

Typed Book and instalment reference identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** One of three qualified results doesn't qualify other two
