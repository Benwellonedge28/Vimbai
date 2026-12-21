<!-- Conserve membership across class basis update; planned design only, no implementation claimed. -->

# Ownership

This file owns conserve membership across class basis update for OriginalClassSet and target map.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Equal totals cannot justify moving owner-identities

# Integration

~~~text
Scoped OriginalClassSet and target map
   ↓
Conserve membership across class basis update
   ↓
Authorized class revaluation review
~~~

# Scalability

Use scoped class revaluation indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous class revaluation status.

# Serialization

Versioned scope, OriginalClassSet and target map, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Changed source component edges refuse cutover.
