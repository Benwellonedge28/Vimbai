<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `appropriation_mapping.rs`, `budget_mapping.rs`, `compatibility.rs`, `debt_mapping.rs`, `expenditure_mapping.rs`, `export_validation.rs`, `fiscal_statistics_mapping.rs`, `fund_mapping.rs`, `import_validation.rs`, `institutional_mapping.rs`, `programme_mapping.rs`, `revenue_mapping.rs`, `transfer_mapping.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 3713.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Disclosure, consultation, approval, issue and delivery are separate states. Revalidate audience for each export and suppress private details according to policy. Publishing a proposed budget does not enact it. Expose these declared child interfaces: `appropriation_mapping.rs`, `budget_mapping.rs`, `compatibility.rs`, `debt_mapping.rs`, `expenditure_mapping.rs`, `export_validation.rs`, `fiscal_statistics_mapping.rs`, `formats/`, `fund_mapping.rs`, `import_validation.rs`, `institutional_mapping.rs`, `programme_mapping.rs`, `revenue_mapping.rs`, `transfer_mapping.rs`. Importing them does not grant fiscal authority or perform an effect. Expose each previously verified child interface only in its declared role: `appropriation_mapping.rs`, `budget_mapping.rs`, `compatibility.rs`, `debt_mapping.rs`, `expenditure_mapping.rs`, `export_validation.rs`, `fiscal_statistics_mapping.rs`, `fund_mapping.rs`, `import_validation.rs`, `institutional_mapping.rs`, `programme_mapping.rs`, `revenue_mapping.rs`, `transfer_mapping.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized publication input and scoped records
   ↓
Src Interoperability module boundary
   ↓
qualified disclosures and civic review
~~~

# Scalability

No semantic limit is imposed on eligible interoperability module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `DisclosureDenied`, `AudienceChanged`, `DeliveryUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SnapshotId`, `Edition`, `AudienceRef`, `DisclosurePolicy`, `SourceEvidence`, `ApprovalRef`, `DeliveryReceipt`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A citizen budget renders from a draft aggregate without donor details. No authorization is created. A revoked recipient cannot retrieve an old export and an issued report is not delivered until independent evidence exists. In a synthetic composition fixture, import each previously qualified child (`appropriation_mapping.rs`, `budget_mapping.rs`, `compatibility.rs`, `debt_mapping.rs`, `expenditure_mapping.rs`, `export_validation.rs`, `fiscal_statistics_mapping.rs`, `fund_mapping.rs`, `import_validation.rs`, `institutional_mapping.rs`, `programme_mapping.rs`, `revenue_mapping.rs`, `transfer_mapping.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
