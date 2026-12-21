# Ownership

This file owns the withholding / classifications module surface contract for Taxation `withholding/classifications`. The planned target `src/withholding/classifications/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 1261.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Do not suggest avoidance, change legal classifications or infer personal eligibility from labels. Record explicitly qualified inputs and separate tax type, period, source, extension and uncertainty. Relief/credit cannot be assumed when evidence is missing. Expose mapped local interfaces: `contractor_withholding.rs`, `dividend_withholding.rs`, `interest_withholding.rs`, `nonresident_withholding.rs`, `rental_withholding.rs`, `royalty_withholding.rs`, `service_withholding.rs`. Importing them does not activate policy or perform an external action.

Withholding type references preserve supplied source event category and identity without interpreting legal treatment.

# Integration

```text
qualified source facts and applicable approved policy edition
   ↓
withholding / classifications module surface
   ↓
typed regime results and independent recognition
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible withholding / classifications module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EligibilityUnverified`, `PolicyUnavailable`, `TaxBasisMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxType`, `JurisdictionRef`, `FactRevision`, `PolicyEdition`, `TaxBase`, `ExactTax`, `Currency`, `Qualification`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two records share amount but different supplied categories; projection keeps both and their own evidence states.

Apply [C](../../../TAXATION-ACCEPTANCE-162.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
