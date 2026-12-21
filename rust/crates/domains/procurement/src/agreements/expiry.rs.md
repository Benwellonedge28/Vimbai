<!-- Recorded expiry and effective owner cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns Recorded expiry and effective owner cutoff.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Check exact fenced revision and current authority; unknown outcomes resolve using original identity only. Draft renewal doesn't restore expired proof.

# Integration

~~~text
Qualified scoped expiry source and exact declared references
   ↓
Recorded expiry and effective owner cutoff
   ↓
procurement agreements review and audit
~~~

# Scalability

Index scoped expiry records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating expiry

# Resource safety

Verify live grant before expiry refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched expiry keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and expiry result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Draft renewal doesn't restore expired proof
