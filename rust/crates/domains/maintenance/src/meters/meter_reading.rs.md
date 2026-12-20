<!-- Capture exact typed report and observation identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Capture exact typed report and observation identity.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Duplicate event adds neither exposure nor failure

# Integration

~~~text
Qualified reading source
   ↓
Capture exact typed report and observation identity
   ↓
Unit cohort aggregation
~~~

# Scalability

Index or page qualified meter reading by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for meter reading; replay itself creates no new effect

# Resource safety

Filter meter reading by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched meter reading evidence cannot substantiate a qualified result

# Serialization

Typed Book and meter reading identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Three events qualify 300 hours and one failure, replay unchanged
