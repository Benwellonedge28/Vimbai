# Ownership

This file owns the transfer pricing / adjustments module surface contract for Taxation `transfer_pricing/adjustments`. The planned target `src/transfer_pricing/adjustments/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 1594.

Exact repository placement verified against pinned master line 1594; planned design only, not implementation evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Use authorized reference metadata and policy verification only. Do not provide avoidance strategies, evasion, regulatory bypass, actual tax advice or filing instruction. Preserve assumptions and opposing jurisdiction references separately without treating a scenario as an operative conclusion. Expose mapped local interfaces: `adjustment_evidence.rs`, `arm_length_adjustment.rs`, `compensating_adjustment.rs`, `corresponding_adjustment.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Preserve reviewed adjustment types, signed exact amounts and independent evidence references, not calculated eligibility. Direct owner-local children: arm_length_adjustment.rs, corresponding_adjustment.rs, compensating_adjustment.rs, adjustment_evidence.rs.

# Integration

```text
authorized jurisdiction records and approved policy/method evidence
   ↓
transfer pricing / adjustments module surface
   ↓
defensive review and scenario reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible transfer pricing / adjustments module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QualificationUnresolved`, `PolicyConflict`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `JurisdictionRefs`, `ScenarioId`, `EffectivePeriod`, `CaseSource`, `AnalysisStatus`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two records cite same transaction but opposite adjustment signs and different evidence versions; retain both and report discrepancy.

Apply [D](../../../TAXATION-ACCEPTANCE-162.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
