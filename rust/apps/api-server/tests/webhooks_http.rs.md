# webhooks_http.rs design contract

**Contract:** TRUST9-020 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/webhooks_http.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Compare authorized egress destination, redaction and retry identity with owner audit.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WebhookHttpEgressDenied must emit no unapproved request. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-020-A1

Decline unauthorized redirect and replay exact receipt without duplicate logical delivery. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Test recipient scope and independent status evidence

[Review scope](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d65e8713c5faaac3ce0e35be46cca161d4a57d9d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** API webhook qualification suite

**Typed input and preconditions:** Pinned endpoint registration and dispatch trail test; synthetic consenting endpoint roles, scoped operation and attempt list..

**Required result:** Exercise sender through local mock only. Verify original digest and attempt receipt with no unrequested live send, and preserve historical response shape.

**Failure/no-effect boundary:** An API success cannot certify actual external recipient or a committed financial effect.

**Acceptance cases (NotRun):**

- B111-08-A: Mock refusal persists exactly one failed attempt and leaves original event intact.
- B111-08-B: Eligible mock acceptance of scoped event records Accepted without inventing a terminal receipt.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/api-server/tests/webhooks_http.rs:63](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/tests/webhooks_http.rs#L63).

Observed source: Pinned fixture separates subscription and dispatch observation in a named scenario.

Required boundary: A subscription record and independently observed dispatch result cannot prove receiver application or delivery, preserve outcome uncertainty.

**File-specific proposed acceptance (NotRun):** Toy subscription S1 Present and transport observation Accepted but application Unknown, preserve distinct states without registering or sending anything.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns verification fixture and assertions in [`rust/apps/api-server/tests/webhooks_http.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/webhooks_http.rs). Start at the pinned review anchor **struct Book**, line 11; an anchor is not a verified runtime effect.

## Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 20, source observation at 2187ba166dcc (Git blob d65e8713c5faaac3ce0e35be46cca161d4a57d9d): The pinned HTTP test checks legacy endpoint subscription and dispatch outcome.

Proposed protected behavior: Keep compatibility fixture. Add deterministic mock transport results for OK response, unavailable transport and a lost acknowledgement. Assert only verified downstream readback qualifies an applied effect. No live endpoint is invoked by these proposal cases.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/tests/webhooks_http.rs
   ↓
qualified view or downstream adapter
```

## Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

## Determinism

Canonicalize fixture ordering and clock inputs; concurrent assertions must not depend on scheduling order.

## Resource safety

Bound fixture construction, isolation and expected owner readback; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

## Serialization

Protected representation: Use synthetic attempt IDs, sanitized outcome flags and a stable original intent digest across replay.

Use test-only data and deterministic fixture encoding; do not change production serialization.

## Testing

Proposed acceptance IDs IE14, IE15, IE16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0585 · rust/apps/api-server/tests/webhooks_http.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/webhooks_http.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/webhooks_http.rs.md)

Source Git blob: d65e8713c5faaac3ce0e35be46cca161d4a57d9d. Companion SHA-256: 5d17a2cd53dd0b60f2bf029e17a9b69473ddd8b9cd7addb26bc320a5126667e6.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: test. Static source verified; runtime NotRun.

#### Review anchors

- [struct Book, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/webhooks_http.rs#L11)
- [fn new, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/webhooks_http.rs#L16)
- [fn call, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/webhooks_http.rs#L22)

Local test declarations located: 1; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
