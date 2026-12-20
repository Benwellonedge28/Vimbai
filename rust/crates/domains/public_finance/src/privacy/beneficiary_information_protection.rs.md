<!-- Beneficiary Information Protection scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the beneficiary information protection contract for Public Finance `privacy`. Planned target `src/privacy/beneficiary_information_protection.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 3669. No Rust crate exists here at this pin. The pinned owner design declares `src/privacy/beneficiary_information_protection.rs` at line 3669.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Disclosure, consultation, approval, issue and delivery are separate states. Revalidate audience for each export and suppress private details according to policy. Publishing a proposed budget does not enact it. Attach beneficiary information protection to the qualified privacy record and keep its issuer, authority context and evidentiary status explicit.

# Integration

~~~text
authorized publication input and scoped records
   ↓
Beneficiary Information Protection scoped contract
   ↓
qualified disclosures and civic review
~~~

# Scalability

No semantic limit is imposed on eligible beneficiary information protection inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `DisclosureDenied`, `AudienceChanged`, `DeliveryUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SnapshotId`, `Edition`, `AudienceRef`, `DisclosurePolicy`, `SourceEvidence`, `ApprovalRef`, `DeliveryReceipt`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A citizen budget renders from a draft aggregate without donor details. No authorization is created. A revoked recipient cannot retrieve an old export and an issued report is not delivered until independent evidence exists. File-specific observation to verify: Attach beneficiary information protection to the qualified privacy record and keep its issuer, authority context and evidentiary status explicit. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
