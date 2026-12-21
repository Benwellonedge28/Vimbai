<!-- Compare exact interest source terms and dates; planned design only, no implementation claimed. -->

# Ownership

This file owns compare exact interest source terms and dates for SourceContractCut, interest basis and schedule result.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Date mismatch stays explicit even if total matches

# Integration

~~~text
Scoped SourceContractCut, interest basis and schedule result
   ↓
Compare exact interest source terms and dates
   ↓
Authorized interest reconciliation view
~~~

# Scalability

Use bounded pages and a scoped interest reconciliation index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original interest reconciliation unchanged.

# Serialization

Versioned scope, SourceContractCut, interest basis and schedule result, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Irregular dates preserved and altered dates flagged.
