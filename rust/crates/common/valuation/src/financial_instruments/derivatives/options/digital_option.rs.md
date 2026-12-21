# Ownership

This file owns the digital option contract for Valuation `financial_instruments/derivatives/options`. The planned target `src/financial_instruments/derivatives/options/digital_option.rs` appears in the [pinned master](../../../../VALUATION-DESIGN.md) at pinned source line 688.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Apply the basis appropriate to the unit of account. These are financial records only: no biological methods, operational control or extraction guidance. Avoid conflating market quote, carrying amount and recoverability. For digital option, bind the financial instruments / derivatives / options record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Use the declared strict/inclusive threshold rule and payout units; outcome from a synthetic terminal value is not a payment receipt.

# Integration

```text
qualified business records and financial model assumptions
   ↓
digital option
   ↓
asset measurement review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible digital option work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedAssetBasis`, `UnqualifiedCondition`, `AmountIncomparable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_class`, `measurement_basis`, `condition_evidence_ref`, `as_of`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): For synthetic payout USD10 at or above strike 100, terminal value 100 qualifies only under the inclusive rule. A strict-above contract at 100 specifies zero payout, not missing data.

Shared acceptance context: Apply [V04](../../../../VALUATION-ACCEPTANCE-166.md#v04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
