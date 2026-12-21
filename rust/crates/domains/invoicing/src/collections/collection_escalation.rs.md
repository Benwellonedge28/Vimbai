# Ownership

This file owns the collection escalation contract for Invoicing `collections`. The planned target `src/collections/collection_escalation.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 1540.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Observation, external settlement, application, updated invoice status and durable posting must track separate evidence. Preserve applied plus unapplied amount and original identity; overpayment is classified separately under approved policy; no collecting or charging. Carry collection escalation with the exact named collections record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Represent owner-configured administrative escalation status separately from triggering external contact or changing collection/legal outcomes.

# Integration

```text
qualified observed receipts, actual allocation and independent Accounting evidence
   ↓
collection escalation
   ↓
invoice subledger and posting review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible collection escalation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `AllocationConflict`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `ReceiptId`, `ApplicationId`, `OperationId`, `Currency`, `Applied`, `Unapplied`, `PostingReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An overdue proposed amount and classified escalation level may be shown but produce no outgoing dispatch. A pending dispute leaves status held according to accepted policy.

Shared acceptance context: Apply [N](../../INVOICING-ACCEPTANCE-159.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
