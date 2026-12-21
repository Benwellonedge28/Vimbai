# Ownership

This file owns the error contract for Receivables `src`. The planned target `src/error.rs` appears in the [pinned master](../RECEIVABLES-DESIGN.md) at source line 3413.

Exact owning design pin: [rust/crates/domains/receivables/RECEIVABLES-DESIGN.md:3413](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3413).

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Stable debtor, customer account, invoice and obligation identities differ. A quote, draft invoice or paused subscription does not create an open receivable; once eligible, preserve original due basis, exact currency and source revision. Issuance and recognition are independently qualified. Carry error with the exact named src record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

**File-specific invariant:** Error record preserves independently typed source identity, evidence grade and original operation identity without treating missing outcome as posted or rollback.

# Integration

```text
issued documents and qualified source owner decisions
   ↓
error
   ↓
scoped open-item register
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnissuedSource`, `ScopeMismatch`, `DuplicateObligation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DebtorId`, `OpenItemId`, `BookScope`, `SourceRef`, `SourceRevision`, `DuePeriod`, `Currency`, `Amount`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A](../RECEIVABLES-ACCEPTANCE-158.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mocked error records share display text but carry distinct original invoice operation IDs and missing versus known outcome; readout retains both typed states and no retry or balance change.

Original acceptance trace: `rust/crates/domains/receivables/RECEIVABLES-ACCEPTANCE-158.md#a`. This is design qualification only; execution and owner acceptance remain NotRun.
