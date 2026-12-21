# bank_feed_http.rs design contract

**Contract:** TRUST10-004 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/bank_feed_http.rs). Pinned source sampled (1bf6366cb4174d2eaa3f82719897b7c18583f7c7). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Assert provider selection, exact input digest and authorized ingestion scope.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankFeedHttpEvidenceMissing is not posted event. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-004-A1

Replay exact batch then altered digest: one accepted observation and one conflict. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Separate route coverage and actual provider qualification

[Review scope](../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `1bf6366cb4174d2eaa3f82719897b7c18583f7c7`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Bank-feed API suite

**Typed input and preconditions:** Pinned MemoryGraph fixtures exercise single, batch, MT940 and rules; expected typed receipts and parse version..

**Required result:** Preserve HTTP route compatibility while testing per-row origin/operation and completeness in synthetic scope.

**Failure/no-effect boundary:** Mock response cannot count as live provider or independently verified complete period.

**Acceptance cases (NotRun):**

- B112-20-A: Synthetic batch validates one distinct scoped result per fixture row.
- B112-20-B: Synthetic statement import never becomes provider-certified solely from test route success.


---

## Candidate 112: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/apps/api-server/tests/bank_feed_http.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/bank_feed_http.rs). Start at the pinned review anchor **fn amount_of**, line 17; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/api-server/tests/bank_feed_http.rs:118` (`a_batch_reports_each_line_it_imported`): The test examines the returned per-line import report.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

Keep legacy provider status compatibility; compare qualified owner observations independently of the successful import reply.

Reconciliation rule: Batch response records associate each observed line outcome with original identity; import report is not posting or settlement evidence.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/tests/bank_feed_http.rs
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

File-specific proposed acceptance (NotRun): Three inert rows have accepted, refused, and unknown imported status; retain all three under original identities, no posting inferred.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.

BK01–BK04: assert scoped source identity, unchanged digest on replay and no cash/settlement inference. Proposed fixture; NotRun.


---

[Original pinned companion retained verbatim above.]

---

# F0476 · rust/apps/api-server/tests/bank_feed_http.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/bank_feed_http.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/bank_feed_http.rs.md)

Source Git blob: 1bf6366cb4174d2eaa3f82719897b7c18583f7c7. Companion SHA-256: cd946105626ddc8a1c3e16246e921c3feb57409c36cebb75ab163eafd7cf4d3d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn amount_of, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/bank_feed_http.rs#L17)
- [fn call, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/bank_feed_http.rs#L26)
- [fn connection, L55](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/bank_feed_http.rs#L55)

Local test declarations located: 5; not executed by this card.

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
