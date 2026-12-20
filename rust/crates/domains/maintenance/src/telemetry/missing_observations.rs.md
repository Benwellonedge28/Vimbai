<!-- Represent unobserved periods explicitly; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent unobserved periods explicitly.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Unobserved hour is not verified full availability

# Integration

~~~text
Qualified source completeness refs
   ↓
Represent unobserved periods explicitly
   ↓
Availability report
~~~

# Scalability

Index or page qualified missing observations by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for missing observations; replay itself creates no new effect

# Resource safety

Filter missing observations by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched missing observations evidence cannot substantiate a qualified result

# Serialization

Typed Book and missing observations identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** 17:00–18:00 unknown remains unknown
