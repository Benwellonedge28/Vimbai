<!-- Public_Finance appropriation control requirement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the appropriation control requirement contract for Public Finance `controls`. Planned target `src/controls/appropriation_control_requirement.rs` appears in the pinned master at source line 3065. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Separate budget authority, reservation, commitment, independently accepted goods, approved claim, recognized expense, payment observation and durable posting. Require a verified policy exception for movements beyond qualified commitment. Do not duplicate Budgeting's balance or issue settlement. Appropriation control requirement is denominated and bounded by its authoritative fiscal revision; qualify exact values and sign conventions without introducing a separate balance engine.

# Integration

~~~text
scoped obligation and Budgeting reserve evidence
   ↓
Public_Finance appropriation control requirement contract
   ↓
verified public expenditure decisions
~~~

# Scalability

No semantic limit is imposed on eligible appropriation control requirement inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `Overcommitment`, `AuthorityRevoked`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `ExpectedRevision`, `AppropriationId`, `ReservationId`, `ExactAmount`, `Currency`, `AccountingReceipt`, `ExternalSettlementRef`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** With USD 100 authority and USD 70 already committed, a new USD 40 reservation is declined. For an eligible USD 30 spend drawn from the initial commitment, proposed outcome moves USD 30 from committed to spent; availability remains USD 30. Retry changes neither amount. Separate synthetic fixture: Fictional internal ledger-and-evidence records only, with no release or execution: Keep the numeric values equal but substitute the scoped appropriation control requirement evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
