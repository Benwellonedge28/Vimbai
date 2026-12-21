# File companion: accounting-standards.json

**Exact source:** [rust/crates/domains/accounting/assets/accounting-standards.json](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/assets/accounting-standards.json)

**Git blob:** `1dfb0d3deb2859b3f62a5c95454cfd7fc843b4b5` · 15954 bytes · mode `100644`

**Profile and scope:** Rust registry/configuration. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/domains/accounting/assets/accounting-standards.json`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/assets/accounting-standards.json). Start at the pinned review anchor **first non-blank line; semantic anchor review needed**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

# Invariants

Observed pinned source `rust/crates/domains/accounting/assets/accounting-standards.json:12` (`"requirement_code": "IFRS_15",`): The catalogue data includes an explicit standard requirement code as a field in an individual data entry.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Keep stock, custody, availability, cost and money independent; no physical issue inferred from an observation.

Reconciliation rule: Keep requirement record identifier and source catalogue edition separate from label and observed applicability; a stored catalogue entry does not itself establish governing accounting policy.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/domains/accounting/assets/accounting-standards.json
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

File-specific proposed acceptance (NotRun): Read two synthetic requirement entries with identical category labels and different codes; preserve both codes and no applicability result unless independently supplied.

Validate syntax plus one unsupported version or missing required value without applying a partial change. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0876 · rust/crates/domains/accounting/assets/accounting-standards.json

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/assets/accounting-standards.json) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/assets/accounting-standards.json.md)

Source Git blob: 1dfb0d3deb2859b3f62a5c95454cfd7fc843b4b5. Companion SHA-256: 231facee6c257eb9cbaf23c48950f0cc9e1ebd24dffa738078284b45d7e1a281.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/Cargo.toml): vimbai_service_accounting. Review type: configuration or data. Static source verified; runtime NotRun.

### Review anchors

- [first non-blank line; semantic anchor review needed, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/assets/accounting-standards.json#L1)

### Implementation boundary

**Preserve:** Keep stock, custody, availability, cost and money independent; no physical issue inferred from an observation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
