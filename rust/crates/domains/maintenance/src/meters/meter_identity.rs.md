<!-- Keep exact meter identity across amendments; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep exact meter identity across amendments.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Same label cannot qualify another meter to cohort

# Integration

~~~text
Qualified asset and meter owner refs
   ↓
Keep exact meter identity across amendments
   ↓
Exposure linkage
~~~

# Scalability

Index or page qualified meter identity by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for meter identity; replay itself creates no new effect

# Resource safety

Filter meter identity by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched meter identity evidence cannot substantiate a qualified result

# Serialization

Typed Book and meter identity identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Same display identifier from wrong asset rejected
