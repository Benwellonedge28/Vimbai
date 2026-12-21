# Ownership

This file owns the jurisdiction context contract for Receivables `foundation`. The planned target `src/foundation/jurisdiction_context.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 459.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Stable debtor, customer account, invoice and obligation identities differ. A quote, draft invoice or paused subscription does not create an open receivable; once eligible, preserve original due basis, exact currency and source revision. Issuance and recognition are independently qualified. Carry jurisdiction context with the exact named foundation record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Retain supplied jurisdiction, temporal context and edition as opaque qualified references.

# Integration

```text
issued documents and qualified source owner decisions
   ↓
jurisdiction context
   ↓
scoped open-item register
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible jurisdiction context work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnissuedSource`, `ScopeMismatch`, `DuplicateObligation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DebtorId`, `OpenItemId`, `BookScope`, `SourceRef`, `SourceRevision`, `DuePeriod`, `Currency`, `Amount`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A receivable recorded with edition J1 retains that basis after J2 is published; the record cannot infer legality.

Apply [A](../../RECEIVABLES-ACCEPTANCE-158.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
