<!-- Projects to complete performance index contract; planned design only, no implementation claimed. -->

# Ownership

This file owns to complete performance index for projects.

# Does not own

This file does not own contract activation, budget authority, actual job-cost charges, invoice issuance or posting; no operational execution, authorization or funds movement.

# Invariants

Require named approved target and denominator policy; do not turn impossible target into numeric zero.

# Integration

~~~text
authorized project, budget or execution evidence
   ↓
Projects to complete performance index contract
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

**Proposed; NotRun.** PC79-08 (NotRun): Use planned value USD 100, qualified earned value USD 80 and posted actual cost USD 90 at a common cut. Expected: Calculate schedule variance -20 and cost variance -10; indices use exact ratios under declared profile. PC79-09 (NotRun): Provide a verified zero cost denominator, then remove the source cost evidence. Expected: First return Undefined ratio; then return Incomplete, not zero or Undefined. Assert the to complete performance index evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
