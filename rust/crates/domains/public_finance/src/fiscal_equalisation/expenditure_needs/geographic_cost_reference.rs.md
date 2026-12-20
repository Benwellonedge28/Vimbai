<!-- Public_Finance geographic cost reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the geographic cost reference contract for Public Finance `fiscal_equalisation/expenditure_needs`. Planned target `src/fiscal_equalisation/expenditure_needs/geographic_cost_reference.rs` appears in the pinned master at source line 1628. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Track donor restriction, allocation and receipt independently by both authorities. A grant award or outgoing instruction does not show money reached the recipient. Allocation conserves exact total plus explicit unassigned amount in one currency and does not execute transfers. Use the versioned qualified geographic cost reference; same names across institutions, periods or sources cannot imply equivalence or override historical interpretation.

# Integration

~~~text
qualified fund terms and intergovernmental evidence
   ↓
Public_Finance geographic cost reference contract
   ↓
fund-control and receiving authority review
~~~

# Scalability

No semantic limit is imposed on eligible geographic cost reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EligibilityUnproved`, `CounterpartyUnverified`, `AllocationMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `FundId`, `SourceGovId`, `DestinationGovId`, `Currency`, `EligibilityRef`, `AllocatorEdition`, `ApprovalRef`, `ReceiptRef`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** A USD 100 restricted grant allocates USD 60 and USD 30 to two eligible programmes; USD 10 remains unassigned. Without recipient evidence the outgoing USD 60 stays unconfirmed and cannot be recorded as received. Separate synthetic fixture: Fictional internal ledger-and-evidence records only, with no release or execution: Reuse the display label of geographic cost reference on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.
