# Ownership

This file owns the integration module surface contract for Public Finance `integration`. Planned target `src/integration/mod.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 3135. No Rust crate exists here at this pin.

Exact repository placement verified against pinned master line 3135; planned design only, not implementation evidence.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

A handoff preserves authoritative source identity and its current lifecycle without duplicating owner state. Do not equate a reference with permission or a response with a verified durable effect. Expose these declared child interfaces: `accounting/`, `analytics/`, `assets/`, `audit/`, `automation/`, `budgeting/`, `compatibility.rs`, `compliance/`, `contract_version.rs`, `contracts/`, `departmental/`, `environmental/`, `equity/`, `failure_semantics.rs`, `human_resources/`, `insurance/`, `investment/`, `ledger/`, `liabilities/`, `operation_identity.rs`, `ownership/`, `payables/`, `payroll/`, `pensions/`, `procurement/`, `projects/`, `purchases/`, `receivables/`, `reporting/`, `risk/`, `security/`, `taxation/`, `treasury/`, `workflow/`. Importing them does not grant fiscal authority or perform an effect.

Reconciliation rule: Compatibility and contract edition are independent of acknowledged or confirmed fiscal effects; an unknown result retains the original operation ID. Exact direct children: operation_identity.rs, contract_version.rs, failure_semantics.rs, compatibility.rs.

# Integration

```text
qualified source domain facts
   ↓
integration module surface
   ↓
scoped fiscal consumer or independent owner
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible integration module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnqualified`, `AuthorityMismatch`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `BookId`, `SourceOwner`, `SourceRef`, `Revision`, `Currency`, `EffectivePeriod`, `AuthorityReceipt`, `EvidenceStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): An office-supplies report has a compatible schema and transport receipt but no owner acceptance. Preserve original pending operation and do not change committed expenditure.

Apply [T](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#t) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
