<!-- Projects scope boundary contract; planned design only, no implementation claimed. -->

# Ownership

This file owns scope boundary for projects.

# Does not own

This file does not own contract activation, budget authority, actual job-cost charges, invoice issuance or posting; no operational execution, authorization or funds movement.

# Invariants

Classify requested work against exact work-package and tenant identifiers, with unknown mapping explicit.

# Integration

~~~text
authorized project, budget or execution evidence
   ↓
Projects scope boundary contract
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

**Proposed; NotRun.** PC79-03 (NotRun): Record project completion for ten units; customer accepts seven with three rejected. Expected: Record 10 completed, 7 contractually accepted, 3 unresolved; no recognition inferred. PC79-14 (NotRun): Migrate two accepted units with equal quantities but swapped source requirement or contract IDs. Expected: Refuse activation and preserve migrated staging with exact mismatch. Assert the scope boundary evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
