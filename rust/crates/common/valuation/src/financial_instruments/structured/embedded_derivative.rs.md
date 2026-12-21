# Ownership

This file owns the embedded derivative contract for Valuation `financial_instruments/structured`. The planned target `src/financial_instruments/structured/embedded_derivative.rs` appears in the [pinned master](../../../VALUATION-DESIGN.md) at pinned source line 713.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Apply the basis appropriate to the unit of account. These are financial records only: no biological methods, operational control or extraction guidance. Avoid conflating market quote, carrying amount and recoverability. For embedded derivative, bind the financial instruments / structured record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Record modeled host and embedded component assumptions individually; component decomposition does not establish accounting bifurcation or posting.

# Integration

```text
qualified business records and financial model assumptions
   ↓
embedded derivative
   ↓
asset measurement review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible embedded derivative work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedAssetBasis`, `UnqualifiedCondition`, `AmountIncomparable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_class`, `measurement_basis`, `condition_evidence_ref`, `as_of`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Produce synthetic host estimate USD90 and component USD10 under the same basis. Remove the component's qualifying model and do not present USD100 as a fully qualified decomposition.

Shared acceptance context: Apply [V04](../../../VALUATION-ACCEPTANCE-166.md#v04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
