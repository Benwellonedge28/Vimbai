<!-- Contractor output binds qualified original portions; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative matching of output and accepted portions.

# Does not own

This file does not own carrier custody, stock mutation, supplier payment or posting.

# Invariants

Each portion joins exact contractor, line and receipt edition. Preserve outbound, contractor received, verified output and buyer acceptance as separate projections. Equal amount from another contractor does not qualify.

# Integration

~~~text
Scoped subcontract record and receiving facts
   ↓
Contractor output binds qualified original portions
   ↓
Manufacturing and Inventory evidence readers
~~~

# Scalability

Page per contractor/line with open quantity coverage.

# Determinism

Pin original portion and current evidence revision.

# Resource safety

No physical handling instruction or financial effect.

# Errors

ContractorScopeMismatch, UnmatchedOutput, EvidenceMissing.

# Serialization

Dispatch/receipt IDs and disjoint qualified quantities.

# Testing

**Proposed; NotRun.** 8 stationery kits sent, 6 acknowledged, 4 verified as output, 3 accepted; report all four numbers.
