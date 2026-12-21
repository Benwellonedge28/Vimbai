# Ownership

This file owns the expired authority verification fixture for Budgeting `tests/security`. The planned target `tests/security/expired_authority.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at source line 3476.

Exact owning design pin: [rust/crates/domains/budgeting/BUDGETING-DESIGN.md:3476](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L3476).

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. Use an isolated scoped fixture for expired authority. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

**File-specific invariant:** File-specific design boundary preserves proposed fixture distinguishes historical review pointer and current budget edition with missing supplied result, no authority evaluation. Keep independent original record scope, evidence reference and documentary coverage; a read fixture cannot establish external authority or financial effect.

# Integration

```text
approved scope, policy and source results
   ↓
expired authority
   ↓
qualified control review and owner ports
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible expired authority work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [J](../../BUDGETING-ACCEPTANCE-154.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Given synthetic budget E2 and earlier review pointer E1, assert historical evidence retained and current qualification unresolved, no appropriation.

Original acceptance trace: `rust/crates/domains/budgeting/BUDGETING-ACCEPTANCE-154.md#j`. This is design qualification only; execution and owner acceptance remain NotRun.
