<!-- Verify each scoped counterparty mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns verify each scoped counterparty mapping for OriginalSupplierKey, candidate mapping and Book scope.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Equal totals cannot qualify changed supplier links

# Integration

~~~text
Scoped OriginalSupplierKey, candidate mapping and Book scope
   ↓
Verify each scoped counterparty mapping
   ↓
Authorized counterparty reconciliation view
~~~

# Scalability

Use bounded pages and a scoped counterparty reconciliation index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original counterparty reconciliation unchanged.

# Serialization

Versioned scope, OriginalSupplierKey, candidate mapping and Book scope, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Swapped two suppliers fail cutover.
