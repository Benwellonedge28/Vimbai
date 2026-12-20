<!-- Store independently reported impact observations; planned design only, no implementation claimed. -->

# Ownership

This file owns Store independently reported impact observations.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Forecast does not create confirmed downtime

# Integration

~~~text
Qualified owner observations
   ↓
Store independently reported impact observations
   ↓
Advisory planning view
~~~

# Scalability

Index or page qualified operational impact by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for operational impact; replay itself creates no new effect

# Resource safety

Filter operational impact by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched operational impact evidence cannot substantiate a qualified result

# Serialization

Typed Book and operational impact identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** One historical forecast and no accepted observation remain advisory
