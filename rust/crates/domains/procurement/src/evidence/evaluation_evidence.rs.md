<!-- Link approved scoring evidence and edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Link approved scoring evidence and edition.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Require exact current version and scope; approval or score evidence cannot authorize changed intent. Tie never chooses by row position.

# Integration

~~~text
Qualified scoped evaluation evidence source and exact declared references
   ↓
Link approved scoring evidence and edition
   ↓
procurement evidence review and audit
~~~

# Scalability

Index scoped evaluation evidence records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating evaluation evidence

# Resource safety

Verify live grant before evaluation evidence refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched evaluation evidence keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and evaluation evidence result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Tie never chooses by row position
