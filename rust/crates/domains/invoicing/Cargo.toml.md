# File companion: Cargo.toml

**Exact source:** [rust/crates/domains/invoicing/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/Cargo.toml)

**Git blob:** `efaeb535e88a13d4311be80c87f29a0fa9c69a26` · 373 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


# Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/domains/invoicing/Cargo.toml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/invoicing/Cargo.toml). Start at the pinned review anchor **package**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

# Invariants

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Keep observed movement, allocation and durable posting distinct; match immutable scoped IDs, not amounts.

Observed pinned source `rust/crates/domains/invoicing/Cargo.toml:7` (`description = "Invoicing services: what a Book bills for and the plans it bills on."`): The Invoicing package describes Book billing and billing plans; its dependencies are Common, the database adapter and serde_json.

Reconciliation rule: The manifest shall not acquire a settlement or posting dependency merely to report a generated billing document; keep the billing-plan revision and issued invoice edition independently identifiable from payment observations.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/domains/invoicing/Cargo.toml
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

File-specific proposed acceptance (NotRun): Given a synthetic billing plan revision A and an invoice issued from A, change the plan to B before reading the invoice. Expect the issued edition to retain A, with no payment or posting receipt inferred. Inspect the package graph to ensure billing does not import a settlement service for this read.

Validate syntax plus one unsupported version or missing required value without applying a partial change. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F1029 · rust/crates/domains/invoicing/Cargo.toml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/invoicing/Cargo.toml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/invoicing/Cargo.toml.md)

Source Git blob: efaeb535e88a13d4311be80c87f29a0fa9c69a26. Companion SHA-256: ba78dae5799473fd121e858e5a4430f1958e6e767332e9825941221452fb09bb.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/invoicing/Cargo.toml): vimbai_service_invoicing. Review type: configuration or data. Static source verified; runtime NotRun.

### Review anchors

- [package, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/invoicing/Cargo.toml#L1)
- [dependencies, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/invoicing/Cargo.toml#L9)

### Implementation boundary

**Preserve:** Keep observed movement, allocation and durable posting distinct; match immutable scoped IDs, not amounts.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
