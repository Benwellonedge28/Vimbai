# Ownership

This file owns the permission binding contract for Equity `security`. The planned target `src/security/permission_binding.rs` appears in the [pinned master](../../EQUITY-DESIGN.md) at source line 1229.

Exact owning design pin: [rust/crates/domains/equity/EQUITY-DESIGN.md:1229](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/equity/EQUITY-DESIGN.md#L1229).

# Does not own

This file does not own legal rulings, Book grants, payment execution, Accounting recognition, ledger posting or custody.

# Invariants

Financial recognition and tax determinations remain separately owned and require evidence. Reports preserve cutoff and do not turn proposed or legacy states into verified values. For permission binding, bind the security record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence.

**File-specific invariant:** Permission binding metadata preserves opaque original decision reference and related action edition without evaluating access or issuing grant.

# Integration

```text
verified register facts and scoped review
   ↓
permission binding
   ↓
Accounting, Ledger Services receipt lookup and authorized views
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible permission binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PostingUnknown`, `PolicyUnqualified`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `register_event_ref`, `recognition_ref`, `posting_receipt_ref`, `report_revision`, `scope_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [E04](../../EQUITY-ACCEPTANCE-171.md#e04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two synthetic permission-reference rows share action label but distinct register revisions; reader retains both pointers and no new grant or action.

Original acceptance trace: `rust/crates/domains/equity/EQUITY-ACCEPTANCE-171.md#e04`. This is design qualification only; execution and owner acceptance remain NotRun.
