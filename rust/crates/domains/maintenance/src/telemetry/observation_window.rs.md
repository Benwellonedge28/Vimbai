<!-- Keep comparability based on half-open timestamp windows; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep comparability based on half-open timestamp windows.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Overlap cannot be added twice

# Integration

~~~text
Qualified owner observations and window refs
   ↓
Keep comparability based on half-open timestamp windows
   ↓
Historical service view
~~~

# Scalability

Index or page qualified observation window by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for observation window; replay itself creates no new effect

# Resource safety

Filter observation window by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched observation window evidence cannot substantiate a qualified result

# Serialization

Typed Book and observation window identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Compute one hour unknown without adding overlapping outages
