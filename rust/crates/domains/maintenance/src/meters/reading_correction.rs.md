<!-- Track admitted successor readings and superseded revisions; planned design only, no implementation claimed. -->

# Ownership

This file owns Track admitted successor readings and superseded revisions.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

A correction does not add a second observed identity

# Integration

~~~text
Scoped correction authorization and original reading
   ↓
Track admitted successor readings and superseded revisions
   ↓
Evidence history
~~~

# Scalability

Index or page qualified reading correction by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for reading correction; replay itself creates no new effect

# Resource safety

Filter reading correction by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched reading correction evidence cannot substantiate a qualified result

# Serialization

Typed Book and reading correction identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Late correction after duplicate uses original ID
