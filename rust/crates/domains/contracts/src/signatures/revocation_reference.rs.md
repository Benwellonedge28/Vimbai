# Ownership

This file owns revocation reference for contracts.

Exact repository placement verified against [pinned master](../../CONTRACTS-DESIGN.md) line 1094 for `rust/crates/domains/contracts/src/signatures/revocation_reference.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own legal determinations, payment initiation, invoice issuance or ledger effects.

# Invariants

Planned module, absent at the pin. CONTRACTS-DESIGN.md line 1094 specifies src/signatures/revocation_reference.rs.

Required behavior: Use scoped historical authority decision and applicable time; separate historical verification from current eligibility.

Reconciliation rule: Revocation record catalogue distinguishes supplied historical observation time and current reference metadata; lookup does not determine credential eligibility.

# Integration

```text
authorized contract, receipt or deliverable evidence
   ↓
revocation reference for contracts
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

File-specific proposed acceptance (NotRun): Two fictional review records cite distinct observation dates with older versus newer external reference IDs; reader retains historical record and does not verify or revoke anything.

Case trace: PC79-01 (preserved original local case).

PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact. PC79-02 (NotRun): Record all signatures but a condition precedent remains unverified. Expected: Executed is visible; activation pending; no allowed financial handoff.


---



### Revision 79: revocation reference for contracts

**Planned; NotRun.** See [CONTRACTS-DESIGN.md](../../CONTRACTS-DESIGN.md), pinned blob `e3373ecf2ee8197f649da1a71629d54793b2f3fe`, line 1094.

Use scoped historical authority decision and applicable time; separate historical verification from current eligibility.

Acceptance: PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact. PC79-02 (NotRun): Record all signatures but a condition precedent remains unverified. Expected: Executed is visible; activation pending; no allowed financial handoff.
