<!-- Obligation release for contracts; planned design only, no implementation claimed. -->

# Ownership

This file owns obligation release for contracts. The pinned owner design declares `src/obligations/obligation_release.rs` at line 1176.

# Does not own

This file does not own legal determinations, payment initiation, invoice issuance or ledger effects.

# Invariants

Record modified duties only on effective authority accepted by all required parties; release is not payment.

# Integration

~~~text
authorized contract, receipt or deliverable evidence
   ↓
Obligation release for contracts
   ↓
authorized contract, project or invoicing consumer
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: PC79-11 (NotRun): Try to activate a change while required counterparty consent or plan version is stale. Expected: Reject activation; retain approved prior obligations and baseline. PC79-13 (NotRun): Attempt final closure while pending invoices, unverified final acceptance or surviving obligations are present. Expected: Do not close qualified project until mandatory gates resolve; retain surviving duties under explicit approved disposition. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
