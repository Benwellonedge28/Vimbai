<!-- Check exact measurement unit and scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Check exact measurement unit and scope.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Wrong-unit numeric match must not be merged

# Integration

~~~text
Trusted unit and observed resource IDs
   ↓
Check exact measurement unit and scope
   ↓
Cohort admission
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

**Proposed; NotRun.** Cycles in hour cohort rejected with explicit reason
