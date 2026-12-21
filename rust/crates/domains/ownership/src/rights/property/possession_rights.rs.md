<!-- Record possession without ownership inference; planned design only, no implementation claimed. -->

# Ownership

This file owns record possession without ownership inference for CustodyRef, ObjectId and applicable terms.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Possession does not authorize distribution or change title

# Integration

~~~text
Scoped CustodyRef, ObjectId and applicable terms
   ↓
Record possession without ownership inference
   ↓
Authorized possession rights review
~~~

# Scalability

Index scoped possession rights by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous possession rights state.

# Serialization

Versioned scope, CustodyRef, ObjectId and applicable terms, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Pooled position with unassigned remainder stays unchanged.
