# Ownership

This file owns the policies module surface contract for Taxation `policies`. The planned target `src/policies/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2996.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:2996](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L2996).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Sufficiency, presence, integrity and authority are separate. Require current scoped permission and approved revision; prior grant or correct format does not qualify protected disclosure. Incomplete populations or unknown obligations cannot prove full compliance. Expose mapped local interfaces: `compliance/`, `determination/`, `operations/`, `policy_effective_date.rs`, `policy_registry.rs`, `policy_resolution.rs`, `policy_version.rs`, `tax_policy.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** The ordinary business tax policy-document register exposes external approved edition, effective date and source metadata separately, without deciding legal applicability. Direct owner-local child contracts: `compliance/mod.rs.md`, `determination/mod.rs.md`, `operations/mod.rs.md`, `policy_effective_date.rs.md`, `policy_registry.rs.md`, `policy_resolution.rs.md`, `policy_version.rs.md`, `tax_policy.rs.md`.

# Integration

```text
current scoped approved policy and original evidence
   ↓
policies module surface
   ↓
authorized tax controls and review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible policies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Synthetic jurisdiction-neutral policy P1 published, revised P2 future-dated and unreviewed. Reader reports both versions and unresolved applicability rather than activating P2.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#h`. This is design qualification only; execution and owner acceptance remain NotRun.
