# Ownership

This file owns the customs / duties module surface contract for Taxation `customs/duties`. The planned target `src/customs/duties/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 1360.

Exact planned location: [pinned master](../../../TAXATION-DESIGN.md) line 1360; design only, not implementation or execution evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Use authorized reference metadata and policy verification only. Do not provide avoidance strategies, evasion, regulatory bypass, actual tax advice or filing instruction. Preserve assumptions and opposing jurisdiction references separately without treating a scenario as an operative conclusion. Expose mapped local interfaces: `anti_dumping_duty.rs`, `duty_assessment.rs`, `export_duty.rs`, `import_duty.rs`, `preferential_duty.rs`, `safeguard_duty.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Duty observation facade composes distinct duty categories and independently supplied assessment records without selecting a legal determination. Exact direct child contracts: `anti_dumping_duty.rs`, `duty_assessment.rs`, `export_duty.rs`, `import_duty.rs`, `preferential_duty.rs`, `safeguard_duty.rs`.

# Integration

```text
authorized jurisdiction records and approved policy/method evidence
   ↓
customs / duties module surface
   ↓
defensive review and scenario reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible customs / duties module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QualificationUnresolved`, `PolicyConflict`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `JurisdictionRefs`, `ScenarioId`, `EffectivePeriod`, `CaseSource`, `AnalysisStatus`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two reports contain equal amounts but distinct category and declaration IDs; retain both exact categories.

Apply [D](../../../TAXATION-ACCEPTANCE-162.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
