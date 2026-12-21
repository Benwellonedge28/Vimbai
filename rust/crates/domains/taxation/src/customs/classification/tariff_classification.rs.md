# Ownership

This file owns the tariff classification contract for Taxation `customs/classification`. The planned target `src/customs/classification/tariff_classification.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 1347.


Exact planned placement: [pinned master](../../../TAXATION-DESIGN.md) at source line 1347; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Use authorized reference metadata and policy verification only. Do not provide avoidance strategies, evasion, regulatory bypass, actual tax advice or filing instruction. Preserve assumptions and opposing jurisdiction references separately without treating a scenario as an operative conclusion. Attach tariff classification to the exact customs / classification record, retain source edition and distinguish observation, approval and independent evidence.

Reconciliation rule: An imported classification observation retains document provenance and original label rather than supplying a substantive tariff decision.

# Integration

```text
authorized jurisdiction records and approved policy/method evidence
   ↓
tariff classification
   ↓
defensive review and scenario reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible tariff classification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QualificationUnresolved`, `PolicyConflict`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `JurisdictionRefs`, `ScenarioId`, `EffectivePeriod`, `CaseSource`, `AnalysisStatus`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): A synthetic goods dossier has two conflicting source labels; both labels remain attached, classification unresolved, and no duty is calculated.

Apply [D](../../../TAXATION-ACCEPTANCE-162.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
