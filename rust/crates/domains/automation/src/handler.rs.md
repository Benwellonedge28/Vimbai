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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/automation/src/handler.rs` to the master-planned future façade `rust/crates/domains/automation/src/handler/mod.rs` (master `rust/crates/domains/automation/AUTOMATION-DESIGN.md:1094`). The current flat module remains the single active implementation. Current source SHA-256: `07d82b353c568b8db6adbed93c7f6fc4ddaaec877d6075043d871ad81ac19601`, predecessor design SHA-256: `865dd8ddd5a994e32be1d61f9f494d82e9b8e0ebc6a63a0d635a6ade4559b9b9`. The current owner contract describes: Select registered exact action version and owner under admitted scope and capability.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 12 of 12 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `handler.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `ActionRequest` (L22), `reference` (L35), `setting` (L40), `StepHandler` (L51), `NoActions` (L60).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
handler flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`step_handler.rs.md`](handler/step_handler.rs.md) (SHA-256 `9f226e2b61d34c4a15ec27604a07f077bb4641dbc0c6b6505c6a8b6db319bc0a`).
- [`action_request.rs.md`](handler/action_request.rs.md) (SHA-256 `7cde3b8c23ad5c1186924af89c796b1b42495035437e4685c47e293e4f43a106`).
- [`action_response.rs.md`](handler/action_response.rs.md) (SHA-256 `3ca6231541ead9334b31f81840a824b983856be3868f156457afbff7ac715cb3`).
- [`handler_context.rs.md`](handler/handler_context.rs.md) (SHA-256 `1ac85a81f62d4ae42369033f9e78f9e125be08d09719be6ad54517f2a3957e4d`).
- [`handler_registry.rs.md`](handler/handler_registry.rs.md) (SHA-256 `75bb12a4a6b095b9d1b37912796ea7e1d7413fd29ee4d93dfa35c8febf2c92d5`).
- [`handler_capabilities.rs.md`](handler/handler_capabilities.rs.md) (SHA-256 `25d6a28649355fe0e77968f03294620f39c0620740be1138b5b593470b5143b7`).
- [`handler_error.rs.md`](handler/handler_error.rs.md) (SHA-256 `95861ea26fc479106707ed3d9ed1c05136ad6dc3ed1cb6e01dec54afc0b12b30`).
- [`operation_reference.rs.md`](handler/operation_reference.rs.md) (SHA-256 `2f25b639020546e8cf115a60eb06c7adc95b87d63fa76b963e62358cc2070902`).
- [`execution_receipt.rs.md`](handler/execution_receipt.rs.md) (SHA-256 `b5bfc121a061abef5a01bc157a05d4e112877dac9d085364b59ac490fab77852`).
- [`reconciliation_request.rs.md`](handler/reconciliation_request.rs.md) (SHA-256 `bfe134f9ad3833824e6f169b241c2c4b28d821084e2a90c817b46bf06e4587e1`).
- [`reconciliation_response.rs.md`](handler/reconciliation_response.rs.md) (SHA-256 `790742147ffa9bcc27e80cc5d8c17fc8d4af950e6682c42da457e5f60bcb02ce`).
- [`no_actions.rs.md`](handler/no_actions.rs.md) (SHA-256 `5d5e147cb772be8a2079c4410e8dd8d24367dce6dd71c3e09cf526b5d2c10e02`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-4558 (NotRun).** Compare the pinned `ActionRequest` declaration at source line 22 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: No local test function was identified by the source inventory; trace existing consumers and test targets before cutover. No source migration, build, or runtime acceptance was performed.
