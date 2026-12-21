<!-- Confirm observed claim receipts; planned design only, no implementation claimed. -->

# Ownership

This file owns confirm observed claim receipts from ClaimId, approved amount and independent cash evidence.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Only owner-scoped evidence confirms observed coverage; no transfer

# Integration

~~~text
Scoped ClaimId, approved amount and independent cash evidence
   ↓
Confirm observed claim receipts
   ↓
Reconciliation view
~~~

# Scalability

Page scoped settlement confirmation records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by reconciliation view.

# Errors

UnqualifiedEvidence keeps the original settlement confirmation state unchanged.

# Serialization

Versioned scope, ClaimId, approved amount and independent cash evidence, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** USD30 observed leaves USD50 unsettled.
