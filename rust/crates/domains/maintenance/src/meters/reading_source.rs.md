<!-- Retain scoped issuer and calibration epoch from source evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain scoped issuer and calibration epoch from source evidence.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

A matching label cannot substitute same epoch proof

# Integration

~~~text
Observation provider reference
   ↓
Retain scoped issuer and calibration epoch from source evidence
   ↓
Condition evidence
~~~

# Scalability

Index or page qualified reading source by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for reading source; replay itself creates no new effect

# Resource safety

Filter reading source by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched reading source evidence cannot substantiate a qualified result

# Serialization

Typed Book and reading source identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Different calibration epoch leaves match unresolved
