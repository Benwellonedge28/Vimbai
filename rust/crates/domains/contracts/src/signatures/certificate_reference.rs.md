# Ownership

This file owns certificate reference for contracts.

Exact repository placement verified against [pinned master](../../CONTRACTS-DESIGN.md) line 1091 for `rust/crates/domains/contracts/src/signatures/certificate_reference.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own legal determinations, payment initiation, invoice issuance or ledger effects.

# Invariants

Planned module, absent at the pin. CONTRACTS-DESIGN.md line 1091 specifies src/signatures/certificate_reference.rs.

Required behavior: Record minimized verifier and credential-chain references only when needed by approved profile.

Reconciliation rule: Certificate-reference descriptor exposes opaque external evidence pointer and supplied profile metadata only; does not parse certificates or handle credentials.

# Integration

```text
authorized contract, receipt or deliverable evidence
   ↓
certificate reference for contracts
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

File-specific proposed acceptance (NotRun): Two synthetic certificate pointers refer to distinct agreement revisions and external review references; reader preserves identities without real credentials or trust decision.

Case trace: PC79-01 (preserved original local case).

PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact. PC79-16 (NotRun): Open a redacted performance report without the underlying contract or signer disclosure permission. Expected: Show permitted totals and limitations only, never expose protected counterpart or signature bytes.


---



### Revision 79: certificate reference for contracts

**Planned; NotRun.** See [CONTRACTS-DESIGN.md](../../CONTRACTS-DESIGN.md), pinned blob `e3373ecf2ee8197f649da1a71629d54793b2f3fe`, line 1091.

Record minimized verifier and credential-chain references only when needed by approved profile.

Acceptance: PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact. PC79-16 (NotRun): Open a redacted performance report without the underlying contract or signer disclosure permission. Expected: Show permitted totals and limitations only, never expose protected counterpart or signature bytes.
