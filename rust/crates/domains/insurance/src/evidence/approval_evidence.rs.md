<!-- Recover original approved outcome only; planned design only, no implementation claimed. -->

# Ownership

This file owns recover original approved outcome only for DecisionOpId, exact digest and receipt.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Approval retry cannot duplicate decision record

# Integration

~~~text
Scoped DecisionOpId, exact digest and receipt
   ↓
Recover original approved outcome only
   ↓
Authorized approval evidence view
~~~

# Scalability

Read scoped approval evidence by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding approval evidence state.

# Serialization

Versioned scope, DecisionOpId, exact digest and receipt, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Lost response returns original decision and no duplicate.
