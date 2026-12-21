# Ownership

This file owns the transaction taxes module surface contract for Taxation `transaction_taxes`. The planned target `src/transaction_taxes/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 1469.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:1447](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L1447).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Do not suggest avoidance, change legal classifications or infer personal eligibility from labels. Record explicitly qualified inputs and separate tax type, period, source, extension and uncertainty. Relief/credit cannot be assumed when evidence is missing. Expose mapped local interfaces: `agricultural_tax.rs`, `banking_levy.rs`, `carbon_tax.rs`, `digital_services_tax.rs`, `emissions_tax.rs`, `energy_tax.rs`, `environmental_tax_assessment.rs`, `environmental_tax_context.rs`, `financial_transaction_tax.rs`, `fuel_levy.rs`, `insurance_premium_tax.rs`, `mining_royalty.rs`, `money_transfer_tax.rs`, `petroleum_tax.rs`, `resource_extraction_tax.rs`, `sectoral_assessment.rs`, `sectoral_definition.rs`, `securities_transaction_tax.rs`, `stamp_duty.rs`, `telecommunications_levy.rs`, `tourism_levy.rs`, `transaction_tax_assessment.rs`, `waste_tax.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** Expose separately supplied ordinary shop hypothetical transaction-tax worksheet records, approved synthetic basis and independent evidence state without giving tax advice or changing classifications. Direct owner-local child contracts: `digital_services_tax.rs.md`, `financial_transaction_tax.rs.md`, `insurance_premium_tax.rs.md`, `money_transfer_tax.rs.md`, `securities_transaction_tax.rs.md`, `stamp_duty.rs.md`, `tourism_levy.rs.md`, `transaction_tax_assessment.rs.md`.

# Integration

```text
qualified source facts and applicable approved policy edition
   ↓
transaction taxes module surface
   ↓
typed regime results and independent recognition
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible transaction taxes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Fixture training invoice I has one reviewed amount and another missing reference. Reader preserves exact known subtotal and incomplete coverage, no live liability or filing.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#c`. This is design qualification only; execution and owner acceptance remain NotRun.
