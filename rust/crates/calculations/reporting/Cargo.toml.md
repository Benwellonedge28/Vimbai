# File companion: Cargo.toml

**Exact source:** [rust/crates/calculations/reporting/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/Cargo.toml)

**Git blob:** `04fc993501caed9689565606ba1917abea3d1318` · 726 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


# Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/calculations/reporting/Cargo.toml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/Cargo.toml). Start at the pinned review anchor **package**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

# Invariants

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Separate input, artifact, approval, publication and delivery. Require comparable owner cuts and currency.

Observed pinned source (line 13, `serde_json = { workspace = true, features = ["preserve_order"] }`): The manifest explicitly enables preserve_order and separately pins the indexmap dependency for the documented toolchain context.

Reconciliation rule: Preserve caller-supplied ordering at the serialization boundary and qualify any dependency upgrade against explicit compatibility evidence rather than assuming identical order.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/reporting/Cargo.toml
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Pin normalized configuration bytes and precedence; no guess on unknown required keys.

# Resource safety

Bound bounded validation before allocating or provisioning; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Preserve native format, comparison rules and approved schema/version. Do not persist secret values in the design.

# Testing

File-specific proposed acceptance (NotRun): Round-trip synthetic sequential keys b, a, c through the JSON adapter; require preserved b, a, c order. Record dependency compatibility as NotRun until an actual supported toolchain build passes.

Validate syntax plus one unsupported version or missing required value without applying a partial change. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0803 · rust/crates/calculations/reporting/Cargo.toml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/Cargo.toml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/Cargo.toml.md)

Source Git blob: 04fc993501caed9689565606ba1917abea3d1318. Companion SHA-256: 86ba2440493a9a3f5563847bfcc82aed99bf23332d47c6743aafb8d10718816f.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/Cargo.toml): vimbai_reporting. Review type: configuration or data. Static source verified; runtime NotRun.

### Review anchors

- [package, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/Cargo.toml#L1)
- [dependencies, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/reporting/Cargo.toml#L9)

### Implementation boundary

**Preserve:** Separate input, artifact, approval, publication and delivery. Require comparable owner cuts and currency.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Compare exact source cut and independent owner evidence; missing coverage is explicit. Verify stored artifact and current disclosure separately from generation or job signals.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
