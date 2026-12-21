# handler.rs design contract

**Contract:** TRUST7-059 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/src/handler.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Select registered exact action version and owner under admitted scope and capability.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AutomationHandlerUnavailable avoids fallback. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-059-A1

Similar unknown action shape invokes zero handlers. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/automation/src/handler.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/handler.rs). Start at the pinned review anchor **struct ActionRequest**, line 22; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/domains/automation/src/handler.rs:22` (`struct ActionRequest<'a> {`): Automation handler declares an action request record distinct from actual action result evidence.

Revision 40 source observation at 2187ba166dcc (blob 35ff8ad5f6ffad6ae3d8a8d4a9cd2870281f9567): ActionRequest reference is a string formed by joining run ID and step ID; handler refusal is a String.

Proposed protected behavior: Use framed composite effect key and typed refused, deferred, unknown and committed results; lookup original effect after uncertain adapter result.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Historical administrative request descriptors preserve original run and step references independently of any separately supplied handler outcome or downstream effect receipt.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/domains/automation/src/handler.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Versioned scoped identifiers and revisions; encode operation identity, attempt identity and proof type separately. Preserve missing and unknown states without materializing protected payloads in logs.

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

# Testing

File-specific proposed acceptance (NotRun): Synthetic request Q has step reference S and no returned outcome; display request Q only, handler completion and external effect unresolved.

Proposed acceptance IDs RQ02, RQ07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0951 · rust/crates/domains/automation/src/handler.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/handler.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/handler.rs.md)

Source Git blob: 35ff8ad5f6ffad6ae3d8a8d4a9cd2870281f9567. Companion SHA-256: 170112ff0ce956e23fe2493d01799bd8ae0a2afea1d65636747a8d4680d1c4ac.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/Cargo.toml): vimbai_automation. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct ActionRequest, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/handler.rs#L22)
- [fn reference, L35](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/handler.rs#L35)
- [fn setting, L40](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/handler.rs#L40)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


## Candidate 121: future-split facade boundary (NotRun)

This future interface catalogue names handler contracts, request/response and operation-reference metadata, declared capability descriptors, typed lack of capability, error and reconciliation evidence and legacy representation. It neither invokes a handler nor changes current flat handler.rs; the active module and existing APIs remain unchanged.

Exact direct children from the [owner master](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1094): action_request.rs, action_response.rs, execution_receipt.rs, handler_capabilities.rs, handler_context.rs, handler_error.rs, handler_registry.rs, legacy/mod.rs, no_actions.rs, operation_reference.rs, reconciliation_request.rs, reconciliation_response.rs, step_handler.rs.

**Proposed file-specific acceptance (NotRun).** A fake handler profile H1 declares no actions; a response record with Accepted label is not an independent effect result. The catalogue retains distinct no_actions, action_response and execution_receipt child categories; no action is initiated.

### Archived future module semantics retained; proposed only

### Ownership

This file owns the handler module surface contract for Automation `handler`. The future planned target `src/handler/mod.rs` appears in the [pinned master](../AUTOMATION-DESIGN.md) at source line 1094.

### Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

### Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. Expose mapped local interfaces: `action_request.rs`, `action_response.rs`, `execution_receipt.rs`, `handler_capabilities.rs`, `handler_context.rs`, `handler_error.rs`, `handler_registry.rs`, `legacy/`, `no_actions.rs`, `operation_reference.rs`, `reconciliation_request.rs`, `reconciliation_response.rs`, `step_handler.rs`. Importing a module is inert and gives no execution authority. Keep the [existing flat module](handler.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
handler module surface
   ↓
observed step execution and independent owner outcome
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

### Scalability

No semantic limit is imposed on eligible handler module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ActionUnqualified`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `OperationId`, `TaskId`, `Scope`, `RunId`, `CapabilityEdition`, `ExpectedRevision`, `OwnerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [N](../AUTOMATION-ACCEPTANCE-163.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
