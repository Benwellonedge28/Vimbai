# Ownership

This file owns the automation contract verification fixture for Budgeting `tests/integration`. The planned target `tests/integration/automation_contract.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3492.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. Use an isolated scoped fixture for automation contract. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

Scheduling and dispatch of a budget check do not prove execution or authorization to change budget capacity. Apply owner effects only once per approved operation keyed to the exact input.

# Integration

```text
approved scope, policy and source results
   ↓
automation contract
   ↓
qualified control review and owner ports
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible automation contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Send mock scheduled check A1 with approved scope, record transport acknowledgment only, and keep Budgeting unchanged. Then supply one qualified execution result; duplicate delivery must neither increment capacity nor emit a second owner event.

Shared acceptance context: Apply [J](../../BUDGETING-ACCEPTANCE-154.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
