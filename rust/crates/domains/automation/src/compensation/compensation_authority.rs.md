# Ownership

This file owns the compensation authority contract for Automation `compensation`. The planned target `src/compensation/compensation_authority.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1583.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1583](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1583).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Commit owned outcome and idempotency state where qualified. Cancellation/timeout is not success or abort. Recover unknown outcome by original ID before repeating or proposing corrective review. Native structured concurrency is bounded and offline scope provisional. Qualify compensation authority against current scoped entitlement, independent roles and immutable payload edition. Stale authorization cannot execute or expose private information.

**File-specific invariant:** Compensation-review evidence is separate from original committed-effect proof and proposed remedy; missing current independent decision evidence remains unresolved, not permission. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
original scoped request and independent durable outcomes
   ↓
compensation authority
   ↓
bounded automation recovery and evidence
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible compensation authority work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Original O1 has historical result ref, proposed remedy C1 lacks decision evidence; retain O1 unchanged and report C1 unresolved, no compensation.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#p`. This is design qualification only; execution and owner acceptance remain NotRun.
