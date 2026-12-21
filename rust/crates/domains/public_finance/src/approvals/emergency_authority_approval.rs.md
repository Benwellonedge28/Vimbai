# Ownership

This file owns the emergency authority approval contract for Public Finance `approvals`. Planned target `src/approvals/emergency_authority_approval.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 3094. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Separate budget authority, reservation, commitment, independently accepted goods, approved claim, recognized expense, payment observation and durable posting. Require a verified policy exception for movements beyond qualified commitment. Do not duplicate Budgeting's balance or issue settlement. Qualify emergency authority approval against enactment, scoped purpose, fiscal period and current decision rights. Mere linkage, historical approval and workflow state cannot authorize a new effect.

# Integration

```text
scoped obligation and Budgeting reserve evidence
   ↓
emergency authority approval
   ↓
verified public expenditure decisions
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible emergency authority approval inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `Overcommitment`, `AuthorityRevoked`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `ExpectedRevision`, `AppropriationId`, `ReservationId`, `ExactAmount`, `Currency`, `AccountingReceipt`, `ExternalSettlementRef`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [C](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#c) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

Pinned [owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/public_finance/PUBLIC-FINANCE-DESIGN.md#L3094); the target implementation file is planned, not present. The archive originally cites Case C for conservation. Keep it for that check; Case D below adds the missing owner-specific expiry and purpose check.

Extend [D](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#d) using only isolated synthetic data.

Given a synthetic emergency instrument scoped to one purpose and a fixed expiry, accept eligible evidence for that purpose before expiry and reject the same amount for a different purpose or at/after expiry under the fixture policy. Keep the earlier authorized record and unaffected reservations unchanged. Case D verifies purpose and expiry; the original Case C remains a separate conservation check.

Record input revisions, observed result and independent owner effects. **NotRun.**
