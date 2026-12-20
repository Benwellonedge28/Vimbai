<!-- Separate deductions and independently verified receipts; planned design only, no implementation claimed. -->

# Ownership

This file owns separate deductions and independently verified receipts for RuleEdition, due basis and fund receipt refs.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Configured deduction does not establish fund settlement

# Integration

~~~text
Scoped RuleEdition, due basis and fund receipt refs
   ↓
Separate deductions and independently verified receipts
   ↓
Authorized contributions view
~~~

# Scalability

Read scoped contributions by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding contributions state.

# Serialization

Versioned scope, RuleEdition, due basis and fund receipt refs, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD100 deducted and USD80 confirmed leaves USD20.
