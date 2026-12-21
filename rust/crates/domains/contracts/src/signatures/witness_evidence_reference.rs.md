# Ownership

This file owns witness evidence reference for contracts.

Exact repository placement verified against [pinned master](../../CONTRACTS-DESIGN.md) line 1092 for `rust/crates/domains/contracts/src/signatures/witness_evidence_reference.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own legal determinations, payment initiation, invoice issuance or ledger effects.

# Invariants

Planned module, absent at the pin. CONTRACTS-DESIGN.md line 1092 specifies src/signatures/witness_evidence_reference.rs.

Required behavior: Bind witnessed portion and correct revision with audience-limited disclosure.

Reconciliation rule: Witness-evidence descriptor carries opaque supplied reference and exact agreement edition/portion metadata without exposing witness identity.

# Integration

```text
authorized contract, receipt or deliverable evidence
   ↓
witness evidence reference for contracts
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

File-specific proposed acceptance (NotRun): Two fixture witness pointers reference different agreement portion IDs; reader preserves each, no actual identity or signing operation.

Case trace: PC79-02 (preserved original local case).

PC79-02 (NotRun): Record all signatures but a condition precedent remains unverified. Expected: Executed is visible; activation pending; no allowed financial handoff. PC79-16 (NotRun): Open a redacted performance report without the underlying contract or signer disclosure permission. Expected: Show permitted totals and limitations only, never expose protected counterpart or signature bytes.


---



### Revision 79: witness evidence reference for contracts

**Planned; NotRun.** See [CONTRACTS-DESIGN.md](../../CONTRACTS-DESIGN.md), pinned blob `e3373ecf2ee8197f649da1a71629d54793b2f3fe`, line 1092.

Bind witnessed portion and correct revision with audience-limited disclosure.

Acceptance: PC79-02 (NotRun): Record all signatures but a condition precedent remains unverified. Expected: Executed is visible; activation pending; no allowed financial handoff. PC79-16 (NotRun): Open a redacted performance report without the underlying contract or signer disclosure permission. Expected: Show permitted totals and limitations only, never expose protected counterpart or signature bytes.
