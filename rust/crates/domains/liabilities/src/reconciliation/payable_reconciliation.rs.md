<!-- Trace invoice back to original obligation; planned design only, no implementation claimed. -->

# Ownership

This file owns trace invoice back to original obligation for SameObligationEvidence, invoice and unbilled slice.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Receipt identity replay cannot duplicate obligation

# Integration

~~~text
Scoped SameObligationEvidence, invoice and unbilled slice
   ↓
Trace invoice back to original obligation
   ↓
Authorized payable reconciliation view
~~~

# Scalability

Use bounded pages and a scoped payable reconciliation index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original payable reconciliation unchanged.

# Serialization

Versioned scope, SameObligationEvidence, invoice and unbilled slice, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD80 linked with USD20 residual from USD100.
