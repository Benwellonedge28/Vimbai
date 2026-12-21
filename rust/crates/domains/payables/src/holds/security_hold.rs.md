# Ownership

This file owns the security hold contract for Payables `holds`. The planned target `src/holds/security_hold.rs` appears in the [pinned master](../../PAYABLES-DESIGN.md) at pinned source line 1578.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants.

# Invariants

Append immutable correction against original; do not overwrite issued bill, assume tax applicability or infer actual refund or penalty. Hold/dispute affects eligibility under policy, not a fictional reduction. Preserve date/currency and versioned treatment. Carry security hold with the exact named holds record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Record externally supplied hold identity, cause class, effective dates and release authority without freezing funds, editing issued invoices, or asserting that a release itself authorizes payment.

# Integration

```text
original issued document and independently approved changes
   ↓
security hold
   ↓
reviewed corrections and contractual timing
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible security hold work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AdjustmentUnapproved`, `OriginalMissing`, `EffectiveDateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `OriginalSourceRef`, `Revision`, `AdjustmentRef`, `Amount`, `Currency`, `EffectivePeriod`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Link approved internal review hold H1 to unchanged synthetic bill B1. Release notice targeting B2 leaves H1 active. Matching administrative release marks H1 ended but creates no payment or journal.

Original acceptance context: Apply [E](../../PAYABLES-ACCEPTANCE-159.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
