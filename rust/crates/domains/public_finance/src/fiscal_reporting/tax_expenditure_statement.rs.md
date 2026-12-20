<!-- Public_Finance tax expenditure statement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax expenditure statement contract for Public Finance `fiscal_reporting`. Planned target `src/fiscal_reporting/tax_expenditure_statement.rs` appears in the pinned master at source line 2759. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Disclosure, consultation, approval, issue and delivery are separate states. Revalidate audience for each export and suppress private details according to policy. Publishing a proposed budget does not enact it. Attach tax expenditure statement to the qualified fiscal reporting record and keep its issuer, authority context and evidentiary status explicit.

# Integration

~~~text
authorized publication input and scoped records
   ↓
Public_Finance tax expenditure statement contract
   ↓
qualified disclosures and civic review
~~~

# Scalability

No semantic limit is imposed on eligible tax expenditure statement inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `DisclosureDenied`, `AudienceChanged`, `DeliveryUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SnapshotId`, `Edition`, `AudienceRef`, `DisclosurePolicy`, `SourceEvidence`, `ApprovalRef`, `DeliveryReceipt`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** A citizen budget renders from a draft aggregate without donor details. No authorization is created. A revoked recipient cannot retrieve an old export and an issued report is not delivered until independent evidence exists. Separate synthetic fixture: Fictional internal ledger-and-evidence records only, with no release or execution: For tax expenditure statement, compare a qualified closed snapshot to the same amounts from a later edition containing pending evidence. The earlier edition cannot acquire later evidence or label it an actual.
