# Ownership

This file owns the benefit tax context contract for Pensions `taxation_integration`. The planned target `src/taxation_integration/benefit_tax_context.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 1933.

Exact planned placement: [pinned master](../../PENSIONS-DESIGN.md) at source line 1933; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Overlapping programmes require explicit coordination and conflict outcomes. No presumed eligibility, statutory rate or filing acceptance. For benefit tax context, pin the taxation integration record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Reconciliation rule: Benefits metadata retains supplied tax-context document reference and edition separately from payment or tax determination, without evaluating rates or rules.

# Integration

```text
approved scheme edition and authorized residency or service records
   ↓
benefit tax context
   ↓
benefit or compliance specialist review
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible benefit tax context work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `AuthorityMissing`, `RuleNotEffective`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_version`, `jurisdiction_ref`, `effective_interval`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fictional benefit record references tax context T3 and no separate assessment or payment; read T3 and both statuses absent.

Apply [P05](../../PENSIONS-ACCEPTANCE-164.md#p05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
