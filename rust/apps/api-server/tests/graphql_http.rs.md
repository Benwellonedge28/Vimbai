# graphql_http.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Three tests: `an_empty_book_answers_nothing_made_up`, `what_is_changed_here_is_what_is_read_here` and `a_rate_is_the_one_the_book_has`. They serve the engine's own
router on a store in memory. Until 2026-12-27 the one test here expected the sample rows.

**Contract:** TRUST11-014 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/graphql_http.rs). Pinned source sampled (e9aa02c2b7722381322dce49ff0c6bb47c588889). Source header sampled at pin, fixture requirements proposed below.

## Owned behavior

Bind qualified typed operation/variables, independent current authority and exact production response semantics.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

GraphqlOperationUnqualified returns refusal, never canned effects. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-014-A1

Syntactically accepted but unqualified mutation dispatches zero domain effects. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Distinguish projection from authoritative ledger effect

[Review scope](../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e9aa02c2b7722381322dce49ff0c6bb47c588889`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** GraphQL API qualification

**Typed input and preconditions:** Pinned selection and exact journal balance fixtures in MemoryGraph; candidate method and owner receipt identity..

**Required result:** Keep projection and numerical validation statuses separate and preserve response compatibility.

**Failure/no-effect boundary:** No fake effect from balanced response; no new provider requests from this suite.

**Acceptance cases (NotRun):**

- B112-21-A: Selected fields render without a data mutation claim.
- B112-21-B: Balanced fixture lacking Ledger owner receipt is not Posted.


---

## Candidate 110: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/apps/api-server/tests/graphql_http.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/graphql_http.rs). Start at the pinned review anchor **fn router**, line 11; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/api-server/tests/graphql_http.rs:36` (`a_query_answers_the_fields_it_asks_for_and_a_journal_entry_must_balance`): The baseline combines query field selection and an entry balance check.

Revision 20, source observation at 2187ba166dcc (Git blob e9aa02c2b7722381322dce49ff0c6bb47c588889): The pinned HTTP test checks response fields and journal balancing against fixtures.

Proposed protected behavior: Retain the sample fixture assertions and demonstrate independently that graph balances and journal counts are unchanged. Qualified route must reject Sample as admissible owner evidence.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

Reconciliation rule: Query projection and accounting validation must be separately evidenced; projection cannot imply durable recording.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/tests/graphql_http.rs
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

Protected representation: Keep test input and results versioned; no real provider or credential in fixtures.

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

File-specific proposed acceptance (NotRun): Synthetic selected amount and status fields exclude other fields; an unverified journal candidate remains unposted.

Proposed acceptance IDs IE12, IE13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0500 · rust/apps/api-server/tests/graphql_http.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/graphql_http.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/graphql_http.rs.md)

Source Git blob: e9aa02c2b7722381322dce49ff0c6bb47c588889. Companion SHA-256: f9de498a80b4813eff1338a114d0796cce980cca8bdc112b638525b81a84dcac.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn router, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/graphql_http.rs#L11)
- [fn ask, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/graphql_http.rs#L15)
- [fn a_query_answers_the_fields_it_asks_for_and_a_journal_entry_must_balance, L36](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/graphql_http.rs#L36)

Local test declarations located: 1; not executed by this card.

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
