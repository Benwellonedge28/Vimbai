# protected_journal.rs design contract

**Contract:** TRUST9-015 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/protected_journal.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Test exact reviewed command and authority at writer barrier distinct from HTTP receipt.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ProtectedJournalFixtureFailed if stale approval shows posted. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-015-A1

Change reviewed field and lose original ACK independently; variant refused and original resolved once. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/api-server/tests/protected_journal.rs:92](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/tests/protected_journal.rs#L92).

Observed source: Pinned named fixture expects independent journal effect/evidence and rejection of stale authority.

Required boundary: A report with stale required owner grade remains nonqualified; independent owner commitment receipt cannot be fabricated from request transport.

**File-specific proposed acceptance (NotRun):** Toy journal intent O1 owner grade Stale and commitment receipt absent yields nonqualification with no new posting or ledger action.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns verification fixture and assertions in [`rust/apps/api-server/tests/protected_journal.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/protected_journal.rs). Start at the pinned review anchor **fn envelope**, line 27; an anchor is not a verified runtime effect.

## Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

An API response must never stand in for observing committed ownership, evidence and journal lines at the transactional boundary. A denied replay is a read result, not deletion of the original.

## Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/tests/protected_journal.rs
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

Use test-only data and deterministic fixture encoding; do not change production serialization.

## Testing

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.

J02 and J04: independently check owner state under a lost reply and revoked authority. Proposed fixture; NotRun.


---




---

## F0573 · rust/apps/api-server/tests/protected_journal.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/protected_journal.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/protected_journal.rs.md)

Source Git blob: e37305deee7dee49e6eb71f208d120ce71fd19f7. Companion SHA-256: 98c6b2bc92b6daf54e9abf474bad1cd69b2a842926fcdefca22866eb26d99307.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: test. Static source verified; runtime NotRun.

#### Review anchors

- [fn envelope, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/protected_journal.rs#L27)
- [fn scoped_envelope, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/protected_journal.rs#L31)
- [fn sign_document, L62](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/protected_journal.rs#L62)

Local test declarations located: 3; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

#### Revision 12: evidence qualification

Keep existing protected commit and stale-authority expectations. Add a qualified proof that UI or transport acknowledgments cannot masquerade as a journal receipt, and that post-commit view revocation hides the response without negating durable journal state. See the [shared retry contract](../../../crates/platform/offline-sync/OFFLINE-SYNC-CONTRACT.md).
