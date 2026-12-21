# Ownership

This file owns the legal / insolvency module surface contract for Receivables `legal/insolvency`. The planned target `src/legal/insolvency/mod.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 1829.

Exact repository placement verified against [pinned master](../../../RECEIVABLES-DESIGN.md) line 1829 for `rust/crates/domains/receivables/src/legal/insolvency/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Promises and draft arrangements do not equal receipt or recognition. Disputed and protected balances are visible only in authorized scope, never silently re-aged. This boundary records case evidence only, with no automated outreach, collection enforcement or legal determination. Expose declared child interfaces: `claim_priority_binding.rs`, `claim_resolution.rs`, `claim_submission_binding.rs`, `creditor_claim_reference.rs`, `distribution_receivable.rs`, `insolvency_case_binding.rs`, `insolvency_recovery.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: insolvency descriptor reader preserves external proceeding reference and edition as observation, not legal advice or recognition; direct owner interfaces are exactly insolvency_case_binding.rs, creditor_claim_reference.rs, claim_submission_binding.rs, claim_priority_binding.rs, distribution_receivable.rs, insolvency_recovery.rs, claim_resolution.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `claim_priority_binding.rs.md`, `claim_resolution.rs.md`, `claim_submission_binding.rs.md`, `creditor_claim_reference.rs.md`, `distribution_receivable.rs.md`, `insolvency_case_binding.rs.md`, `insolvency_recovery.rs.md`.

# Integration

```text
qualified due dates, resolved disputes and human-approved case evidence
   ↓
legal / insolvency module surface
   ↓
account ageing and supervised collection review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible legal / insolvency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CaseRestricted`, `UnderDispute`, `ArrangementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OpenItemId`, `DatedTerms`, `CaseRef`, `AsOf`, `DisputeStatus`, `PromiseRef`, `ReviewReceipt`, `Amount`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two hypothetical proceeding records share case label A but differ original references and dates; reader lists both without altering debt.

Case trace: [e](../../../RECEIVABLES-ACCEPTANCE-158.md#e).

Apply [E](../../../RECEIVABLES-ACCEPTANCE-158.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
