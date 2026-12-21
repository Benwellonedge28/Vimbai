# Ownership

This file owns the approvals / methods module surface contract for Automation `approvals/methods`. The planned target `src/approvals/methods/mod.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 1366.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1366](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1366).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Exact scoped payload, current grant and current approved human decision required for protected effects. No implicit delegation from schedule, notification or runtime. A dry-run or planned communication sends nothing. Denial does not leak actor/record existence. Expose mapped local interfaces: `parallel_approval.rs`, `quorum_approval.rs`, `segregation_of_duties.rs`, `sequential_approval.rs`, `single_approval.rs`, `threshold_approval.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly parallel_approval.rs, quorum_approval.rs, segregation_of_duties.rs, sequential_approval.rs, single_approval.rs, threshold_approval.rs. Declared review-method taxonomy remains separate from historical decision evidence. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `parallel_approval.rs.md`, `quorum_approval.rs.md`, `segregation_of_duties.rs.md`, `sequential_approval.rs.md`, `single_approval.rs.md`, `threshold_approval.rs.md`.

# Integration

```text
current owned permission and human decision evidence
   ↓
approvals / methods module surface
   ↓
reviewed scoped action admission
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible approvals / methods module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalExpired`, `ScopeDenied`, `PayloadChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ApprovalId`, `Scope`, `IntentRevision`, `ActorRef`, `PolicyEdition`, `Expiry`, `ReviewReceipt`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M](../../../AUTOMATION-ACCEPTANCE-163.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Single and threshold model labels remain distinct; no review finalized.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#m`. This is design qualification only; execution and owner acceptance remain NotRun.
