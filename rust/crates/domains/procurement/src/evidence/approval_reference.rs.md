<!-- Exact decision proof with effective scope and access; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact decision proof with effective scope and access.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Check exact fenced revision and current authority; unknown outcomes resolve using original identity only. Changed order or revoked grant cannot use cached proof.

# Integration

~~~text
Qualified scoped approval reference source and exact declared references
   ↓
Exact decision proof with effective scope and access
   ↓
procurement evidence review and audit
~~~

# Scalability

Index scoped approval reference records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating approval reference

# Resource safety

Verify live grant before approval reference refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched approval reference keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and approval reference result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Changed order or revoked grant cannot use cached proof
