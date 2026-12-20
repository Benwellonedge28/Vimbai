<!-- Approve scoped exact proposed fee; planned design only, no implementation claimed. -->

# Ownership

This file owns Revision-bound authorization.

# Does not own

This file does not own Certifying posting.

# Invariants

Only matching current actor scope and proposal digest qualify.

# Integration

~~~text
Approved reviewed fee
   ↓
Approve scoped exact proposed fee
   ↓
Accounting intake
~~~

# Scalability

Index approvals.

# Determinism

Pin exact digest.

# Resource safety

No stale replay.

# Errors

StaleApproval.

# Serialization

Decision, scope and digest.

# Testing

**Proposed; NotRun.** USD5 approved but unposted until Ledger receipt.
