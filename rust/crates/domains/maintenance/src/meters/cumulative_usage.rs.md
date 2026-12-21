<!-- Aggregate scoped qualified observations with conservative coverage labels; planned design only, no implementation claimed. -->

# Ownership

This file owns Aggregate scoped qualified observations with conservative coverage labels.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Censored exposure retained without counted failures

# Integration

~~~text
Accepted episode IDs and exact unit basis
   ↓
Aggregate scoped qualified observations with conservative coverage labels
   ↓
Reporting
~~~

# Scalability

Index or page qualified cumulative usage by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for cumulative usage; replay itself creates no new effect

# Resource safety

Filter cumulative usage by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched cumulative usage evidence cannot substantiate a qualified result

# Serialization

Typed Book and cumulative usage identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Withdrawn at80 h adds exposure but no failure
