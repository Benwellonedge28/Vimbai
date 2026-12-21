<!-- Projects outstanding obligation reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns outstanding obligation reference for projects.

# Does not own

This file does not own contract activation, budget authority, actual job-cost charges, invoice issuance or posting; no operational execution, authorization or funds movement.

# Invariants

Track warranty and surviving duties plus recipients beyond operational close.

# Integration

~~~text
authorized project, budget or execution evidence
   ↓
Projects outstanding obligation reference contract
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

**Proposed; NotRun.** PC79-12 (NotRun): Handover with a known defect, warranty obligation and no independent asset transfer receipt. Expected: Maintain provisional handover and disclose defect/warranty; no asset disposition or closeout presumed. PC79-13 (NotRun): Attempt final closure while pending invoices, unverified final acceptance or surviving obligations are present. Expected: Do not close qualified project until mandatory gates resolve; retain surviving duties under explicit approved disposition. Assert the outstanding obligation reference evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
