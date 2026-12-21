# Ownership

This file owns duplicate effect for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1693](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1693).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1693 specifies src/reconciliation/duplicate_effect.rs.

Required behavior: Different real effects linked to one key require containment and authorized reconciliation, not deletion.

**File-specific invariant:** Duplicate-effect review observation ties original operation to exact evidence identifiers; equal display labels do not establish duplicate effect. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
duplicate effect for Automation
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

WA72-15 (NotRun): A recovery snapshot preserves row counts but swaps token, branch or approval linkage. Expected: Block activation and prove exact owner references, active revisions and custody of the original records.


---



### Revision 72: Duplicate Effect For Automation

**Planned; NotRun.** `src/reconciliation/duplicate_effect.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1693.

Different real effects linked to one key require containment and authorized reconciliation, not deletion.

Acceptance: WA72-15 (NotRun): A recovery snapshot preserves row counts but swaps token, branch or approval linkage. Expected: Block activation and prove exact owner references, active revisions and custody of the original records.

**File-specific proposed acceptance (NotRun):** O1 has R1 and O2 has R2 with same display total; keep both evidence refs, no deduplication or reversal.

Original acceptance trace: `WA72-15`. This is design qualification only; execution and owner acceptance remain NotRun.


## Candidate 124: canonical historical companion reconciliation (NotRun)

Historical recovery-family alias retains exact source operation identity and qualified observed result; canonical reconciliation keeps duplicate/missing evidence as records, not a request to repeat or undo a business effect. The [pinned owner tree](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1693) specifies the single canonical companion. Existing bytes remain intact; these are proposed inert evidence rules, not an operation or runtime migration.

**Proposed file-specific acceptance (NotRun).** O1 observed R1 and R2, O2 observed R3 of same display value. Report distinct evidence references, no effect duplicated or reversed.

### Archived historical semantics retained; proposed only

### Ownership

This file owns the duplicate effect contract for Automation `reconciliation`. The planned target `src/reconciliation/duplicate_effect.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1693.

### Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

### Invariants

Commit owned outcome and idempotency state where qualified. Cancellation/timeout is not success or abort. Recover unknown outcome by original ID before repeating or proposing corrective review. Native structured concurrency is bounded and offline scope provisional. Carry duplicate effect as an explicit reconciliation record within approved scope, keeping planned, acknowledged and independently applied states separate.

### Integration

```text
original scoped request and independent durable outcomes
   ↓
duplicate effect
   ↓
bounded automation recovery and evidence
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

### Scalability

No semantic limit is imposed on eligible duplicate effect work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `OutcomeUnknown`, `StaleFence`, `OriginalPayloadConflict`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `OriginalOperationId`, `Scope`, `Fence`, `ExpectedRevision`, `SourceSequence`, `ImmutablePayload`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [P](../../AUTOMATION-ACCEPTANCE-163.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
