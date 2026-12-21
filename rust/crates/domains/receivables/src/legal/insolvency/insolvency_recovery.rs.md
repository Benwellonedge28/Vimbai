# Ownership

This file owns the insolvency recovery contract for Receivables `legal/insolvency`. The planned target `src/legal/insolvency/insolvency_recovery.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 1835.

Exact planned location: [pinned master](../../../RECEIVABLES-DESIGN.md) line 1835; design only, not implementation or execution evidence.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Promises and draft arrangements do not equal receipt or recognition. Disputed and protected balances are visible only in authorized scope, never silently re-aged. This boundary records case evidence only, with no automated outreach, collection enforcement or legal determination. For insolvency recovery, compare original scoped operation and immutable payload, then reconcile actual persisted effects before retry. Timeout and request acceptance cannot certify completion.

Reconciliation rule: Recovery observations refer to original claim IDs and cannot replace outstanding records without owner evidence.

# Integration

```text
qualified due dates, resolved disputes and human-approved case evidence
   ↓
insolvency recovery
   ↓
account ageing and supervised collection review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible insolvency recovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CaseRestricted`, `UnderDispute`, `ArrangementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OpenItemId`, `DatedTerms`, `CaseRef`, `AsOf`, `DisputeStatus`, `PromiseRef`, `ReviewReceipt`, `Amount`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic recovery R1 observed for claim A; claim B with same amount remains distinct and unchanged.

Apply [E](../../../RECEIVABLES-ACCEPTANCE-158.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
