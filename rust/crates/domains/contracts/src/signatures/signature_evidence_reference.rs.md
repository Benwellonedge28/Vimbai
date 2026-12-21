# Ownership

This file owns signature evidence reference for contracts.

Exact repository placement verified against [pinned master](../../CONTRACTS-DESIGN.md) line 1089 for `rust/crates/domains/contracts/src/signatures/signature_evidence_reference.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own legal determinations, payment initiation, invoice issuance or ledger effects.

# Invariants

Planned module, absent at the pin. CONTRACTS-DESIGN.md line 1089 specifies src/signatures/signature_evidence_reference.rs.

Required behavior: Expose minimal evidence pointer and verification state; legacy detached signature not automatically valid.

Reconciliation rule: Evidence descriptor exposes only an opaque original agreement revision and supplied review pointer, not raw signature or proof.

# Integration

```text
authorized contract, receipt or deliverable evidence
   ↓
signature evidence reference for contracts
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

File-specific proposed acceptance (NotRun): Two mock agreement editions each have a legacy signature label, but only one links supplied external review pointer; display reference coverage without asserting validity.

Case trace: PC79-01 (preserved original local case).

PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact. PC79-16 (NotRun): Open a redacted performance report without the underlying contract or signer disclosure permission. Expected: Show permitted totals and limitations only, never expose protected counterpart or signature bytes.


---



### Revision 79: signature evidence reference for contracts

**Planned; NotRun.** See [CONTRACTS-DESIGN.md](../../CONTRACTS-DESIGN.md), pinned blob `e3373ecf2ee8197f649da1a71629d54793b2f3fe`, line 1089.

Expose minimal evidence pointer and verification state; legacy detached signature not automatically valid.

Acceptance: PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact. PC79-16 (NotRun): Open a redacted performance report without the underlying contract or signer disclosure permission. Expected: Show permitted totals and limitations only, never expose protected counterpart or signature bytes.
