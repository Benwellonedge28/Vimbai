<!-- Compare restricted fund record provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns compare restricted fund record provenance for FundCut, source register and stable restriction refs.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Do not certify identical totals with changed restrictions

# Integration

~~~text
Scoped FundCut, source register and stable restriction refs
   ↓
Compare restricted fund record provenance
   ↓
Authorized fund register review
~~~

# Scalability

Index scoped fund register by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous fund register state.

# Serialization

Versioned scope, FundCut, source register and stable restriction refs, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Changed condition prevents cutover without old scope loss.
