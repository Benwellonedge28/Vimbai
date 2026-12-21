# Ownership

This file owns action receipt reference for Automation.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 1985; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1985 specifies src/evidence/action_receipt_reference.rs.

Required behavior: Reference minimal authorized owner receipt and exact provenance, not raw payload.

Reconciliation rule: An opaque supplied receipt reference remains linked to the original requested action; presence alone is not independent confirmation.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
action receipt reference for Automation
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

Historical named case `WA72-14` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1589.

File-specific proposed acceptance (NotRun): Request A1 has reference R1 without owner outcome; display reference and unverified effect.

WA72-14 (NotRun): Report viewer has access to one Book but checkpoint/evidence links contain protected data from another. Expected: Export authorized minimal scope only. No leakage in error reason, receipts, queues or manifest.


---



### Revision 72: Action Receipt Reference For Automation

**Planned; NotRun.** `src/evidence/action_receipt_reference.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1985.

Reference minimal authorized owner receipt and exact provenance, not raw payload.

Acceptance: WA72-14 (NotRun): Report viewer has access to one Book but checkpoint/evidence links contain protected data from another. Expected: Export authorized minimal scope only. No leakage in error reason, receipts, queues or manifest.


## Reconciled design from prior misplaced companion

<!-- Automation action receipt reference contract; planned design only, no implementation claimed. -->

### Ownership

This file owns the action receipt reference contract for Automation `evidence`. The planned target `src/evidence/action_receipt_reference.rs` appears in the pinned master at source line 1985.

### Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

### Invariants

Commit owned outcome and idempotency state where qualified. Cancellation/timeout is not success or abort. Recover unknown outcome by original ID before repeating or proposing corrective review. Native structured concurrency is bounded and offline scope provisional. For action receipt reference, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status.

### Integration

~~~text
original scoped request and independent durable outcomes
   ↓
Automation action receipt reference contract
   ↓
bounded automation recovery and evidence
~~~

### Scalability

No semantic limit is imposed on eligible action receipt reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `OutcomeUnknown`, `StaleFence`, `OriginalPayloadConflict`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `OriginalOperationId`, `Scope`, `Fence`, `ExpectedRevision`, `SourceSequence`, `ImmutablePayload`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

**Proposed; NotRun.** After committing a synthetic local effect, lose the reply. Reconcile original ID, then record outcome without repeating. Stale writer/fence cannot do work after replacement. Verify the action receipt reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
