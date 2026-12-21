# Ownership

This file owns the attempt repository contract contract for Webhooks `persistence`. The planned target `src/persistence/attempt_repository_contract.rs` appears in the [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1470.

Exact planned placement: [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1470; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Retry the original scoped identity under configured policy; timeout requires evidence lookup where supported and cannot prove sender failure. Manual replay checks current recipient authority. For attempt repository contract, record the persistence fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: An attempt repository read retains separate attempt ID, original delivery ID and independently supplied outcome.

# Integration

```text
original intent, previous attempt evidence and checkpoint
   ↓
attempt repository contract
   ↓
controlled resumption and review
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible attempt repository contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `DuplicateConflict`, `RevokedDestination`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `delivery_id`, `recipient_scope`, `original_event_id`, `next_attempt_basis`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read synthetic attempts A1/A2 for delivery D1 with one outcome unknown; preserve both attempt records and distinct states.

Apply [W04](../../WEBHOOKS-ACCEPTANCE-169.md#w04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
