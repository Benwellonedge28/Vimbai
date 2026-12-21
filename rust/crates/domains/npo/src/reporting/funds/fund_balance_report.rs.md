<!-- Report exact programme-level availability; planned design only, no implementation claimed. -->

# Ownership

This file owns report exact programme-level availability for RestrictedFundRef, BalanceCut and permitted scope.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

No result reuse across programme boundaries

# Integration

~~~text
Scoped RestrictedFundRef, BalanceCut and permitted scope
   ↓
Report exact programme-level availability
   ↓
Authorized fund balance report review
~~~

# Scalability

Index scoped fund balance report by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous fund balance report state.

# Serialization

Versioned scope, RestrictedFundRef, BalanceCut and permitted scope, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** USD30 available scoped to A only.
