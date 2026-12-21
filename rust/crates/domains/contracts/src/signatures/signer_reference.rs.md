# Ownership

This file owns signer reference for contracts.

Exact owning design pin: [rust/crates/domains/contracts/CONTRACTS-DESIGN.md:1084](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/contracts/CONTRACTS-DESIGN.md#L1084).

# Does not own

This file does not own legal determinations, payment initiation, invoice issuance or ledger effects.

# Invariants

Planned module, absent at the pin. CONTRACTS-DESIGN.md line 1084 specifies src/signatures/signer_reference.rs.

Required behavior: Resolve stable signer subject and actor scope without granting audience access to identity history.

**File-specific invariant:** Signer-reference descriptor retains opaque subject/actor scope and revision labels without actual identity history or identifying data. Acceptance uses only inert synthetic records, never actual network, authority change, business effects, credentials or source migration.

# Integration

```text
authorized contract, receipt or deliverable evidence
   ↓
signer reference for contracts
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

PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact. PC79-16 (NotRun): Open a redacted performance report without the underlying contract or signer disclosure permission. Expected: Show permitted totals and limitations only, never expose protected counterpart or signature bytes.


---



### Revision 79: signer reference for contracts

**Planned; NotRun.** See [CONTRACTS-DESIGN.md](../../CONTRACTS-DESIGN.md), pinned blob `e3373ecf2ee8197f649da1a71629d54793b2f3fe`, line 1084.

Resolve stable signer subject and actor scope without granting audience access to identity history.

Acceptance: PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact. PC79-16 (NotRun): Open a redacted performance report without the underlying contract or signer disclosure permission. Expected: Show permitted totals and limitations only, never expose protected counterpart or signature bytes.

**File-specific proposed acceptance (NotRun):** Synthetic signer SR1/v1 and SR1/v2 refer to different scope labels; preserve editions and show no protected signer details, signature bytes or authority.

Original acceptance trace: `PC79-01`. This is design qualification only; execution and owner acceptance remain NotRun.
