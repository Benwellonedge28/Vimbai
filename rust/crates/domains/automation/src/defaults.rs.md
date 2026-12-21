# defaults.rs design contract

**Contract:** TRUST7-056 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/src/defaults.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Version schedule and settings defaults but never infer entitlements.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AutomationDefaultNotAuthorized remains inactive. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-056-A1

Daily default is off without independent Book permission. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/automation/src/defaults.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/defaults.rs). Start at the pinned review anchor **fn task**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/domains/automation/src/defaults.rs:8` (`fn task(`): Default task metadata is created through a dedicated task descriptor function.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: A default task record retains its template identity and source edition independently of user-owned configured tasks; existence of a default descriptor is not a completed run.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/domains/automation/src/defaults.rs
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

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

# Testing

File-specific proposed acceptance (NotRun): Synthetic default template T and local task D share display label; metadata review keeps template versus registered task distinct with execution unavailable.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0948 · rust/crates/domains/automation/src/defaults.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/defaults.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/defaults.rs.md)

Source Git blob: 1c04177b0919dde36c6a628e1d04faa0cc8e7404. Companion SHA-256: 6719349df2b3862d9f93fea4b617ccd62234dfdd18930b010ca3aae41f9a801c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/Cargo.toml): vimbai_automation. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn task, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/defaults.rs#L8)
- [fn default_tasks, L35](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/defaults.rs#L35)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


---

## Candidate 113: planned canonical flat-root migration design

# Ownership

This file owns the defaults module surface contract for Automation `defaults`. The planned target `src/defaults/mod.rs` appears in the [pinned master](../AUTOMATION-DESIGN.md) at corrected source line 1784 (1792 identifies the separate templates facade).

Future planned module rust/crates/domains/automation/src/defaults/mod.rs represented here in existing flat source companion; no parallel root or runtime migration. [Pinned master](../AUTOMATION-DESIGN.md) line 1784.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Definitions are data for a closed approved set of internal business actions. No arbitrary scripts or live remote destinations, intrusion, offensive tasks, money movement or executing user-provided code. Defaults do not silently enable actions or grant rights. Keep effects scoped and permission-gated. Expose exact direct child interfaces: `default_catalogue.rs`, `default_configuration.rs`, `default_policy.rs`, `legacy_defaults.rs`, `template_activation.rs`. Separately owned sibling template catalogue dependencies: `src/templates/automation_template.rs`, `src/templates/template_instantiation.rs`, `src/templates/template_parameter.rs`, `src/templates/template_registry.rs`, `src/templates/template_validation.rs`, `src/templates/template_version.rs`, `src/templates/workflow_template.rs`, `src/templates/books/mod.rs`, `src/templates/families/mod.rs`. Importing a module is inert and gives no execution authority. Keep the [existing flat module](defaults.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: The existing flat defaults source remains the only runtime root. Compose only five exact direct default catalogue/legacy/configuration/policy/activation design records; nine separately owned templates descriptors are sibling catalogue dependencies, never implicit enabled tasks. Historical enabled defaults remain legacy evidence only, and future atomic migration needs compatibility and owner review.

# Integration

```text
scoped authorized automation description and qualified capability metadata
   ↓
defaults module surface
   ↓
inert allowed automation definitions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible defaults module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `DefinitionInvalid`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AutomationId`, `BookId`, `DefinitionEdition`, `CapabilityRef`, `Purpose`, `SchemaEdition`, `OwnerApproval`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic default catalogue and template catalogue each contain a shared label with separate editions; direct module manifest names exactly five children and nine sibling references, neither catalogue declares a new task instance or effect. Preserve old caller import path and prior response evidence.

Apply [J](../AUTOMATION-ACCEPTANCE-163.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
