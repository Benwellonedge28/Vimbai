<!-- Validate classification policy and source freshness metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns Validate classification policy and source freshness metadata.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Invalid input cannot transform forecast into an observation

# Integration

~~~text
Qualified classification and policy refs
   ↓
Validate classification policy and source freshness metadata
   ↓
Configuration review
~~~

# Scalability

Index or page qualified validation by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for validation; replay itself creates no new effect

# Resource safety

Filter validation by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched validation evidence cannot substantiate a qualified result

# Serialization

Typed Book and validation identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Stale evidence remains advisory even if numerically over threshold
