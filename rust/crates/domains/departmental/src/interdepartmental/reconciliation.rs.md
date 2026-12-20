<!-- Service-to-candidate reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile accepted units against eligible draft amount and independent proof.

# Does not own

This file does not own posting or billing automatically.

# Invariants

6 accepted × USD2.50 = USD15 eligible draft only; Accounting approval and draft journal don't qualify Posted.

# Integration

~~~text
Exact service and independent proof stage references
   ↓
Service-to-candidate reconciliation
   ↓
Internal service Finance read
~~~

# Scalability

Page scoped proof groups and compare exact Money roles.

# Determinism

Freeze date, address and rate scope.

# Resource safety

No derived cash/ledger status.

# Errors

EvidenceStageMissing.

# Serialization

Keep draft candidate and posted eligibility distinct.

# Testing

**Proposed; NotRun.** Supply approved draft journal absent Ledger receipt; posted unknown.
