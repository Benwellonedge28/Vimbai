# Ownership

This file owns the corrective action reference contract for Public Finance `legislative_oversight`. Planned target `src/legislative_oversight/corrective_action_reference.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 2850. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Inspection references and controls do not prove independent assurance; signed approval, economic occurrence, current authorization and ledger commitment require separate evidence. No legal determination implied by conformance reporting. Use the versioned qualified corrective action reference; same names across institutions, periods or sources cannot imply equivalence or override historical interpretation.

Keep an oversight finding and a source-owned remediation action separately identified; completion requires distinct evidence.

# Integration

```text
authorized oversight and source evidence
   ↓
corrective action reference
   ↓
independent audit and scrutiny review
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible corrective action reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `CoverageUnproved`, `ReceiptMismatch`, `ReviewRequired`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `MandateRef`, `Scope`, `SourceRevision`, `ControlRef`, `ApprovalReceipt`, `PostingReceipt`, `CoverageStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Finding F7 links action A1 marked planned; the report shows open remediation and cannot infer completion from the finding's approved status.

Apply [N](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#n) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
