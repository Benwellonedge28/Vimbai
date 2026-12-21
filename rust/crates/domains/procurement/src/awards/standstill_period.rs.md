<!-- Administrative standstill bounds; planned design only, no implementation claimed. -->

# Ownership

This file owns Administrative standstill bounds.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Require exact current version and scope; approval or score evidence cannot authorize changed intent. Interval lapsed but tie without rule remains unresolved.

# Integration

~~~text
Qualified scoped standstill period source and exact declared references
   ↓
Administrative standstill bounds
   ↓
procurement awards review and audit
~~~

# Scalability

Index scoped standstill period records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating standstill period

# Resource safety

Verify live grant before standstill period refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched standstill period keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and standstill period result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Interval lapsed but tie without rule remains unresolved
