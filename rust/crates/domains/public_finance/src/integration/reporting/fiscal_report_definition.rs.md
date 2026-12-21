<!-- Public_Finance fiscal report definition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the fiscal report definition contract for Public Finance `integration/reporting`. Planned target `src/integration/reporting/fiscal_report_definition.rs` appears in the pinned master at source line 3201. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

A handoff preserves authoritative source identity and its current lifecycle without duplicating owner state. Do not equate a reference with permission or a response with a verified durable effect. Reporting controls document issue and delivery; generation creates no fiscal authority. Attach fiscal report definition to the qualified integration / reporting record and keep its issuer, authority context and evidentiary status explicit.

# Integration

~~~text
approved fiscal dataset and definition
   ↓
Public_Finance fiscal report definition contract
   ↓
report generation and publication
~~~

# Scalability

No semantic limit is imposed on eligible fiscal report definition inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnqualified`, `AuthorityMismatch`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `BookId`, `SourceOwner`, `SourceRef`, `Revision`, `Currency`, `EffectivePeriod`, `AuthorityReceipt`, `EvidenceStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** In a fixture an approval and a budget reservation exist but no eligible verified posting has occurred. Cross-crate output preserves each separate state; only independently backed receipts may qualify the associated effect. Separate synthetic fixture: Fictional internal ledger-and-evidence records only, with no release or execution: Start a pinned fiscal report definition read, then revoke the synthetic Book grant before the next page. Subsequent output contains no protected values and is not labelled complete.
