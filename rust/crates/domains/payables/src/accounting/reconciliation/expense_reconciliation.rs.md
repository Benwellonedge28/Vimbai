<!-- Keep claim advance and reimbursement roles separate; planned design only, no implementation claimed. -->

# Ownership

This file owns Distinct claimed, applied and reimbursed statuses.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Never display 30 paid just by subtraction.

# Integration

~~~text
Qualified claim50 and independent advance20 and reimbursement evidence
   ↓
Keep claim advance and reimbursement roles separate
   ↓
Authorized document and accounting evidence views
~~~

# Scalability

Page scoped history and receipts pinned to exact requested cut.

# Determinism

Retain original ID, currency, effective status and source version.

# Resource safety

No stale data or missing proof can qualify protected effect.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Version exact underlying scoped references and evidence classes.

# Testing

**Proposed; NotRun.** A USD 50 claim with a USD 20 advance is pending; do not treat USD 30 as paid. Only verified advance application and independent reimbursement evidence qualify the balance.
