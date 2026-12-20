<!-- Present evidenced hour records as exact quantities; planned design only, no implementation claimed. -->

# Ownership

This file owns Present evidenced hour records as exact quantities.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Do not duplicate cumulative exposure from replayed identity

# Integration

~~~text
Qualified occurrence observations
   ↓
Present evidenced hour records as exact quantities
   ↓
Exposure calculation consumer
~~~

# Scalability

Index or page qualified operating hours by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for operating hours; replay itself creates no new effect

# Resource safety

Filter operating hours by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched operating hours evidence cannot substantiate a qualified result

# Serialization

Typed Book and operating hours identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Preserve exactly 100+80+120 hours and one failure
