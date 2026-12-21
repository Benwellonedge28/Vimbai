# File companion: Cargo.toml

**Exact source:** [rust/crates/domains/audit/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/Cargo.toml)

**Git blob:** `ffe26145399d0197d53a3752071dacb1358ea927` · 383 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


# Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/domains/audit/Cargo.toml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/audit/Cargo.toml). Start at the pinned review anchor **package**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

# Invariants

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep independent provenance. A matching result does not establish eligibility, completeness or assurance.

Observed pinned source `rust/crates/domains/audit/Cargo.toml:11` (`vimbai_store = { path = "../../adapters/database" }`): Audit depends on the database adapter and Common; the pinned manifest has no other domain-service dependencies.

Reconciliation rule: Retain the adapter boundary for audit engagement and evidence records. A dependency declaration is not proof of evidence completeness; a report on an engagement must identify its independent evidence population rather than derive assurance from a successful database read.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/domains/audit/Cargo.toml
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

File-specific proposed acceptance (NotRun): Given a populated synthetic engagement with a missing evidence record and a successful store read, the review fixture returns an incomplete evidence population rather than a completed assurance conclusion. Verify manifest dependency scope and no ledger mutation in the test.

Validate syntax plus one unsupported version or missing required value without applying a partial change. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0941 · rust/crates/domains/audit/Cargo.toml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/audit/Cargo.toml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/audit/Cargo.toml.md)

Source Git blob: ffe26145399d0197d53a3752071dacb1358ea927. Companion SHA-256: 58d8274e84c56ff3a9b9642e71119ac0a00075687aa66a774628f5d48622bf83.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/audit/Cargo.toml): vimbai_service_audit. Review type: configuration or data. Static source verified; runtime NotRun.

### Review anchors

- [package, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/audit/Cargo.toml#L1)
- [dependencies, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/audit/Cargo.toml#L9)

### Implementation boundary

**Preserve:** Keep independent provenance. A matching result does not establish eligibility, completeness or assurance.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Compare exact source cut and independent owner evidence; missing coverage is explicit. Verify stored artifact and current disclosure separately from generation or job signals.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
