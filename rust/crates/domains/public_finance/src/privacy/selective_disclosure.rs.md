# Ownership

This file owns the selective disclosure contract for Public Finance `privacy`. Planned target `src/privacy/selective_disclosure.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 3676. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Disclosure, consultation, approval, issue and delivery are separate states. Revalidate audience for each export and suppress private details according to policy. Publishing a proposed budget does not enact it. Check current purpose, audience and disclosure policy for selective disclosure; separate authorized publicly releasable aggregates from protected supporting records.

An authorized summary references the exact approved edition and purpose; missing current permission cannot reveal protected source data.

# Integration

```text
authorized publication input and scoped records
   ↓
selective disclosure
   ↓
qualified disclosures and civic review
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible selective disclosure inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `DisclosureDenied`, `AudienceChanged`, `DeliveryUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SnapshotId`, `Edition`, `AudienceRef`, `DisclosurePolicy`, `SourceEvidence`, `ApprovalRef`, `DeliveryReceipt`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Reader A can view an approved aggregate report; reader B without scoped permission receives no supporting record or private participant fields.

Apply [P](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#p) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
