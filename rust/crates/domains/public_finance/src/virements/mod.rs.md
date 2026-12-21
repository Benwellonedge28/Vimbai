# Ownership

This file owns the virements module surface contract for Public Finance `virements`. Planned target `src/virements/mod.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 1178. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/public_finance/PUBLIC-FINANCE-DESIGN.md:1178](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/public_finance/PUBLIC-FINANCE-DESIGN.md#L1178).

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Qualify authority and releases within fund, purpose, currency, period and enacted limit. Supplementary budgets and transfers of authority preserve old revisions and cannot expand or revive expired powers without evidence. Budgeting alone owns consumption and remaining quantities. Expose these declared child interfaces: `budget_movement_receipt.rs`, `cross_vote_transfer.rs`, `destination_appropriation_reference.rs`, `protected_expenditure.rs`, `reconciliation.rs`, `source_appropriation_reference.rs`, `transfer_authority.rs`, `transfer_restrictions.rs`, `virement_approval.rs`, `virement_request.rs`, `within_vote_transfer.rs`. Importing them does not grant fiscal authority or perform an effect.

**File-specific invariant:** Inert owner-local facade preserves original reallocation proposal, source/destination vote and supplied independent review/outcome references; no actual reallocation. Import changes no financial or authority state. Exact direct Rust planned child contracts: virement_request.rs, source_appropriation_reference.rs, destination_appropriation_reference.rs, transfer_authority.rs, transfer_restrictions.rs, protected_expenditure.rs, cross_vote_transfer.rs, within_vote_transfer.rs, virement_approval.rs, budget_movement_receipt.rs, reconciliation.rs. Direct owner-local child contracts: `budget_movement_receipt.rs.md`, `cross_vote_transfer.rs.md`, `destination_appropriation_reference.rs.md`, `protected_expenditure.rs.md`, `reconciliation.rs.md`, `source_appropriation_reference.rs.md`, `transfer_authority.rs.md`, `transfer_restrictions.rs.md`, `virement_approval.rs.md`, `virement_request.rs.md`, `within_vote_transfer.rs.md`.

# Integration

```text
enacted budget and approved fiscal changes
   ↓
virements module surface
   ↓
Budgeting authority and spending controls
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible virements module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `AuthorityUnavailable`, `LimitExceeded`, `PurposeMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AuthorityId`, `AuthorityRevision`, `FiscalPeriod`, `BookId`, `FundId`, `PurposeId`, `Currency`, `AuthorizedAmount`, `ValidUntil`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [B](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#b) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock virement records share amount but different original vote IDs and one lacks accepted result pointer. Reader preserves statuses without transfer.

Original acceptance trace: `rust/crates/domains/public_finance/PUBLIC-FINANCE-ACCEPTANCE-152.md#b`. This is design qualification only; execution and owner acceptance remain NotRun.
