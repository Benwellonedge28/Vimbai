<!-- Public_Finance spending authority reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the spending authority reference contract for Public Finance `integration/procurement`. Planned target `src/integration/procurement/spending_authority_reference.rs` appears in the pinned master at source line 3156. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

A handoff preserves authoritative source identity and its current lifecycle without duplicating owner state. Do not equate a reference with permission or a response with a verified durable effect. Procurement owns selection and award; funds availability does not place an order. Qualify spending authority reference against enactment, scoped purpose, fiscal period and current decision rights. Mere linkage, historical approval and workflow state cannot authorize a new effect.

# Integration

~~~text
qualified scoped award and commitments
   ↓
Public_Finance spending authority reference contract
   ↓
procurement governance
~~~

# Scalability

No semantic limit is imposed on eligible spending authority reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnqualified`, `AuthorityMismatch`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `BookId`, `SourceOwner`, `SourceRef`, `Revision`, `Currency`, `EffectivePeriod`, `AuthorityReceipt`, `EvidenceStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** In a fixture an approval and a budget reservation exist but no eligible verified posting has occurred. Cross-crate output preserves each separate state; only independently backed receipts may qualify the associated effect. Separate synthetic fixture: Fictional internal ledger-and-evidence records only, with no release or execution: Reuse the display label of spending authority reference on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.
