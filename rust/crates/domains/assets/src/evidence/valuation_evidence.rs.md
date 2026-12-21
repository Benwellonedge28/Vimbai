<!-- Separate quote provenance from actual proceeds; planned design only, no implementation claimed. -->

# Ownership

This file owns separate quote provenance from actual proceeds for AppraisalRef, observed cut and scoped asset.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Quotation cannot certify settlement receipt

# Integration

~~~text
Scoped AppraisalRef, observed cut and scoped asset
   ↓
Separate quote provenance from actual proceeds
   ↓
Authorized valuation evidence view
~~~

# Scalability

Use bounded pages and a scoped valuation evidence index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original valuation evidence unchanged.

# Serialization

Versioned scope, AppraisalRef, observed cut and scoped asset, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD300 quotation stays distinct from absent cash.
