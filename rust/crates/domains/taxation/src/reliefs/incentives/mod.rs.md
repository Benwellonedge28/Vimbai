# Ownership

This file owns the reliefs / incentives module surface contract for Taxation `reliefs/incentives`. The planned target `src/reliefs/incentives/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 1660.

Exact repository placement verified against pinned master line 1660; planned design only, not implementation evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Do not suggest avoidance, change legal classifications or infer personal eligibility from labels. Record explicitly qualified inputs and separate tax type, period, source, extension and uncertainty. Relief/credit cannot be assumed when evidence is missing. Expose mapped local interfaces: `employment_incentive.rs`, `investment_incentive.rs`, `preferential_rate.rs`, `special_economic_zone_relief.rs`, `tax_holiday.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Retain externally reviewed incentive category, source and effective period as descriptive evidence only. Direct owner-local children: tax_holiday.rs, preferential_rate.rs, investment_incentive.rs, special_economic_zone_relief.rs, employment_incentive.rs.

# Integration

```text
qualified source facts and applicable approved policy edition
   ↓
reliefs / incentives module surface
   ↓
typed regime results and independent recognition
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible reliefs / incentives module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EligibilityUnverified`, `PolicyUnavailable`, `TaxBasisMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxType`, `JurisdictionRef`, `FactRevision`, `PolicyEdition`, `TaxBase`, `ExactTax`, `Currency`, `Qualification`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Same incentive code appears in two externally supplied revisions; preserve both effective intervals and flag ambiguous overlap.

Apply [C](../../../TAXATION-ACCEPTANCE-162.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
