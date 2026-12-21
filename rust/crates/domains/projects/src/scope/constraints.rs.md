<!-- Projects constraints contract; planned design only, no implementation claimed. -->

# Ownership

This file owns constraints for projects.

# Does not own

This file does not own contract activation, budget authority, actual job-cost charges, invoice issuance or posting; no operational execution, authorization or funds movement.

# Invariants

Preserve approved capacity and scope in independent dimensions with separately measured availability.

# Integration

~~~text
authorized project, budget or execution evidence
   ↓
Projects constraints contract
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

**Proposed; NotRun.** PC79-06 (NotRun): Submit simultaneous USD 60 commitments against USD 100 work-package budget. Expected: At most one reservation applies at expected version, and committed does not mean incurred. Assert the constraints evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
