<!-- Public_Finance open budget exchange contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the open budget exchange contract for Public Finance `interoperability/formats`. Planned target `src/interoperability/formats/open_budget_exchange.rs` appears in the pinned master at source line 3728. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Disclosure, consultation, approval, issue and delivery are separate states. Revalidate audience for each export and suppress private details according to policy. Publishing a proposed budget does not enact it. Attach open budget exchange to the qualified interoperability / formats record and keep its issuer, authority context and evidentiary status explicit.

# Integration

~~~text
authorized publication input and scoped records
   ↓
Public_Finance open budget exchange contract
   ↓
qualified disclosures and civic review
~~~

# Scalability

No semantic limit is imposed on eligible open budget exchange inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `DisclosureDenied`, `AudienceChanged`, `DeliveryUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SnapshotId`, `Edition`, `AudienceRef`, `DisclosurePolicy`, `SourceEvidence`, `ApprovalRef`, `DeliveryReceipt`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** A citizen budget renders from a draft aggregate without donor details. No authorization is created. A revoked recipient cannot retrieve an old export and an issued report is not delivered until independent evidence exists. Separate synthetic fixture: Fictional internal ledger-and-evidence records only, with no release or execution: Keep the numeric values equal but substitute the scoped open budget exchange evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
