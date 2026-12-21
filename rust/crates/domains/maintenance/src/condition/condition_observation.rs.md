<!-- Capture scoped factual observations as immutable editions; planned design only, no implementation claimed. -->

# Ownership

This file owns Capture scoped factual observations as immutable editions.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Duplicate identity doesn't create another observation

# Integration

~~~text
Qualified observation source
   ↓
Capture scoped factual observations as immutable editions
   ↓
Record review
~~~

# Scalability

Index or page qualified condition observation by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for condition observation; replay itself creates no new effect

# Resource safety

Filter condition observation by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched condition observation evidence cannot substantiate a qualified result

# Serialization

Typed Book and condition observation identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Duplicate then late correction retains one identity with two editions
