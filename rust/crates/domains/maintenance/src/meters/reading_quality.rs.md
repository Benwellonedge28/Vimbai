<!-- Track observational quality and exclusion basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Track observational quality and exclusion basis.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Unqualified or incompatible reading not silently counted

# Integration

~~~text
Qualified data observation and published inclusion requirements
   ↓
Track observational quality and exclusion basis
   ↓
Exposure report
~~~

# Scalability

Index or page qualified reading quality by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for reading quality; replay itself creates no new effect

# Resource safety

Filter reading quality by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched reading quality evidence cannot substantiate a qualified result

# Serialization

Typed Book and reading quality identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Reject incompatible unit preserving source record
