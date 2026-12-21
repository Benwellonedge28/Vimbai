<!-- Retain exact named grouping and allocation provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns retain exact named grouping and allocation provenance for GroupMap and source valuation revision.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Totals must not hide wrong asset grouping

# Integration

~~~text
Scoped GroupMap and source valuation revision
   ↓
Retain exact named grouping and allocation provenance
   ↓
Authorized allocation review
~~~

# Scalability

Use scoped allocation indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous allocation status.

# Serialization

Versioned scope, GroupMap and source valuation revision, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Swapped equal cost components fail.
