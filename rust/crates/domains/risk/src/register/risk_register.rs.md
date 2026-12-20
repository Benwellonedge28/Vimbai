<!-- Compare scoped risk register identity; planned design only, no implementation claimed. -->

# Ownership

This file owns compare scoped risk register identity for RiskCut, scoped risk keys and evidence mapping.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

A register total cannot replace evidence-by-record qualification

# Integration

~~~text
Scoped RiskCut, scoped risk keys and evidence mapping
   ↓
Compare scoped risk register identity
   ↓
Authorized risk register view
~~~

# Scalability

Read scoped risk register by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding risk register state.

# Serialization

Versioned scope, RiskCut, scoped risk keys and evidence mapping, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Equal counts and mixed evidence block cutover.
