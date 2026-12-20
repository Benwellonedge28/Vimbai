<!-- Scope mixed-use portions without inferring owner; planned design only, no implementation claimed. -->

# Ownership

This file owns scope mixed-use portions without inferring owner for PropertyPortionRefs and measurement edition.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Usage designation doesn't change title

# Integration

~~~text
Scoped PropertyPortionRefs and measurement edition
   ↓
Scope mixed-use portions without inferring owner
   ↓
Authorized mixed use review
~~~

# Scalability

Use scoped mixed use indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous mixed use status.

# Serialization

Versioned scope, PropertyPortionRefs and measurement edition, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Owned portion and leased portion remain independently linked.
