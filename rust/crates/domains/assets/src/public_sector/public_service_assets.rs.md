<!-- Assets public service assets contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the public service assets contract for Assets `public_sector`. The planned target `src/public_sector/public_service_assets.rs` appears in the pinned master at source line 564.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting; no external dispatch, physical control, or financial effect.

# Invariants

Separate service status and estimated measurement from an independent Posting receipt. Disclosures must be approved and match correct scope and cutoff. For public service assets, bind the public sector record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence.

# Integration

~~~text
verified asset records and scoped Accounting references
   ↓
Assets public service assets contract
   ↓
ledger receipt qualification and authorized reporting
~~~

# Scalability

No semantic limit is imposed on eligible public service assets work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PostingUnresolved`, `ScopeDenied`, `EditionMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_revision`, `evidence_ref`, `recognition_ref`, `posting_receipt_ref`, `cutoff`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A physically accepted asset and matching journal text have no durable receipt. It appears in the asset register, not as a confirmed posting. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped public service assets evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
