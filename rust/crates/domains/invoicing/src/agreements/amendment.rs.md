# Ownership

This file owns the amendment contract for Invoicing `agreements`. The planned target `src/agreements/amendment.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 1184.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Keep draft, quote, proforma, issued invoice and business acceptance separate. Bind numbering to authorized scope and original issuance key. Frozen issued lines, amount/currency and IDs never silently change; amendments are append-only. Carry amendment with the exact named agreements record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Bind change to original agreement and expected edition; earlier issued invoices remain immutable and effective terms start only on scoped owner approval.

# Integration

```text
qualified customer, exact source lines and authorized issuance
   ↓
amendment
   ↓
immutable issued invoice and document views
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible amendment work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IssuanceDenied`, `NumberConflict`, `LineEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `CustomerId`, `BookScope`, `Edition`, `NumberingSeries`, `LineId`, `Amount`, `Currency`, `AuthorityRef`, `IssuedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Approved r3 increases unit price in July; June issue remains at r2 and a rejected r4 draft alters neither. An identically named agreement cannot apply this change.

Shared acceptance context: Apply [K](../../INVOICING-ACCEPTANCE-159.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
