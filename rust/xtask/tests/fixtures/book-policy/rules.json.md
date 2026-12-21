# File companion: rules.json

**Exact source:** [rust/xtask/tests/fixtures/book-policy/rules.json](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/fixtures/book-policy/rules.json)

**Git blob:** `b28e2133c62b88209096bd54af78a9b89bab360e` · 1966 bytes · mode `100644`

**Profile and scope:** Rust policy fixture. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Candidate 121: source-bound reconciliation (NotRun)

Pinned evidence: [rust/xtask/tests/fixtures/book-policy/rules.json](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/xtask/tests/fixtures/book-policy/rules.json#L23). Pinned fixture declares progress_fields independently of protected labels, default source paths and legacy exception records.

Reconciliation rule: The static fixture schema must distinguish the expected progress response field inventory from Book-owned accounting policy labels; fixture entries do not set a runtime accounting chart or authorization.

File-specific proposed acceptance (NotRun): In isolated synthetic fixture metadata, compare a response field list containing an expected nested field with one in which that field is absent; report the difference without changing any Book, accounting policy, fixture in production, or response schema.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns verification fixture and assertions in [`rust/xtask/tests/fixtures/book-policy/rules.json`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/fixtures/book-policy/rules.json). Start at the pinned review anchor **first non-blank line; semantic anchor review needed**, line 1; an anchor is not a verified runtime effect.

## Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture.

## Invariants

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

## Integration

```text
qualified upstream component input
   ↓
rust/xtask/tests/fixtures/book-policy/rules.json
   ↓
declared downstream component or operator
```

## Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

## Determinism

Canonicalize fixture ordering and clock inputs; concurrent assertions must not depend on scheduling order.

## Resource safety

Bound fixture construction, isolation and expected owner readback; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

## Serialization

Use test-only data and deterministic fixture encoding; do not change production serialization.

## Testing

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1751 · rust/xtask/tests/fixtures/book-policy/rules.json

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/fixtures/book-policy/rules.json) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/fixtures/book-policy/rules.json.md)

Source Git blob: b28e2133c62b88209096bd54af78a9b89bab360e. Companion SHA-256: c5c58955efbe2ec64adf6e8ba378efa471e38d568efb54e3016489fd600a382e.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: test. Static source verified; runtime NotRun.

#### Review anchors

- [first non-blank line; semantic anchor review needed, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/fixtures/book-policy/rules.json#L1)

#### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
