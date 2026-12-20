<!-- Track negative inspection independently of completion; planned design only, no implementation claimed. -->

# Ownership

This file owns Track negative inspection independently of completion.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Failure must not be reclassified as release from other status

# Integration

~~~text
Scoped negative inspection evidence
   ↓
Track negative inspection independently of completion
   ↓
Work status projection
~~~

# Scalability

Index or page qualified failed inspection by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for failed inspection; replay itself creates no new effect

# Resource safety

Filter failed inspection by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched failed inspection evidence cannot substantiate a qualified result

# Serialization

Typed Book and failed inspection identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Closed order plus failed inspection not released
