# multimodal_http.rs design contract

**Batch 062 implementation handoff reconciliation.** Retain existing metadata-contract fixtures; separately qualify real byte handling, private access, deterministic review and recovery in synthetic tests. See [operation contracts](../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST10-016 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/multimodal_http.rs). Pinned source sampled (840777a59b5bbf041277f111af3903102b1addf2). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Bind captured media, derived evidence and audience to exact scope and source revision.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MultimodalProviderUnavailable never fabricates OCR success. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-016-A1

New original revision cannot inherit derived assertion from older one. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Verify review-only capture separately from legacy organize behavior

[Review scope](../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `840777a59b5bbf041277f111af3903102b1addf2`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Multimodal/API qualification

**Typed input and preconditions:** Pinned received/corrected states, unread refusal and separate organize fixture with supplied reading..

**Required result:** Keep prior routes. Add explicit review-only profile with durable capture trace but no journal or cash state change.

**Failure/no-effect boundary:** Suggestion, request envelope or unread metadata cannot initialize downstream financial effect.

**Acceptance cases (NotRun):**

- B112-13-A: Confirmed exact input opens review state and independent captured identity only.
- B112-13-B: Unread fixture remains pending; no journal and no implied extraction.


---

## Candidate 111: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/apps/api-server/tests/multimodal_http.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/multimodal_http.rs). Start at the pinned review anchor **fn router**, line 11; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/api-server/tests/multimodal_http.rs:177` (`an_unread_capture_is_refused_rather_than_accepted_into_nothing`): The baseline tests an unread capture refused rather than accepted.

Revision 43 source observation at 2187ba166dcc (blob 840777a59b5bbf041277f111af3903102b1addf2): Existing multimodal HTTP fixtures exercise capture workflows.

Proposed protected behavior: Qualify offline draft, stale correction and post-before-link uncertainty separately; preserve compatibility with independent readback assertion.

Revision 32 source observation at 2187ba166dcc (blob 840777a59b5bbf041277f111af3903102b1addf2): The existing HTTP suite covers multimodal capture; this is not test evidence of a Logistics or Transport implementation.

Proposed protected behavior: Add proposed fixture checks for repeated courier observations, missing independent recipient acceptance and no billing effect from a captured artifact. Assert cross-scope rejection and data minimization.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

Reconciliation rule: Unread capture remains distinct from explicit zero, supplied accepted value and qualification failure.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/tests/multimodal_http.rs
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

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

Protected representation: Use synthetic evidence, ordered package IDs and safe fake recipient roles, with no live transport services.

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

File-specific proposed acceptance (NotRun): Document C1 unread and C2 with observed zero retain distinct statuses and unresolved C1 must never become accepted amount.

Proposed acceptance IDs DX02, DX03, DX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs LT02, LT07, LT11, LT12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0510 · rust/apps/api-server/tests/multimodal_http.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/multimodal_http.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/multimodal_http.rs.md)

Source Git blob: 840777a59b5bbf041277f111af3903102b1addf2. Companion SHA-256: 6477396519d34b4e3447fa476bc8b71f5243dc22cbfbdb899a968a4fa6524852.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn router, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/multimodal_http.rs#L11)
- [fn call, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/multimodal_http.rs#L15)
- [fn a_capture_waits_in_the_inbox_until_someone_accepts_or_corrects_it, L41](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/multimodal_http.rs#L41)

Local test declarations located: 3; not executed by this card.

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
