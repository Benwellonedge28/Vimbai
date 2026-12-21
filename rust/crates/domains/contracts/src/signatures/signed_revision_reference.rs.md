# Ownership

This file owns signed revision reference for contracts.

Exact planned location: [pinned master](../../CONTRACTS-DESIGN.md) line 1088; design only, not implementation or execution evidence.

# Does not own

This file does not own legal determinations, payment initiation, invoice issuance or ledger effects.

# Invariants

Planned module, absent at the pin. CONTRACTS-DESIGN.md line 1088 specifies src/signatures/signed_revision_reference.rs.

Required behavior: Require signed byte digest equals admitted canonical revision, not just matching file name.

Reconciliation rule: Signed revision reference binds supplied historical edition rather than current draft.

# Integration

```text
authorized contract, receipt or deliverable evidence
   ↓
signed revision reference for contracts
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

Historical named case `PC79-01` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1730.

File-specific proposed acceptance (NotRun): Historical observation references V1 and new draft V2; preserve independent version records.

PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact.


---



### Revision 79: signed revision reference for contracts

**Planned; NotRun.** See [CONTRACTS-DESIGN.md](../../CONTRACTS-DESIGN.md), pinned blob `e3373ecf2ee8197f649da1a71629d54793b2f3fe`, line 1088.

Require signed byte digest equals admitted canonical revision, not just matching file name.

Acceptance: PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact.
