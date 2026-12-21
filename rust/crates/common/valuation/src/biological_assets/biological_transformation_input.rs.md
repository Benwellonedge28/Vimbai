# Ownership

This file owns the biological transformation input contract for Valuation `biological_assets`. The planned target `src/biological_assets/biological_transformation_input.rs` appears in the [pinned master](../../VALUATION-DESIGN.md) at source line 845.

Exact planned placement: [pinned master](../../VALUATION-DESIGN.md) at source line 845; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Apply the basis appropriate to the unit of account. These are financial records only: no biological methods, operational control or extraction guidance. Avoid conflating market quote, carrying amount and recoverability. For biological transformation input, bind the biological assets record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Reconciliation rule: Imported historical accounting input descriptor is source-labelled metadata only and does not describe a biological process.

# Integration

```text
qualified business records and financial model assumptions
   ↓
biological transformation input
   ↓
asset measurement review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible biological transformation input work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedAssetBasis`, `UnqualifiedCondition`, `AmountIncomparable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_class`, `measurement_basis`, `condition_evidence_ref`, `as_of`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic report references administrative category T and version V1 but no observed valuation record; preserve references and unknown valuation.

Apply [V04](../../VALUATION-ACCEPTANCE-166.md#v04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
