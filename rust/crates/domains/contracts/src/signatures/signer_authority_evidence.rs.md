# Ownership

This file owns signer authority evidence for contracts.

Exact owning design pin: [rust/crates/domains/contracts/CONTRACTS-DESIGN.md:1086](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/contracts/CONTRACTS-DESIGN.md#L1086).

# Does not own

This file does not own legal determinations, payment initiation, invoice issuance or ledger effects.

# Invariants

Planned module, absent at the pin. CONTRACTS-DESIGN.md line 1086 specifies src/signatures/signer_authority_evidence.rs.

Required behavior: Validate effective time, scope and epoch independently of the cryptographic signature.

**File-specific invariant:** Historical signer-review evidence descriptor preserves opaque signer and capacity category, reviewed contract edition and decision-ref metadata separately from signature status; no authorization or verification method. Acceptance uses only inert synthetic records, never actual network, authority change, business effects, credentials or source migration.

# Integration

```text
authorized contract, receipt or deliverable evidence
   ↓
signer authority evidence for contracts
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

PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact. PC79-02 (NotRun): Record all signatures but a condition precedent remains unverified. Expected: Executed is visible; activation pending; no allowed financial handoff.


---



### Revision 79: signer authority evidence for contracts

**Planned; NotRun.** See [CONTRACTS-DESIGN.md](../../CONTRACTS-DESIGN.md), pinned blob `e3373ecf2ee8197f649da1a71629d54793b2f3fe`, line 1086.

Validate effective time, scope and epoch independently of the cryptographic signature.

Acceptance: PC79-01 (NotRun): Approve contract revision A, then submit revision B with a changed price and reuse A's approval and signature. Expected: Block B; leave A's retained execution evidence intact. PC79-02 (NotRun): Record all signatures but a condition precedent remains unverified. Expected: Executed is visible; activation pending; no allowed financial handoff.

**File-specific proposed acceptance (NotRun):** Contract B differs from signed revision A, signer review ref cites A. Mark B unqualified and preserve A evidence; no activation or financial handoff.

Original acceptance trace: `PC79-01`. This is design qualification only; execution and owner acceptance remain NotRun.
