<!-- Match bounded scoped occurrences exactly once; planned design only, no implementation claimed. -->

# Ownership

This file owns Match bounded scoped occurrences exactly once.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. Duplicate qualified occurrence unchanged accepted amount.

# Integration

~~~text
Qualified scoped recurring match source and exact declared references
   ↓
Match bounded scoped occurrences exactly once
   ↓
procurement matching review and audit
~~~

# Scalability

Index scoped recurring match records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating recurring match

# Resource safety

Verify live grant before recurring match refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched recurring match keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and recurring match result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Duplicate qualified occurrence unchanged accepted amount
