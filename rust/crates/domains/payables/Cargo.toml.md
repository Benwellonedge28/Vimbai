# File companion: Cargo.toml

**Exact source:** [rust/crates/domains/payables/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/Cargo.toml)

**Git blob:** `e34f498e044ff1001b0d53dbb9f93e35688b6b34` · 482 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


# Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/domains/payables/Cargo.toml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/payables/Cargo.toml). Start at the pinned review anchor **package**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

# Invariants

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Keep observed movement, allocation and durable posting distinct; match immutable scoped IDs, not amounts.

Observed pinned source `rust/crates/domains/payables/Cargo.toml:7` (`description = "Payables services: the purchases ledger and its control account, and the expenses claimed against it. Every service here owns its own records and shares the store's Book scoping."`): The Payables package description explicitly assigns services their own records under shared Book-scoped storage; dependencies are Common, store and serde_json.

Reconciliation rule: Keep supplier obligation records and control-account reconciliation observations separately identified at the package boundary, using the scoped store rather than introducing cross-domain record ownership. An observed balance agreement may not erase unmatched item identities.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/domains/payables/Cargo.toml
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

File-specific proposed acceptance (NotRun): Construct two synthetic Books with separately identified payable items of equal amounts. In a read-only reconciliation fixture with one Book selected, expect only that Book’s item identities and any unmatched difference; neither a same-amount record in the other Book nor a balance total substitutes for a matched item.

Validate syntax plus one unsupported version or missing required value without applying a partial change. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F1049 · rust/crates/domains/payables/Cargo.toml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/payables/Cargo.toml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/payables/Cargo.toml.md)

Source Git blob: e34f498e044ff1001b0d53dbb9f93e35688b6b34. Companion SHA-256: 988ae790cb340b7a9d3111f308f6bfa29c58aa3e13d385969ba85d7e5ef444cf.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/payables/Cargo.toml): vimbai_service_payables. Review type: configuration or data. Static source verified; runtime NotRun.

### Review anchors

- [package, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/payables/Cargo.toml#L1)
- [dependencies, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/payables/Cargo.toml#L9)

### Implementation boundary

**Preserve:** Keep observed movement, allocation and durable posting distinct; match immutable scoped IDs, not amounts.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
