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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/automation/src/defaults.rs` to the master-planned future façade `rust/crates/domains/automation/src/defaults/mod.rs` (master `rust/crates/domains/automation/AUTOMATION-DESIGN.md:1784`). The current flat module remains the single active implementation. Current source SHA-256: `618af00081fee4965c2a6ad7eab2a95670e57ad3e2af1c195421e6692396338f`, predecessor design SHA-256: `e6a3b640364482bf023e79cace0ffc9b16cd385e8256a95ae15db7fd3d9f09b7`. The current owner contract describes: Version schedule and settings defaults but never infer entitlements.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 5 of 5 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `defaults.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `default_tasks` (L35).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
defaults flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`default_catalogue.rs.md`](defaults/default_catalogue.rs.md) (SHA-256 `0918f10cc7ebd8f82872c851f3f071c19d0ab7895c22ca8986393359ae672a49`).
- [`default_configuration.rs.md`](defaults/default_configuration.rs.md) (SHA-256 `b3b66371da7576f8d087fa4a4619a524d9776e6625019ca626b8abcadd3e451c`).
- [`default_policy.rs.md`](defaults/default_policy.rs.md) (SHA-256 `4939f3c1a2724d578ce82d27ba0362b8b6a977f52b353bb67fb89b29d62580a5`).
- [`legacy_defaults.rs.md`](defaults/legacy_defaults.rs.md) (SHA-256 `f8d756e9474da934874accd7a2183e24c81eced4ff30c237e7e3b3c4294689cd`).
- [`template_activation.rs.md`](defaults/template_activation.rs.md) (SHA-256 `6d1b5d801203ca81807639493f4f0eda512f8d05804c372482436a5b83cf5205`).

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

**Proposed EXT142-FACADE-4524 (NotRun).** Compare the pinned `default_tasks` declaration at source line 35 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: No local test function was identified by the source inventory; trace existing consumers and test targets before cutover. No source migration, build, or runtime acceptance was performed.
