<!-- Qualified exception scoped to exact order revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified exception scoped to exact order revision.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Check exact fenced revision and current authority; unknown outcomes resolve using original identity only. Quantity change on R2 cannot consume R1 exception.

# Integration

~~~text
Qualified scoped exceptions source and exact declared references
   ↓
Qualified exception scoped to exact order revision
   ↓
procurement policies review and audit
~~~

# Scalability

Index scoped exceptions records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating exceptions

# Resource safety

Verify live grant before exceptions refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched exceptions keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and exceptions result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Quantity change on R2 cannot consume R1 exception
