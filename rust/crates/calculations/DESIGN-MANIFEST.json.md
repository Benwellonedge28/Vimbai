# File companion: DESIGN-MANIFEST.json

**Exact source:** [rust/crates/calculations/DESIGN-MANIFEST.json](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/DESIGN-MANIFEST.json)

**Git blob:** `28ec1190cc3ddeffd39817a67978b3e9c51dab59` · 32873 bytes · mode `100644`

**Profile and scope:** Rust registry/configuration. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/calculations/DESIGN-MANIFEST.json`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/DESIGN-MANIFEST.json). Start at the pinned review anchor **first non-blank line; semantic anchor review needed**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

# Invariants

Observed pinned source `rust/crates/calculations/DESIGN-MANIFEST.json:2` (`"baseline": "ba0466dca2a0e33d60f482d6bab25210bc2128e7",`): The calculations design manifest records one baseline identifier separately from its per-path file digest mapping.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Treat baseline and every referenced file digest as distinct provenance, preserving mismatches as explicit stale entries rather than declaring current readiness from historical manifest identity.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/DESIGN-MANIFEST.json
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

File-specific proposed acceptance (NotRun): Given an isolated mock manifest with baseline B, files A and C, and changed A bytes, preserve B, report A digest mismatch and C individually verified, not whole-manifest qualification.

Validate syntax plus one unsupported version or missing required value without applying a partial change. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0664 · rust/crates/calculations/DESIGN-MANIFEST.json

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/DESIGN-MANIFEST.json) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/DESIGN-MANIFEST.json.md)

Source Git blob: 28ec1190cc3ddeffd39817a67978b3e9c51dab59. Companion SHA-256: 98103e7cbbff5d530f15c0de977563a889596b69fe4ec6b5776fe101df7dc2f0.

Review type: configuration or data. Static source verified; runtime NotRun.

### Review anchors

- [first non-blank line; semantic anchor review needed, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/DESIGN-MANIFEST.json#L1)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
