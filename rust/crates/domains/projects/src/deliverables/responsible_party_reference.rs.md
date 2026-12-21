<!-- Projects responsible party reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns responsible party reference for projects.

# Does not own

This file does not own contract activation, budget authority, actual job-cost charges, invoice issuance or posting; no operational execution, authorization or funds movement.

# Invariants

Bind production assignment to stable scoped party and authorized visible attributes.

# Integration

~~~text
authorized project, budget or execution evidence
   ↓
Projects responsible party reference contract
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

**Proposed; NotRun.** PC79-12 (NotRun): Handover with a known defect, warranty obligation and no independent asset transfer receipt. Expected: Maintain provisional handover and disclose defect/warranty; no asset disposition or closeout presumed. PC79-16 (NotRun): Open a redacted performance report without the underlying contract or signer disclosure permission. Expected: Show permitted totals and limitations only, never expose protected counterpart or signature bytes. Assert the responsible party reference evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
