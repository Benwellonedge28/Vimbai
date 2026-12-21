<!-- Keep source-qualified priority assessment record; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep source-qualified priority assessment record.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Forecast doesn't confirm defect or authorize work

# Integration

~~~text
Qualified assessment source and cut
   ↓
Keep source-qualified priority assessment record
   ↓
Maintenance review
~~~

# Scalability

Index or page qualified criticality assessment by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for criticality assessment; replay itself creates no new effect

# Resource safety

Filter criticality assessment by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched criticality assessment evidence cannot substantiate a qualified result

# Serialization

Typed Book and criticality assessment identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Stale above-bound observation remains advisory
