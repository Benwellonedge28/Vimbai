# Ownership

This file owns the verification requirement contract for Public Finance `expenditure_verification`. Planned target `src/expenditure_verification/verification_requirement.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at pinned source line 1320. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Separate budget authority, reservation, commitment, independently accepted goods, approved claim, recognized expense, payment observation and durable posting. Require a verified policy exception for movements beyond qualified commitment. Do not duplicate Budgeting's balance or issue settlement. Verification requirement binds exact original identity, qualified issuer, source decision and revision; conflicting or incomplete evidence remains separately visible.

Distinguish actual acceptance and accounting evidence from a pre-approved spending ceiling; coverage conditions remain explicitly unresolved when primary evidence is missing.

# Integration

```text
scoped obligation and Budgeting reserve evidence
   ↓
verification requirement
   ↓
verified public expenditure decisions
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible verification requirement inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `Overcommitment`, `AuthorityRevoked`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `ExpectedRevision`, `AppropriationId`, `ReservationId`, `ExactAmount`, `Currency`, `AccountingReceipt`, `ExternalSettlementRef`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): For synthetic USD50 claim with budget authorization and an unconfirmed delivery, report authorization only. Accept owner verification for 30 of 50 scope units and keep remaining evidence incomplete.

Original acceptance context: Apply [C](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#c) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
