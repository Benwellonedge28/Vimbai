# tax_http.rs design contract

**Contract:** TRUST10-022 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/tax_http.rs). Pinned source sampled (4a1f2a5c75fd2f5b36f02f0c5901f3af0ac789ba). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Verify authoritative versioned tax results and exact Money without API-owned rate rules.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TaxOwnerUnavailable does not invent value. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-022-A1

Two admitted effective editions remain independently scoped; unavailable provider yields refusal. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 111: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/apps/api-server/tests/tax_http.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/tax_http.rs). Start at the pinned review anchor **struct Scripted**, line 12; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/api-server/tests/tax_http.rs:377` (`obligations_are_listed_by_company_and_status`): The baseline checks obligation record list by company and status.

Revision 23 source observation at 2187ba166dcc (blob 4a1f2a5c75fd2f5b36f02f0c5901f3af0ac789ba): The existing HTTP suite exercises legacy tax endpoints.

Proposed protected behavior: Keep baseline response shape. Add proposed independent observations proving legacy default rates do not qualify, a marked-filed record cannot promote acceptance, and explicit zero is not missing.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

Reconciliation rule: Record status and source company reference must be explicit and versioned; list appearance does not certify external acceptance.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/tests/tax_http.rs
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

Protected representation: Use only synthetic policies, registrations and receipts; no live authority or payment request.

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

File-specific proposed acceptance (NotRun): Synthetic items O1 and O2 share status but distinct company identity; preserve separate results and no accepted filing claim.

Proposed acceptance IDs TX01, TX03, TX06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0582 · rust/apps/api-server/tests/tax_http.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/tax_http.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/tax_http.rs.md)

Source Git blob: 4a1f2a5c75fd2f5b36f02f0c5901f3af0ac789ba. Companion SHA-256: 668b9fbeb017b4d6a749280583997bc9d48dccafd64eb4ffe546cf67299769eb.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [struct Scripted, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/tax_http.rs#L12)
- [fn queue, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/tax_http.rs#L18)
- [fn last, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/tax_http.rs#L26)

Local test declarations located: 19; not executed by this card.

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
