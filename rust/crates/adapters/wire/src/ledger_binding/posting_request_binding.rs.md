# Ownership

This file owns the posting request binding contract for Wire `ledger_binding`. The planned target `src/ledger_binding/posting_request_binding.rs` appears in the [pinned master](../../WIRE-DESIGN.md) at source line 2063.

Exact owning design pin: [rust/crates/adapters/wire/WIRE-DESIGN.md:2063](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/wire/WIRE-DESIGN.md#L2063).

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Round-trip exact value, currency, scale and presence; null, missing, unknown and zero are distinct. Receipt references require owner verification, not a wire success status. For posting request binding, distinguish proposed, scoped, qualified and applied states. Require independently owned evidence for effects, not a transport or predictor label.

**File-specific invariant:** Posting request wire metadata preserves original proposed-record reference and exact supplied amount and currency separately from evidence of owner commitment.

# Integration

```text
exact Common types and approved owner evidence
   ↓
posting request binding
   ↓
financial representation and validated readers
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible posting request binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PrecisionUnsupported`, `UnitMismatch`, `ReceiptUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `exact_decimal`, `currency`, `quantity_unit`, `presence_kind`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [W02](../../WIRE-ACCEPTANCE-173.md#w02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Round-trip inert request Q1 with amount 12.30, explicit currency label and status Draft, compared with Q2 of same amount and supplied owner outcome Unknown; retain distinct statuses without creating or submitting any posting.

Original acceptance trace: `rust/crates/adapters/wire/WIRE-ACCEPTANCE-173.md#w02`. This is design qualification only; execution and owner acceptance remain NotRun.
