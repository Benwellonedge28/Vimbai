<!-- Display stale qualifier at trusted as-of cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Display stale qualifier at trusted as-of cut.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Missing freshness never defaults to fresh

# Integration

~~~text
Scoped observed timestamp and policy
   ↓
Display stale qualifier at trusted as-of cut
   ↓
Maintenance review
~~~

# Scalability

Index or page qualified stale observation by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for stale observation; replay itself creates no new effect

# Resource safety

Filter stale observation by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched stale observation evidence cannot substantiate a qualified result

# Serialization

Typed Book and stale observation identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Stale over-bound evidence does not become confirmed fault
