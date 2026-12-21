# Ownership

This file owns the credits module surface contract for Taxation `credits`. The planned target `src/credits/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 1685.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Do not suggest avoidance, change legal classifications or infer personal eligibility from labels. Record explicitly qualified inputs and separate tax type, period, source, extension and uncertainty. Relief/credit cannot be assumed when evidence is missing. Expose mapped local interfaces: `credit_allocation.rs`, `credit_balance_binding.rs`, `credit_carryforward.rs`, `credit_entitlement.rs`, `credit_expiry.rs`, `credit_reconciliation.rs`, `credit_registry.rs`, `credit_transfer.rs`, `credit_utilisation.rs`, `foreign_tax_credit.rs`, `input_tax_credit.rs`, `nonrefundable_credit.rs`, `refundable_credit.rs`, `tax_credit.rs`, `withholding_credit.rs`. Importing them does not activate policy or perform an external action.

Expose supplied credit evidence independently of allocation and applied status; do not equate recorded credit with recognised outcome.

# Integration

```text
qualified source facts and applicable approved policy edition
   ↓
credits module surface
   ↓
typed regime results and independent recognition
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible credits module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EligibilityUnverified`, `PolicyUnavailable`, `TaxBasisMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxType`, `JurisdictionRef`, `FactRevision`, `PolicyEdition`, `TaxBase`, `ExactTax`, `Currency`, `Qualification`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A credit observation of 20 with no application evidence remains unapplied even when assessment amount equals 20.

Apply [C](../../TAXATION-ACCEPTANCE-162.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
