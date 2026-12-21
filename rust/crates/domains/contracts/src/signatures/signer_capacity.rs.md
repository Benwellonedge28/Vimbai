# Ownership

This file owns signer capacity for contracts.

Exact repository placement verified against [pinned master](../../CONTRACTS-DESIGN.md) line 1085 for `rust/crates/domains/contracts/src/signatures/signer_capacity.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own legal determinations, payment initiation, invoice issuance or ledger effects.

# Invariants

Planned module, absent at the pin. CONTRACTS-DESIGN.md line 1085 specifies src/signatures/signer_capacity.rs.

Required behavior: Record evidence of capacity for this edition and party, not merely a credential or legal name.

Reconciliation rule: Capacity descriptor retains supplied party and agreement edition references, without deciding legal capacity or authorizing signing.

# Integration

```text
authorized contract, receipt or deliverable evidence
   ↓
signer capacity for contracts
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

File-specific proposed acceptance (NotRun): Two synthetic capacity descriptors share role label but relate different agreement IDs and supplied evidence pointers; view preserves distinct entries without legal determination.

Case trace: PC79-01 (preserved original local case).

PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact.


---



### Revision 79: signer capacity for contracts

**Planned; NotRun.** See [CONTRACTS-DESIGN.md](../../CONTRACTS-DESIGN.md), pinned blob `e3373ecf2ee8197f649da1a71629d54793b2f3fe`, line 1085.

Record evidence of capacity for this edition and party, not merely a credential or legal name.

Acceptance: PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact.
