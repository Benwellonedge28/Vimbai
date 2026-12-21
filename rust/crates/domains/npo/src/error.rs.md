# Ownership

This file owns the error contract for Npo `src`. The planned target `src/error.rs` appears in the [pinned master](../NPO-DESIGN.md) at source line 2637.

Exact owning design pin: [rust/crates/domains/npo/NPO-DESIGN.md:2637](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/npo/NPO-DESIGN.md#L2637).

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

Organisation status and membership do not grant platform permissions or prove jurisdictional status. Require separate delegation and effective version. For error, pin the src record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state.

**File-specific invariant:** File-specific design boundary preserves typed outcome metadata retains original programme/record ID and explicit unavailable/unknown versus supplied error status. Keep independent original record scope, evidence reference and documentary coverage; a read fixture cannot establish external authority or financial effect.

# Integration

```text
authorized organisation charter, membership and tenant facts
   ↓
error
   ↓
NPO registry and duty review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `ApprovalStale`, `OrganisationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `organisation_id`, `charter_edition`, `committee_scope`, `approval_ref`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [N01](../NPO-ACCEPTANCE-165.md#n01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two dummy error descriptors share display text but different original assistance record IDs and one missing outcome pointer. Reader preserves statuses, no action.

Original acceptance trace: `rust/crates/domains/npo/NPO-ACCEPTANCE-165.md#n01`. This is design qualification only; execution and owner acceptance remain NotRun.
