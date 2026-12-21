# File companion: Cargo.toml

**Exact source:** [rust/crates/adapters/gateway/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/gateway/Cargo.toml)

**Git blob:** `102eca92ccae6d9e118f2f98cac9bc05eed0f414` · 476 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/adapters/gateway/Cargo.toml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/Cargo.toml). Start at the pinned review anchor **package**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

# Invariants

Observed pinned source `rust/crates/adapters/gateway/Cargo.toml:13` (`sso = { package = "vimbai_sso", path = "../../platform/identity" }`): Gateway manifest references the existing Identity package as an explicitly named dependency.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

Reconciliation rule: Keep administrative route diagnostics independent of Identity record ownership, avoiding duplicate authoritative identity data in the adapter.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/adapters/gateway/Cargo.toml
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Pin normalized configuration bytes and precedence; no guess on unknown required keys.

# Resource safety

Bound bounded validation before allocating or provisioning; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Preserve native format, comparison rules and approved schema/version. Do not persist secret values in the design.

# Testing

File-specific proposed acceptance (NotRun): Synthetic manifest introduces a second identity record owner; review flags competing authority without creating a new account or granting permission.

Validate syntax plus one unsupported version or missing required value without applying a partial change. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0650 · rust/crates/adapters/gateway/Cargo.toml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/Cargo.toml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/Cargo.toml.md)

Source Git blob: 102eca92ccae6d9e118f2f98cac9bc05eed0f414. Companion SHA-256: 3e22def21137851ea56a130e2eadbb6987d59c94d12ddb0d35cb3c6a41e536ea.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/Cargo.toml): vimbai_gateway. Review type: configuration or data. Static source verified; runtime NotRun.

### Review anchors

- [package, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/Cargo.toml#L1)
- [dependencies, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/Cargo.toml#L9)

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
