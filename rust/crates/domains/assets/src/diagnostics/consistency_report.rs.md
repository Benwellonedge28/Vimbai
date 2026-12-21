<!-- Report lineage mismatch independently from balances; planned design only, no implementation claimed. -->

# Ownership

This file owns report lineage mismatch independently from balances for ReportCut and owner evidence reconciliation result.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Acceptance NotRun cannot be certified by equal aggregates

# Integration

~~~text
Scoped ReportCut and owner evidence reconciliation result
   ↓
Report lineage mismatch independently from balances
   ↓
Authorized consistency report view
~~~

# Scalability

Use bounded pages and a scoped consistency report index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original consistency report unchanged.

# Serialization

Versioned scope, ReportCut and owner evidence reconciliation result, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Same totals with swapped components report discrepancy.
