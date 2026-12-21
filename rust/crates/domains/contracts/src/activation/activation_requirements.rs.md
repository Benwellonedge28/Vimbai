# Ownership

This file owns activation requirements for contracts.

Exact planned placement: [pinned master](../../CONTRACTS-DESIGN.md) at source line 1114; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own legal determinations, payment initiation, invoice issuance or ledger effects.

# Invariants

Planned module, absent at the pin. CONTRACTS-DESIGN.md line 1114 specifies src/activation/activation_requirements.rs.

Required behavior: Evaluate applicable gates independently of executed status and planned date.

Reconciliation rule: A requirement-document reference and supplied review evidence are independent records; their presence alone does not indicate that an agreement is active.

# Integration

```text
authorized contract, receipt or deliverable evidence
   ↓
activation requirements for contracts
   ↓
authorized contract, project or invoicing consumer
```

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

Historical case `PC79-02` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1731; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock stationery agreement draft A1 has requirement document R2 and no activation receipt; report R2 and activation unconfirmed.

PC79-02 (NotRun): Record all signatures but a condition precedent remains unverified. Expected: Executed is visible; activation pending; no allowed financial handoff. PC79-11 (NotRun): Try to activate a change while required counterparty consent or plan version is stale. Expected: Reject activation; retain approved prior obligations and baseline.


---



### Revision 79: activation requirements for contracts

**Planned; NotRun.** See [CONTRACTS-DESIGN.md](../../CONTRACTS-DESIGN.md), pinned blob `e3373ecf2ee8197f649da1a71629d54793b2f3fe`, line 1114.

Evaluate applicable gates independently of executed status and planned date.

Acceptance: PC79-02 (NotRun): Record all signatures but a condition precedent remains unverified. Expected: Executed is visible; activation pending; no allowed financial handoff. PC79-11 (NotRun): Try to activate a change while required counterparty consent or plan version is stale. Expected: Reject activation; retain approved prior obligations and baseline.
