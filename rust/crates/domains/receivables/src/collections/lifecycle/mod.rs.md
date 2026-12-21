# Ownership

This file owns the collections / lifecycle module surface contract for Receivables `collections/lifecycle`. The planned target `src/collections/lifecycle/mod.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at pinned source line 1396.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Promises and draft arrangements do not equal receipt or recognition. Disputed and protected balances are visible only in authorized scope, never silently re-aged. This boundary records case evidence only, with no automated outreach, collection enforcement or legal determination. Expose declared child interfaces: `case_assignment.rs`, `case_closure.rs`, `case_opening.rs`, `case_reactivation.rs`, `case_resolution.rs`, `case_suspension.rs`. Import is inert and cannot approve or move money.

The lifecycle surface must expose revised case state and financial status independently, including on repeated transitions.

# Integration

```text
qualified due dates, resolved disputes and human-approved case evidence
   ↓
collections / lifecycle module surface
   ↓
account ageing and supervised collection review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible collections / lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CaseRestricted`, `UnderDispute`, `ArrangementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OpenItemId`, `DatedTerms`, `CaseRef`, `AsOf`, `DisputeStatus`, `PromiseRef`, `ReviewReceipt`, `Amount`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Open, suspend and replay suspension on a case with USD 100 due. Show one suspension at one revision and continue to show the debt open at 100.

Original acceptance context: Apply [E](../../../RECEIVABLES-ACCEPTANCE-158.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
