# OpenAPI ownership attribution tests

Pinned source: [rust/xtask/tests/openapi_owners.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/openapi_owners.rs). Git blob `c84ec2dc89ec673af8f4c80157b7372e7c1f3b3e`.

**Observed at the pin.** Checks actual owner/crate/domain, handler-local attribution, mixed prefix disagreement, deterministic majority/tie and calculator mapping.

**Implementation and preservation contract.** Preserve disagreement even when presentation assigns majority owner; no authorization inferred from grouping.

**Acceptance and floor.** Mixed-owner group is surfaced, not resolved by alphabetical tie alone; known calculator door maps correctly.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/xtask/tests/openapi_owners.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/openapi_owners.rs). Start at the pinned review anchor **fn root**, line 13; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/tests/openapi_owners.rs:76` (`fn a_prefix_two_domains_answer_is_reported_not_settled() {`): The owner test explicitly checks two candidate domains for a prefix remain ambiguous.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: A static owner report must retain both candidate owners and route method, without first-match attribution.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/tests/openapi_owners.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Canonicalize fixture ordering and clock inputs; concurrent assertions must not depend on scheduling order.

# Resource safety

Bound fixture construction, isolation and expected owner readback; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

File-specific proposed acceptance (NotRun): Provide two mock owner declarations over one route prefix and differing domain identities; assert unresolved ambiguity includes both rather than selecting a winner.

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1756 · rust/xtask/tests/openapi_owners.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/openapi_owners.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/openapi_owners.rs.md)

Source Git blob: c84ec2dc89ec673af8f4c80157b7372e7c1f3b3e. Companion SHA-256: 86981437095de6eca41d48858031649c2b52211ce47cf5185113ae5bdbbe2662.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn root, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/openapi_owners.rs#L13)
- [fn no_address_is_left_without_an_owner, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/openapi_owners.rs#L18)
- [fn every_owner_names_a_crate_that_exists_and_a_domain_written_down_somewhere, L37](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/openapi_owners.rs#L37)

Local test declarations located: 8; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
