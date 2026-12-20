<!-- Projects document reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns document reference for projects.

# Does not own

This file does not own contract activation, budget authority, actual job-cost charges, invoice issuance or posting; no operational execution, authorization or funds movement.

# Invariants

Link exact document version and digest; possession cannot grant permission or prove acceptance.

# Integration

~~~text
authorized project, budget or execution evidence
   ↓
Projects document reference contract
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

**Proposed; NotRun.** PC79-16 (NotRun): Open a redacted performance report without the underlying contract or signer disclosure permission. Expected: Show permitted totals and limitations only, never expose protected counterpart or signature bytes. Assert the document reference evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
