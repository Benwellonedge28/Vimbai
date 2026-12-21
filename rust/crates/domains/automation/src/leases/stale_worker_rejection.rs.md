# Ownership

This file owns stale worker rejection for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1475](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1475).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1475 specifies src/leases/stale_worker_rejection.rs.

Required behavior: Reject checkpoint from prior fence, retaining useful owner receipt for reconciling without authorizing old worker.

**File-specific invariant:** Stale-worker review observation stores original worker and lease-revision reference with recorded refusal label, no worker eviction or authority change. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
stale worker rejection for Automation
   ↓
authorised runtime and domain-effect consumer
```

# Scalability

No semantic limit is imposed on qualified workflow instances, occurrences or retained receipts. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, workflow cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, definition and step identity, receipt type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

WA72-02 (NotRun): Two workers race to execute the same occurrence and one later loses its lease. Expected: One logical owner effect; expired worker cannot update the current checkpoint. A lease alone doesn't qualify outcome.


---



### Revision 72: Stale Worker Rejection For Automation

**Planned; NotRun.** `src/leases/stale_worker_rejection.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1475.

Reject checkpoint from prior fence, retaining useful owner receipt for reconciling without authorizing old worker.

Acceptance: WA72-02 (NotRun): Two workers race to execute the same occurrence and one later loses its lease. Expected: One logical owner effect; expired worker cannot update the current checkpoint. A lease alone doesn't qualify outcome.

**File-specific proposed acceptance (NotRun):** W1/v1 mismatch with expected v2, W2/v2 matching metadata. Record mismatch only, no action.

Original acceptance trace: `WA72-02`. This is design qualification only; execution and owner acceptance remain NotRun.


## Candidate 126: canonical historical companion reconciliation (NotRun)

The historical worker alias preserves old and expected lease/worker record revisions and observed failure/refusal classification; canonical lease review record cannot authorize a worker change. The [pinned owner tree](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1475) declares the single canonical companion. Prior bytes remain intact; proposed metadata does not initiate activity.

**Proposed file-specific acceptance (NotRun).** Observed W1/L1 v1 while expected v2: report mismatch, preserve both source refs, no grant, reassignment or effect.

### Archived historical semantics retained; proposed only

### Ownership

This file owns the stale worker rejection contract for Automation `leases`. The planned target `src/leases/stale_worker_rejection.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1475.

### Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

### Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. For stale worker rejection, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status.

### Integration

```text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
stale worker rejection
   ↓
observed step execution and independent owner outcome
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

### Scalability

No semantic limit is imposed on eligible stale worker rejection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ActionUnqualified`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `OperationId`, `TaskId`, `Scope`, `RunId`, `CapabilityEdition`, `ExpectedRevision`, `OwnerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [N](../../AUTOMATION-ACCEPTANCE-163.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
