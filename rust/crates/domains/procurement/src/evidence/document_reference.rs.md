<!-- Bind document evidence and current viewer audience separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind document evidence and current viewer audience separately.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Check exact fenced revision and current authority; unknown outcomes resolve using original identity only. Revoke after export prep, deny read.

# Integration

~~~text
Qualified scoped document reference source and exact declared references
   ↓
Bind document evidence and current viewer audience separately
   ↓
procurement evidence review and audit
~~~

# Scalability

Index scoped document reference records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating document reference

# Resource safety

Verify live grant before document reference refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched document reference keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and document reference result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Revoke after export prep, deny read
