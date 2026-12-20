<!-- Record reviewer routing proof only; planned design only, no implementation claimed. -->

# Ownership

This file owns record reviewer routing proof only for ReferralId, authority scope and evidence state.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Referral itself does not settle disputed threshold

# Integration

~~~text
Scoped ReferralId, authority scope and evidence state
   ↓
Record reviewer routing proof only
   ↓
Authorized referral review
~~~

# Scalability

Index scoped referral at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original referral state unchanged.

# Serialization

Versioned scope, ReferralId, authority scope and evidence state, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Competing observations remain visible pending qualified resolution.
