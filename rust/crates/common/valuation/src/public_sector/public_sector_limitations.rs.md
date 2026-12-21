# Ownership

This file owns the public sector limitations contract for Valuation `public_sector`. The planned target `src/public_sector/public_sector_limitations.rs` appears in the [pinned master](../../VALUATION-DESIGN.md) at pinned source line 881.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Apply the basis appropriate to the unit of account. These are financial records only: no biological methods, operational control or extraction guidance. Avoid conflating market quote, carrying amount and recoverability. For public sector limitations, bind the public sector record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Where policy or evidence prevents valuation, record the explicit declared limitation and preserve the original source state rather than fabricating a complete numeric measurement.

# Integration

```text
qualified business records and financial model assumptions
   ↓
public sector limitations
   ↓
asset measurement review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible public sector limitations work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedAssetBasis`, `UnqualifiedCondition`, `AmountIncomparable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_class`, `measurement_basis`, `condition_evidence_ref`, `as_of`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare unavailable evidence, policy prohibits monetary valuation, and explicitly qualified zero in three synthetic requests. Return three distinct outcomes with no inferred conversion or posting.

Shared acceptance context: Apply [V04](../../VALUATION-ACCEPTANCE-166.md#v04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
