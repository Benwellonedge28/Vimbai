# Ownership

This file owns the compensation module surface contract for Automation `compensation`. The planned target `src/compensation/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1578.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1578](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1578).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Commit owned outcome and idempotency state where qualified. Cancellation/timeout is not success or abort. Recover unknown outcome by original ID before repeating or proposing corrective review. Native structured concurrency is bounded and offline scope provisional. Expose mapped local interfaces: `compensation_action.rs`, `compensation_authority.rs`, `compensation_dependency.rs`, `compensation_execution.rs`, `compensation_failure.rs`, `compensation_plan.rs`, `compensation_policy.rs`, `compensation_receipt.rs`, `compensation_review.rs`, `irreversible_effect.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly compensation_action.rs, compensation_authority.rs, compensation_dependency.rs, compensation_execution.rs, compensation_failure.rs, compensation_plan.rs, compensation_policy.rs, compensation_receipt.rs, compensation_review.rs, irreversible_effect.rs. Compensation catalogue retains original and remedy evidence references separately without actual undo or permission. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `compensation_action.rs.md`, `compensation_authority.rs.md`, `compensation_dependency.rs.md`, `compensation_execution.rs.md`, `compensation_failure.rs.md`, `compensation_plan.rs.md`, `compensation_policy.rs.md`, `compensation_receipt.rs.md`, `compensation_review.rs.md`, `irreversible_effect.rs.md`.

# Integration

```text
original scoped request and independent durable outcomes
   ↓
compensation module surface
   ↓
bounded automation recovery and evidence
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible compensation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `OriginalPayloadConflict`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `Fence`, `ExpectedRevision`, `SourceSequence`, `ImmutablePayload`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P](../../AUTOMATION-ACCEPTANCE-163.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Original O1 historical result, remedy C1 lacks receipt. Preserve both, no reversal.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#p`. This is design qualification only; execution and owner acceptance remain NotRun.
