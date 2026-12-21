# webhooks.rs design contract

**Contract:** TRUST6-129 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/webhooks/src/webhooks.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Form authorized scoped delivery intent from approved subscription and source event; delivery receipt is not event authority.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WebhookSubscriptionStale suppresses claimed delivery. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-129-A1

Revoke subscription before dispatch; zero outbound effects and event evidence preserved. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Classify webhook delivery by observed recipient stage

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `05c88ef0587db53f56b3bace2de118bddd87d696`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Webhook owner and approved transport adapter

**Typed input and preconditions:** EndpointRevision, scope, EventId, payload digest, AttemptId and approved destination; pinned legacy routes record one per eligible endpoint and use Sender boundary..

**Required result:** Keep legacy status as compatibility; new typed states Planned, Attempted, Accepted, Acknowledged or Unknown with matching independent evidence; current explicit dispatch policy required.

**Failure/no-effect boundary:** No external send from this design. Missing response never creates a fresh attempt under new business identity or asserts delivery.

**Acceptance cases (NotRun):**

- B111-06-A: Mock receiver accepts request but supplies no terminal acknowledgement: Accepted only.
- B111-06-B: Disabled endpoint produces no new attempt despite existing events; historical attempt list stays intact.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/webhooks/src/webhooks.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/webhooks/src/webhooks.rs). Start at the pinned review anchor **const ENDPOINT**, line 31; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/webhooks/src/webhooks.rs:258` (`pub fn delivery_totals(rows: &[Value]) -> BTreeMap<String, i64> {`): The status summary counts supplied rows by their recorded status field.

Revision 65 source observation at 2187ba166dcc (blob 05c88ef0587db53f56b3bace2de118bddd87d696): Dispatch records one delivery per eligible endpoint even if not reached; signature uses exact body under configured key.

Proposed qualified behavior: Distinguish stored delivery attempt and transmitted/verified/processed statuses. Scoped revoke and current destination are checked at dispatch boundary.

Revision 40 source observation at 2187ba166dcc (blob 05c88ef0587db53f56b3bace2de118bddd87d696): Current sender records one attempt per endpoint and accepts responses below 400 as delivered.

Proposed protected behavior: Keep legacy response while protected path separates accepted transport, unknown and consumer effect. Respect explicit destination reauthorization before each retry.

Revision 20, source observation at 2187ba166dcc (Git blob 05c88ef0587db53f56b3bace2de118bddd87d696): Legacy dispatch treats a response code below 400 as delivered and records each delivery after sending.

Proposed protected behavior: In the protected flow persist a minimal immutable outbound intent and stable delivery key before sending. Apply current subscription generation and data disclosure policy on every attempt. Distinguish response received, transport accepted and independent downstream application. A lost response after possible send is Unknown, not a permission to change the key or ignore consent.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.


Revision 89 pinned observation (Git blob 05c88ef0587db53f56b3bace2de118bddd87d696): Legacy webhook dispatch classifies HTTP status below 400 as delivered and calls the sender before creating the delivery row. A failure after sending can leave no row for that attempt.
Proposed qualification: Retain legacy projections for compatible reads, not as evidence of accepted processing. Persist prepared intent before send in the new path, with stable logical identity and a distinct attempt ID. Treat 2xx as transport only and redirects according to policy.
Reconciliation rule: Delivery summary retains explicit input page identity and count coverage, separately from independent receipt evidence.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/platform/webhooks/src/webhooks.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

Versioned scoped identifiers and revisions; encode operation identity, attempt identity and proof type separately. Preserve missing and unknown states without materializing protected payloads in logs.

Protected representation: Persist exact sent body digest, endpoint generation, attempt number and classified response without retaining raw secrets or private response bodies. Keep qualified outcome distinct from legacy delivered.

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

# Testing

File-specific proposed acceptance (NotRun): Synthetic page P contains two rows with different labels and no complete observation history; return per-label counts only for P and mark overall coverage incomplete.

Proposed acceptance IDs ECX05, ECX06, ECX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs RQ11, RQ14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IE14, IE15, IE16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.

EV89-10 (NotRun), recorded in the Events/Webhooks owning masters.


---

[Original pinned companion retained verbatim above.]

---

# F1696 · rust/crates/platform/webhooks/src/webhooks.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/webhooks/src/webhooks.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/webhooks/src/webhooks.rs.md)

Source Git blob: 05c88ef0587db53f56b3bace2de118bddd87d696. Companion SHA-256: fae24f24aeb822ea0fd67198ab6bdcc1164c943e89177af9b0ec4338dbdafaf2.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/webhooks/Cargo.toml): vimbai_webhooks. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [const ENDPOINT, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/webhooks/src/webhooks.rs#L31)
- [const DELIVERY, L34](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/webhooks/src/webhooks.rs#L34)
- [type HmacSha256, L36](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/webhooks/src/webhooks.rs#L36)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
