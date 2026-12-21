# Ownership

This file owns the segregation of duties contract for Public Finance `security`. Planned target `src/security/segregation_of_duties.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 3653. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/public_finance/PUBLIC-FINANCE-DESIGN.md:3653](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/public_finance/PUBLIC-FINANCE-DESIGN.md#L3653).

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Disclosure, consultation, approval, issue and delivery are separate states. Revalidate audience for each export and suppress private details according to policy. Publishing a proposed budget does not enact it. Attach segregation of duties to the qualified security record and keep its issuer, authority context and evidentiary status explicit.

**File-specific invariant:** File-specific design boundary preserves supplied independent role-review pointer metadata tied to exact fiscal request, not determination or spending approval. Keep independent original record scope, evidence reference and documentary coverage; a read fixture cannot establish external authority or financial effect.

# Integration

```text
authorized publication input and scoped records
   ↓
segregation of duties
   ↓
qualified disclosures and civic review
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible segregation of duties inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `DisclosureDenied`, `AudienceChanged`, `DeliveryUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SnapshotId`, `Edition`, `AudienceRef`, `DisclosurePolicy`, `SourceEvidence`, `ApprovalRef`, `DeliveryReceipt`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [P](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#p) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock fiscal review descriptors share label but cite different roles and original editions; one result missing. Reader reports coverage, no spending action.

Original acceptance trace: `rust/crates/domains/public_finance/PUBLIC-FINANCE-ACCEPTANCE-152.md#p`. This is design qualification only; execution and owner acceptance remain NotRun.
