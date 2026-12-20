<!-- Preserve fixed-land references by original scope; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve fixed-land references by original scope for ParcelRef and owner scope evidence.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Location display not legal title

# Integration

~~~text
Scoped ParcelRef and owner scope evidence
   ↓
Preserve fixed-land references by original scope
   ↓
Authorized land review
~~~

# Scalability

Use scoped land indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous land status.

# Serialization

Versioned scope, ParcelRef and owner scope evidence, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Same parcel alias in different context not merged.
