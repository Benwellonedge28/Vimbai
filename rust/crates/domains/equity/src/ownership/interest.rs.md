<!-- Keep candidate and confirmed holder interests separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep candidate and confirmed holder interests separate for InterestRef, RegisterProof and status.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Draft holder interest is not confirmed ownership

# Integration

~~~text
Scoped InterestRef, RegisterProof and status
   ↓
Keep candidate and confirmed holder interests separate
   ↓
Authorized interest review
~~~

# Scalability

Index scoped interest by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous interest state.

# Serialization

Versioned scope, InterestRef, RegisterProof and status, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Proposed draft preserves verified position.
