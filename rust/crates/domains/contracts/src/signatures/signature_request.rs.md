# Ownership

This file owns signature request for contracts.

Exact owning design pin: [rust/crates/domains/contracts/CONTRACTS-DESIGN.md:1083](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/contracts/CONTRACTS-DESIGN.md#L1083).

# Does not own

This file does not own legal determinations, payment initiation, invoice issuance or ledger effects.

# Invariants

Planned module, absent at the pin. CONTRACTS-DESIGN.md line 1083 specifies src/signatures/signature_request.rs.

Required behavior: Bind signer role, version digest, deadline and operation to exact request; refresh only after authorizing changed scope.

**File-specific invariant:** Contract-review request record binds exact declared contract revision, original request and signer-reference category to historical review evidence, not actual sending/signing or legal authority. Acceptance uses only inert synthetic records, never actual network, authority change, business effects, credentials or source migration.

# Integration

```text
authorized contract, receipt or deliverable evidence
   ↓
signature request for contracts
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

PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact.


---



### Revision 79: signature request for contracts

**Planned; NotRun.** See [CONTRACTS-DESIGN.md](../../CONTRACTS-DESIGN.md), pinned blob `e3373ecf2ee8197f649da1a71629d54793b2f3fe`, line 1083.

Bind signer role, version digest, deadline and operation to exact request; refresh only after authorizing changed scope.

Acceptance: PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact.

**File-specific proposed acceptance (NotRun):** Synthetic contract C1/A and C1/B request refs differ: existing historical signature evidence applies only to A, report B unqualified and preserve A. No signing performed.

Original acceptance trace: `PC79-01`. This is design qualification only; execution and owner acceptance remain NotRun.
