# npo_org_book_http.rs design contract

**Contract:** TRUST10-018 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/npo_org_book_http.rs). Pinned source sampled (befcaed5c96841d2f2d6aa2e0fdb6e92951e0635). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Check optional scoped NPO functionality and authorized organisation selection separately.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

NpoBookProfileUnsupported no route to unrelated Book. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-018-A1

Same title in unrelated Book cannot activate configured NPO capability. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 111: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/apps/api-server/tests/npo_org_book_http.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/npo_org_book_http.rs). Start at the pinned review anchor **fn router**, line 12; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/api-server/tests/npo_org_book_http.rs:47` (`an_org_with_no_book_says_so_and_only_the_owner_may_link_one`): The fixture includes an organisation with no Book.

Revision 73 source evidence: Pinned source rust/apps/api-server/tests/npo_org_book_http.rs (blob befcaed5c96841d2f2d6aa2e0fdb6e92951e0635): Existing fixture checks owner-only link on legacy Nonprofit path.

Required behavior: Preserve supported legacy Nonprofit scope without classifying Community or granting membership from profile.

Revision 29 source observation at 2187ba166dcc (blob befcaed5c96841d2f2d6aa2e0fdb6e92951e0635): The pinned suite targets NPO organization-to-Book routes.

Proposed protected behavior: Add protected fixtures for organization switch, revoked writer and mismatched Book ownership. Retain history without granting an archived donor access or silently attaching a successor Book. Verify denied reads as well as denied writes.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

Reconciliation rule: Preserve absence of a Book link as distinct from a confirmed link and independently represented owner decision.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/tests/npo_org_book_http.rs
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

Protected representation: Use synthetic organizations, existing and successor Book IDs, and versioned grant evidence.

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

File-specific proposed acceptance (NotRun): Synthetic organisation O1 has no link result; O2 has a confirmed reference. Assert absent and confirmed states stay separate.

Proposed acceptance IDs NF07, NF08, NF14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.

BK73-03 (NotRun): Choose explicit Community while an existing Group/stokvel still has records and members. Expected: Qualified Community creation is separate; original Group keeps tier, identity, history and current authorization until explicitly approved migration. BK73-07 (NotRun): Run all five legacy tiers on old client and receive missing, null, unknown and conflicting classification on the new path. Expected: Legacy ABI preserves exact supported values. New reader rejects or presents unresolved rather than silently defaulting any ambiguity to Personal. BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.


---

[Original pinned companion retained verbatim above.]

---

# F0513 · rust/apps/api-server/tests/npo_org_book_http.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/npo_org_book_http.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/npo_org_book_http.rs.md)

Source Git blob: befcaed5c96841d2f2d6aa2e0fdb6e92951e0635. Companion SHA-256: a05fdb51a1d1de4c5fda2774d793292c122c5068ecc04490135bcfc8f3bfbd0d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn router, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/npo_org_book_http.rs#L12)
- [fn call, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/npo_org_book_http.rs#L16)
- [fn an_org_with_no_book_says_so_and_only_the_owner_may_link_one, L47](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/npo_org_book_http.rs#L47)

Local test declarations located: 1; not executed by this card.

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


### Revision 73: Book identity and authority evidence

Pinned source rust/apps/api-server/tests/npo_org_book_http.rs (blob befcaed5c96841d2f2d6aa2e0fdb6e92951e0635): Existing fixture checks owner-only link on legacy Nonprofit path.

Proposed: Preserve supported legacy Nonprofit scope without classifying Community or granting membership from profile.

Acceptance: BK73-03 (NotRun): Choose explicit Community while an existing Group/stokvel still has records and members. Expected: Qualified Community creation is separate; original Group keeps tier, identity, history and current authorization until explicitly approved migration. BK73-07 (NotRun): Run all five legacy tiers on old client and receive missing, null, unknown and conflicting classification on the new path. Expected: Legacy ABI preserves exact supported values. New reader rejects or presents unresolved rather than silently defaulting any ambiguity to Personal. BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.
