<!-- Contracts obligation reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns obligation reference for contracts.

# Does not own

This file does not own legal determinations, payment initiation, invoice issuance or ledger effects; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Bind exact Book/contract/obligation lineage and canonical units; reject equal-amount cross-link mismatch. This contract represents scoped observation/intake or evidence of an independently qualified decision only; it executes no external action, contract change, state of funds, or physical effect

# Integration

~~~text
authorized contract, receipt or deliverable evidence
   ↓
Contracts obligation reference contract
   ↓
authorized contract, project or invoicing consumer
~~~

# Scalability

No semantic limit is imposed on authorized historical records or native-currency evidence. Use stable pagination and configurable budgets

# Determinism

Freeze exact scope, record versions, date basis, currency, policy and witness identities. Replay at the original cut

# Resource safety

Use Safe Rust. Bound work and allocations by execution budgets, maintain checkpoints and release transient resources on cancellation

# Errors

Distinguish invalid, missing, unauthorized, conflicting, unsupported, stale and unknown outcomes. Never claim an unobserved financial effect

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): PC79-14 (NotRun): Migrate two accepted units with equal quantities but swapped source requirement or contract IDs. Expected: Refuse activation and preserve migrated staging with exact mismatch. Exercise the archived obligation reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
