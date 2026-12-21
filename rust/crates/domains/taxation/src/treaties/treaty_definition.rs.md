# Ownership

This file owns the treaty definition contract for Taxation `treaties`. The planned target `src/treaties/treaty_definition.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 1538.


Exact planned placement: [pinned master](../../TAXATION-DESIGN.md) at source line 1538; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Use authorized reference metadata and policy verification only. Do not provide avoidance strategies, evasion, regulatory bypass, actual tax advice or filing instruction. Preserve assumptions and opposing jurisdiction references separately without treating a scenario as an operative conclusion. Pin qualified owner and effective edition for treaty definition. A program label, simulated result or stale approval cannot settle legal meaning or create a grant.

Reconciliation rule: A treaty definition is a versioned documentary record; descriptive text does not establish applicability for a taxpayer or constitute legal advice.

# Integration

```text
authorized jurisdiction records and approved policy/method evidence
   ↓
treaty definition
   ↓
defensive review and scenario reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible treaty definition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QualificationUnresolved`, `PolicyConflict`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `JurisdictionRefs`, `ScenarioId`, `EffectivePeriod`, `CaseSource`, `AnalysisStatus`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Synthetic treaty document T revision 1 and revised T revision 2 retain independent effective metadata; neither supplies verified case applicability.

Apply [D](../../TAXATION-ACCEPTANCE-162.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
