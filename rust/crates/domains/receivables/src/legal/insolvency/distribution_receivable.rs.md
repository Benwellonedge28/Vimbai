# Ownership

This file owns the distribution receivable contract for Receivables `legal/insolvency`. The planned target `src/legal/insolvency/distribution_receivable.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 1834.

Exact planned location: [pinned master](../../../RECEIVABLES-DESIGN.md) line 1834; design only, not implementation or execution evidence.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Promises and draft arrangements do not equal receipt or recognition. Disputed and protected balances are visible only in authorized scope, never silently re-aged. This boundary records case evidence only, with no automated outreach, collection enforcement or legal determination. Carry distribution receivable with the exact named legal / insolvency record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Reconciliation rule: A distribution estimate is individually identified and does not imply an independently verified received amount.

# Integration

```text
qualified due dates, resolved disputes and human-approved case evidence
   ↓
distribution receivable
   ↓
account ageing and supervised collection review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible distribution receivable work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CaseRestricted`, `UnderDispute`, `ArrangementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OpenItemId`, `DatedTerms`, `CaseRef`, `AsOf`, `DisputeStatus`, `PromiseRef`, `ReviewReceipt`, `Amount`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Estimate E1 equals 20 units while no receipt exists; retain 20 estimated and actual unknown.

Apply [E](../../../RECEIVABLES-ACCEPTANCE-158.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
