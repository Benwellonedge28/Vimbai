<!-- Correlate scoped return decision with exact proposal revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Correlate scoped return decision with exact proposal revision.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Check exact fenced revision and current authority; unknown outcomes resolve using original identity only. R1 cannot cover changed R2 quantities.

# Integration

~~~text
Qualified scoped return authorisation source and exact declared references
   ↓
Correlate scoped return decision with exact proposal revision
   ↓
procurement returns review and audit
~~~

# Scalability

Index scoped return authorisation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating return authorisation

# Resource safety

Verify live grant before return authorisation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched return authorisation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and return authorisation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** R1 cannot cover changed R2 quantities
