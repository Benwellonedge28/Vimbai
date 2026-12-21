# Ownership

This file owns the estate module surface contract for Taxation `estate`. The planned target `src/estate/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 1418.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Do not suggest avoidance, change legal classifications or infer personal eligibility from labels. Record explicitly qualified inputs and separate tax type, period, source, extension and uncertainty. Relief/credit cannot be assumed when evidence is missing. Expose mapped local interfaces: `beneficiary_tax_position.rs`, `cumulative_gifts.rs`, `estate_deduction.rs`, `estate_exemption.rs`, `estate_reference.rs`, `estate_tax_assessment.rs`, `estate_tax_base.rs`, `estate_tax_context.rs`, `gift_event.rs`, `gift_exemption.rs`, `gift_tax_assessment.rs`, `gift_tax_context.rs`, `gift_valuation_binding.rs`, `inheritance_tax.rs`, `lifetime_allowance.rs`. Importing them does not activate policy or perform an external action.

# Integration

```text
qualified source facts and applicable approved policy edition
   ↓
estate module surface
   ↓
typed regime results and independent recognition
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible estate module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L1418) declares this planned module, not an active implementation. Extend [C](../../TAXATION-ACCEPTANCE-162.md#c) using isolated synthetic fixtures only.

A synthetic estate assessment has a claimed exemption with missing evidence. Mark exemption unresolved, retaining prior owner record and no compliance conclusion.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
