# bank_feed_prefix_http.rs design contract

**Contract:** TRUST10-005 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/bank_feed_prefix_http.rs). Pinned source sampled (1eda90de98642b26982ce8deb685456b07fc8fd7). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Verify routing binds tenant and connector prefix to canonical provider identity.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

UnknownBankFeedRoute prevents fallback. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-005-A1

Two fixture providers share local ID; invalid prefix causes no writes. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 112: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/apps/api-server/tests/bank_feed_prefix_http.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/bank_feed_prefix_http.rs). Start at the pinned review anchor **fn call**, line 17; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/api-server/tests/bank_feed_prefix_http.rs:124` (`the_root_and_the_statistics_answer_at_the_prefix`): The baseline exercises the published address and its statistics response.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

Transport and tenant-scoped routing must preserve original source namespace. A successful response or matching reference cannot qualify an independent Book.

Reconciliation rule: Published address and returned statistics do not establish completeness of independently accepted financial observations.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/tests/bank_feed_prefix_http.rs
   ↓
qualified view or downstream adapter
```

# Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

# Determinism

Canonicalize fixture ordering and clock inputs; concurrent assertions must not depend on scheduling order.

# Resource safety

Bound fixture construction, isolation and expected owner readback; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

# Serialization

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

File-specific proposed acceptance (NotRun): A synthetic statistics response shows two observed rows; a third missing outcome is retained as unknown, not asserted complete.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.

BK05: two Book scopes with identical provider references remain isolated. Proposed fixture; NotRun.


---

[Original pinned companion retained verbatim above.]

---

# F0477 · rust/apps/api-server/tests/bank_feed_prefix_http.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/bank_feed_prefix_http.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/bank_feed_prefix_http.rs.md)

Source Git blob: 1eda90de98642b26982ce8deb685456b07fc8fd7. Companion SHA-256: f26835d64ac123ee7a0b19dbf1c8720875416972d1df31a39a95b4a84e86ab25.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn call, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/bank_feed_prefix_http.rs#L17)
- [fn a_connection_is_created_listed_and_deleted_at_the_prefix, L46](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/bank_feed_prefix_http.rs#L46)
- [fn a_rule_is_created_and_listed_at_the_prefix, L90](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/bank_feed_prefix_http.rs#L90)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
