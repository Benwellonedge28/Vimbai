<!-- Track observed service window classifications; planned design only, no implementation claimed. -->

# Ownership

This file owns Track observed service window classifications.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Do not count overlapping evidence twice or treat unknown as available

# Integration

~~~text
Qualified window observation and precedence policy
   ↓
Track observed service window classifications
   ↓
Availability reports
~~~

# Scalability

Index or page qualified service impact by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for service impact; replay itself creates no new effect

# Resource safety

Filter service impact by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched service impact evidence cannot substantiate a qualified result

# Serialization

Typed Book and service impact identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** 3 full,1 planned,2 unplanned,3 restricted,1 unknown
