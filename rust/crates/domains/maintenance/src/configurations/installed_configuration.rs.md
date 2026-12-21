<!-- Correlate independently observed installed-configuration metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns Correlate independently observed installed-configuration metadata.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Planned configuration isn't proof of actual installed set

# Integration

~~~text
Qualified configuration observations
   ↓
Correlate independently observed installed-configuration metadata
   ↓
Mismatch review
~~~

# Scalability

Index or page qualified installed configuration by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for installed configuration; replay itself creates no new effect

# Resource safety

Filter installed configuration by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched installed configuration evidence cannot substantiate a qualified result

# Serialization

Typed Book and installed configuration identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Swapped IDs with equal counts not considered equivalent
