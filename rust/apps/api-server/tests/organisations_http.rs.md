# organisations_http.rs design contract

**Contract:** TRUST7-010 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/organisations_http.rs). Pinned source sampled (5d1fa950a551e97d0c888fd6b885f130036ca5fb). Opening lines were sampled; proposed behavior and test coverage below are not verified runtime claims.

## Owned behavior

Verify exact organization IDs, scope-filtered permissions and state changes independent of display aliases.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

OrganisationHttpIsolationRegression on foreign mutation or existence disclosure. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-010-A1

Same aliases in distinct organisations: only qualified route sees or changes its member state. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 111: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/apps/api-server/tests/organisations_http.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/organisations_http.rs). Start at the pinned review anchor **const PREFIX**, line 16; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/api-server/tests/organisations_http.rs:425` (`the_members_of_an_organisation_are_listed_with_their_roles`): The fixture exercises organisation membership list shapes.

Revision 73 source evidence: Pinned source rust/apps/api-server/tests/organisations_http.rs (blob 5d1fa950a551e97d0c888fd6b885f130036ca5fb): Baseline includes attach/detach and last-owner cases, including successful legacy detach.

Required behavior: Retain compatibility fixtures, add protected concurrent attachment, owner guard and revoked member checks separately.

Revision 21, source observation at 2187ba166dcc (Git blob 5d1fa950a551e97d0c888fd6b885f130036ca5fb): The pinned HTTP suite covers organization and Book operations; that coverage is not evidence of the proposed successor protocol.

Proposed protected behavior: Retain legacy attach/detach fixtures. Add positive protected current-owner checks and synthetic refusals for ordinary protected detach, concurrent last-owner demotion, and authority change while a command waits. Observe owner records and receipts, not HTTP labels alone.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

Reconciliation rule: List result references preserve organisation, membership identity and observed role revision; count alone cannot establish membership equivalence.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/tests/organisations_http.rs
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

Protected representation: Tests use synthetic Books and owner records, deterministic revision IDs and explicit forbidden-effect assertions.

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

File-specific proposed acceptance (NotRun): Two lists of same length have different membership ID M2 versus M3; retain differing references and explicit observation revisions.

Proposed acceptance IDs BT01, BT05, BT06, BT19 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.

BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership. BK73-11 (NotRun): Two operators concurrently remove the last two valid institutional owners. Expected: At least one valid authorised owner remains; denied operation cannot undermine history or report success. BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.


---

[Original pinned companion retained verbatim above.]

---

# F0517 · rust/apps/api-server/tests/organisations_http.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/organisations_http.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/organisations_http.rs.md)

Source Git blob: 5d1fa950a551e97d0c888fd6b885f130036ca5fb. Companion SHA-256: 77d8f5e48a286a51ef107305349a679253d160caed45bb0de47bde02050bb0ef.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [const PREFIX, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/organisations_http.rs#L16)
- [struct Person, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/organisations_http.rs#L19)
- [struct Client, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/organisations_http.rs#L24)

Local test declarations located: 7; not executed by this card.

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


### Revision 73: Book identity and authority evidence

Pinned source rust/apps/api-server/tests/organisations_http.rs (blob 5d1fa950a551e97d0c888fd6b885f130036ca5fb): Baseline includes attach/detach and last-owner cases, including successful legacy detach.

Proposed: Retain compatibility fixtures, add protected concurrent attachment, owner guard and revoked member checks separately.

Acceptance: BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership. BK73-11 (NotRun): Two operators concurrently remove the last two valid institutional owners. Expected: At least one valid authorised owner remains; denied operation cannot undermine history or report success. BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.
