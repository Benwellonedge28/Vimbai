<!-- Projects project cost object contract; planned design only, no implementation claimed. -->

# Ownership

This file owns project cost object for projects.

# Does not own

This file does not own contract activation, budget authority, actual job-cost charges, invoice issuance or posting; no operational execution, authorization or funds movement.

# Invariants

Use typed owner, work package and cost ledger reference independently of descriptive grouping.

# Integration

~~~text
authorized project, budget or execution evidence
   ↓
Projects project cost object contract
   ↓
authorized project, Costing or Reporting consumer
~~~

# Scalability

No semantic limit is imposed on authorized historical records or native-currency evidence. Use stable pagination and configurable budgets.

# Determinism

Freeze exact scope, record versions, date basis, currency, policy and witness identities. Replay at the original cut.

# Resource safety

Use Safe Rust. Bound work and allocations by execution budgets, maintain checkpoints and release transient resources on cancellation.

# Errors

Distinguish invalid, missing, unauthorized, conflicting, unsupported, stale and unknown outcomes. Never claim an unobserved financial effect.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** PC79-06 (NotRun): Submit simultaneous USD 60 commitments against USD 100 work-package budget. Expected: At most one reservation applies at expected version, and committed does not mean incurred. PC79-07 (NotRun): Crash after cost-row creation and before job aggregate update in a legacy compatibility scenario. Expected: Qualified reader discloses inconsistency without duplicating cost; recovery compares original evidence and rebuilds projection. Assert the project cost object evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
