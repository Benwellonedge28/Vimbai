# File companion: Cargo.toml

**Exact source:** [rust/crates/platform/events/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/Cargo.toml)

**Git blob:** `805f8a13b4d7ced031c2d1f2437e928b8f424093` · 663 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/platform/events/Cargo.toml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/Cargo.toml). Start at the pinned review anchor **package**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

# Invariants

Observed pinned source `rust/crates/platform/events/Cargo.toml:2` (`name = "vimbai_service_events"`): The events package declares its own identity for event bus records independently from subscribers.

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Keep original identity and ordering; transport, job result and owner effect are independent.

Reconciliation rule: Retain package graph and event delivery distinction in diagnostics; declaration of a bus package does not qualify delivery or consumer effect.

# Integration

```text
scoped command, original key and immutable request
   ↓
rust/crates/platform/events/Cargo.toml
   ↓
effect owner or authorized recovery reader
```

# Scalability

No semantic limit is imposed on the number of valid operations or size of recoverable history by this design. Existing limits remain visible compatibility behavior; meter in-flight attempts and recovery reads explicitly and report a capacity or incomplete outcome.

# Determinism

Pin normalized configuration bytes and precedence; no guess on unknown required keys.

# Resource safety

Bound bounded validation before allocating or provisioning; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Keep stable retry identity; return a typed conflict on divergent input and Unknown on incomplete evidence.

# Serialization

Preserve native format, comparison rules and approved schema/version. Do not persist secret values in the design.

# Testing

File-specific proposed acceptance (NotRun): Mock package metadata with one event record and no independently observed delivery; package declared, event observed, delivery unresolved.

Validate syntax plus one unsupported version or missing required value without applying a partial change. Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1652 · rust/crates/platform/events/Cargo.toml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/Cargo.toml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/Cargo.toml.md)

Source Git blob: 805f8a13b4d7ced031c2d1f2437e928b8f424093. Companion SHA-256: 7bc0cd5d5fc0fc251ed026500e17db91838df91da7cf47bfb8d048285b33da92.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/Cargo.toml): vimbai_service_events. Review type: configuration or data. Static source verified; runtime NotRun.

### Review anchors

- [package, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/Cargo.toml#L1)
- [dependencies, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/Cargo.toml#L9)

### Implementation boundary

**Preserve:** Keep original identity and ordering; transport, job result and owner effect are independent.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
