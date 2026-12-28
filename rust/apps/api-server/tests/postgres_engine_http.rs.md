# postgres_engine_http.rs design contract

## As built, 2026-12-26

`a_pay_run_posted_by_many_at_once_is_one_entry_in_postgres`: six requests post the same approved pay run at once. One journal entry results, and the run
names it. Everything below is the earlier design.

**Contract:** TRUST9-013 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/postgres_engine_http.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify configured real provider and scoped restart behavior explicitly, no fake substitution.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PostgresProfileUnavailable yields no ready qualification. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-013-A1

Invalid required backend prevents readiness; supported real restart preserves receipt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 112: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/apps/api-server/tests/postgres_engine_http.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/postgres_engine_http.rs). Start at the pinned review anchor **fn database**, line 26; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/api-server/tests/postgres_engine_http.rs:130` (`a_book_records_its_own_sequence_in_postgres`): The existing fixture checks Book-specific sequence records in its Postgres harness.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

Reconciliation rule: A sequence observation retains its original Book and record identity; sequence comparison cannot establish semantic equivalence or completeness across Books.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/tests/postgres_engine_http.rs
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

File-specific proposed acceptance (NotRun): Two synthetic Books each report sequence 4; keep both distinct and do not merge or infer accepted cross-Book records.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0570 · rust/apps/api-server/tests/postgres_engine_http.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/postgres_engine_http.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/postgres_engine_http.rs.md)

Source Git blob: 5f5465842e590d0dbf57cfd189256b09ad130e70. Companion SHA-256: 24a6d4d8e25edb0c554f4dd4437d704954f0c75875a4eb321922e297da4e5c76.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn database, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/postgres_engine_http.rs#L26)
- [fn call, L30](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/postgres_engine_http.rs#L30)
- [fn a_rule, L61](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/postgres_engine_http.rs#L61)

Local test declarations located: 3; not executed by this card.

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
