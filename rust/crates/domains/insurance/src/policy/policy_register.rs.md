<!-- Reconcile policyholder map; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile policyholder map for PolicyCut, HolderMap and source digest.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Compare stable party links, not counts

# Integration

~~~text
Scoped PolicyCut, HolderMap and source digest
   ↓
Reconcile policyholder map
   ↓
Authorized policy register view
~~~

# Scalability

Read scoped policy register by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding policy register state.

# Serialization

Versioned scope, PolicyCut, HolderMap and source digest, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Swapped beneficiary links block cutover.
