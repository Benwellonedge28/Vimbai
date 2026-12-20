<!-- Projects requirement change contract; planned design only, no implementation claimed. -->

# Ownership

This file owns requirement change for projects.

# Does not own

This file does not own contract activation, budget authority, actual job-cost charges, invoice issuance or posting; no operational execution, authorization or funds movement.

# Invariants

Append change impact to exact requirement, link new effective revision after approval and preserve prior acceptance.

# Integration

~~~text
authorized project, budget or execution evidence
   ↓
Projects requirement change contract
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

**Proposed; NotRun.** PC79-10 (NotRun): Change a baseline after an approved progress report. Expected: Retain prior report and its baseline; compare or restate via separate revision. PC79-11 (NotRun): Try to activate a change while required counterparty consent or plan version is stale. Expected: Reject activation; retain approved prior obligations and baseline. Assert the requirement change evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
