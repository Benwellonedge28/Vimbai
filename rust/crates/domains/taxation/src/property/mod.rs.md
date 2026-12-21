# Ownership

This file owns the property module surface contract for Taxation `property`. The planned target `src/property/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 1388.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Do not suggest avoidance, change legal classifications or infer personal eligibility from labels. Record explicitly qualified inputs and separate tax type, period, source, extension and uncertainty. Relief/credit cannot be assumed when evidence is missing. Expose mapped local interfaces: `assessed_value_binding.rs`, `asset_inclusion.rs`, `building_tax.rs`, `land_tax.rs`, `liability_deduction.rs`, `municipal_property_tax.rs`, `property_exemption.rs`, `property_reference.rs`, `property_tax_assessment.rs`, `property_tax_context.rs`, `property_transfer_tax.rs`, `taxable_wealth.rs`, `wealth_exemption.rs`, `wealth_tax_assessment.rs`, `wealth_tax_context.rs`, `wealth_threshold.rs`. Importing them does not activate policy or perform an external action.

# Integration

```text
qualified source facts and applicable approved policy edition
   ↓
property module surface
   ↓
typed regime results and independent recognition
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible property module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EligibilityUnverified`, `PolicyUnavailable`, `TaxBasisMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxType`, `JurisdictionRef`, `FactRevision`, `PolicyEdition`, `TaxBase`, `ExactTax`, `Currency`, `Qualification`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C](../../TAXATION-ACCEPTANCE-162.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L1388) declares this planned module, not an active implementation. Extend [C](../../TAXATION-ACCEPTANCE-162.md#c) using isolated synthetic fixtures only.

A claimed synthetic property exemption on an unrelated assessment edition does not qualify. Keep prior applied treatment and proposed review separate.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
