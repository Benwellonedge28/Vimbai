# Ownership

This file owns the settlement authorisation contract for Taxation `security`. The planned target `src/security/settlement_authorisation.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2677.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:2677](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L2677).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Sufficiency, presence, integrity and authority are separate. Require current scoped permission and approved revision; prior grant or correct format does not qualify protected disclosure. Incomplete populations or unknown obligations cannot prove full compliance. Keep settlement authorisation pinned to exact taxpayer or subject scope and owner receipt. Prepared, acknowledged, accepted and settled are distinct. No external effect is authorized here.

**File-specific invariant:** An administrative tax-settlement review document pointer and independent payment/application receipt are distinct; no funds or settlement operation follows metadata.

# Integration

```text
current scoped approved policy and original evidence
   ↓
settlement authorisation
   ↓
authorized tax controls and review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible settlement authorisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `EvidenceMissing`, `PolicyUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `Scope`, `ActorRef`, `IssuerRef`, `SourceRevision`, `ApprovalRef`, `EvidenceCoverage`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [H](../../TAXATION-ACCEPTANCE-162.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fictional training liability 10 has external review note and payment evidence absent. Reader displays review and settlement unknown, no account action.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#h`. This is design qualification only; execution and owner acceptance remain NotRun.
