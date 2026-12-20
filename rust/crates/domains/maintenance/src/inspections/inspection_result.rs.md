<!-- Show existing inspection findings and scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Show existing inspection findings and scope.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Work order closure not equivalent to positive inspection

# Integration

~~~text
Competent observation outcome
   ↓
Show existing inspection findings and scope
   ↓
Review projection
~~~

# Scalability

Index or page qualified inspection result by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for inspection result; replay itself creates no new effect

# Resource safety

Filter inspection result by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched inspection result evidence cannot substantiate a qualified result

# Serialization

Typed Book and inspection result identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Closed work order and failed inspection displays blocked
