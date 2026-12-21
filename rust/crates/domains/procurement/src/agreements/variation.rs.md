<!-- Agreed or proposed variation with distinct decision states; planned design only, no implementation claimed. -->

# Ownership

This file owns Agreed or proposed variation with distinct decision states.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Check exact fenced revision and current authority; unknown outcomes resolve using original identity only. Change price on R2 doesn't reuse R1 approval.

# Integration

~~~text
Qualified scoped variation source and exact declared references
   ↓
Agreed or proposed variation with distinct decision states
   ↓
procurement agreements review and audit
~~~

# Scalability

Index scoped variation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating variation

# Resource safety

Verify live grant before variation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched variation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and variation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Change price on R2 doesn't reuse R1 approval
