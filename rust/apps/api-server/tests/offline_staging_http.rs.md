# offline_staging_http.rs design contract

**Contract:** TRUST8-022 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/offline_staging_http.rs). Pinned source sampled (d176a808df69d30e8cf954e9856340c1c79ceb37). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Exercise fault before and after authoritative apply using original scoped intent and captured durable state.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

OfflineStagingConformanceIncomplete without effect oracle. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-022-A1

Database ACK lost after commit resolves original outcome, no duplicate; incomplete staging never publishes. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Independent receipt test dimensions

[Review scope](../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `d176a808df69d30e8cf954e9856340c1c79ceb37`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** API fixture asserts exact host/scope and receipt behavior; a mock alone is not production storage proof.

**Typed input and preconditions:** CandidateDigest, RouteFixture, CurrentGrant, ExpectedEffect, AdapterTelltale.

**Required result:** Keep existing route contracts and add distinct assertions for provisional, signed and durable outcomes.

**Failure/no-effect boundary:** Do not report passing end-to-end from matched mocked HTTP status.

**Acceptance cases (NotRun):**

- B101-16-A: Wrong Book and generation reject without receipt details.
- B101-16-B: Loss after owner acceptance resolves original and writes no second effect in real adapter fixture.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned source-backed: [offline_staging_http.rs](offline_staging_http.rs) line 501. The pinned fixture contains a replay indicator assertion on repeated result metadata, not proof that a new runtime test has passed.

Required invariant: Keep original and repeated observation identities and replay flags distinct from independent owner application counts.

Proposed acceptance (NotRun): Compare inert synthetic records with the same observation ID, one first result and one repeated result; require one occurrence and two distinct observation statuses, with no inferred second business effect.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns verification fixture and assertions in [`rust/apps/api-server/tests/offline_staging_http.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/offline_staging_http.rs). Start at the pinned review anchor **fn key_id**, line 39; an anchor is not a verified runtime effect.

#### Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

#### Invariants

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

#### Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/tests/offline_staging_http.rs
   ↓
qualified view or downstream adapter
```

#### Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

#### Determinism

Canonicalize fixture ordering and clock inputs; concurrent assertions must not depend on scheduling order.

#### Resource safety

Bound fixture construction, isolation and expected owner readback; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

#### Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

#### Serialization

Use test-only data and deterministic fixture encoding; do not change production serialization.

#### Testing

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---



---

#### F0515 · rust/apps/api-server/tests/offline_staging_http.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/offline_staging_http.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/offline_staging_http.rs.md)

Source Git blob: d176a808df69d30e8cf954e9856340c1c79ceb37. Companion SHA-256: da8478f1002557cbbbf53f24f1841c418d645a14bea21fe86c971865c5a902a6.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn key_id, L39](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/offline_staging_http.rs#L39)
- [fn signed, L43](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/offline_staging_http.rs#L43)
- [fn send, L58](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/offline_staging_http.rs#L58)

Local test declarations located: 1; not executed by this card.

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
