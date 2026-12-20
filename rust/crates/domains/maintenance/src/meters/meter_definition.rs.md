<!-- Describe data units and stable meter proof identifiers; planned design only, no implementation claimed. -->

# Ownership

This file owns Describe data units and stable meter proof identifiers.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Cycles not normalized to hours without owner-qualified conversion

# Integration

~~~text
Metadata and trusted unit IDs
   ↓
Describe data units and stable meter proof identifiers
   ↓
Exposure readers
~~~

# Scalability

Index or page qualified meter definition by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for meter definition; replay itself creates no new effect

# Resource safety

Filter meter definition by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched meter definition evidence cannot substantiate a qualified result

# Serialization

Typed Book and meter definition identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Cycles record refused in hours-based cohort
