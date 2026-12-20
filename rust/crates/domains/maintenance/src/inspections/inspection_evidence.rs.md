<!-- Persist offline draft evidence while keeping qualification pending; planned design only, no implementation claimed. -->

# Ownership

This file owns Persist offline draft evidence while keeping qualification pending.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Reconnection cannot qualify without current permission

# Integration

~~~text
Offline draft and trusted authority facts
   ↓
Persist offline draft evidence while keeping qualification pending
   ↓
Inspection read and replay
~~~

# Scalability

Index or page qualified inspection evidence by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for inspection evidence; replay itself creates no new effect

# Resource safety

Filter inspection evidence by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched inspection evidence evidence cannot substantiate a qualified result

# Serialization

Typed Book and inspection evidence identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Draft survives reconnect without release
