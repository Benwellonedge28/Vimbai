<!-- Show restricted commitment movements separately; planned design only, no implementation claimed. -->

# Ownership

This file owns show restricted commitment movements separately for FundCut, qualified commitments and programme policy.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Reported flow not authority to disburse

# Integration

~~~text
Scoped FundCut, qualified commitments and programme policy
   ↓
Show restricted commitment movements separately
   ↓
Authorized fund movement report review
~~~

# Scalability

Index scoped fund movement report by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous fund movement report state.

# Serialization

Versioned scope, FundCut, qualified commitments and programme policy, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Programme A shows 70 committed and 30 available; B none.
