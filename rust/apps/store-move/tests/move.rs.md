# move.rs design contract

**Contract:** TRUST9-030 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/store-move/tests/move.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Compare exact typed inventory, manifest and owner disposition independently of counts.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StoreMoveParityIncomplete keeps target private. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-030-A1

Replace one record with another to preserve count; verification catches changed semantic identity. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Detect truncation hidden by symmetric read limits

[Review scope](../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `93749c1b06ca80080dc9e3cddea3f9ae0d6e1283`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Migration qualification owns readback fixture; both adapters expose coverage.

**Typed input and preconditions:** ResourcePolicy, chunk cursor, expected distinct records per kind, completed source and target coverage proofs..

**Required result:** Use stable strict cursor and fetch until end token; retain known source ordering and exact counts/checksums. Verify entire chosen scope before marking copy complete.

**Failure/no-effect boundary:** Equal visible subsets under equal caps are incomplete; restart same checkpoint only after matching digest and scope. Preserve file-to-file compatibility coverage.

**Acceptance cases (NotRun):**

- B105-04-A: Source contains three accounts and per-page budget two: qualified copy reads two pages and must include all three.
- B105-04-B: Target readback only exposes first two: reject parity even if first two byte digests match.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/apps/store-move/tests/move.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/tests/move.rs). Start at the pinned review anchor **fn a_book_at**, line 14; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/store-move/tests/move.rs:37` (`fn the_move_is_reported_as_faithful_and_the_records_are_there_afterwards() {`): The existing fixture names move reporting and record presence verification as separate observations.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Record test source and destination dataset identity, observed comparison outcome and actual record-read evidence independently; a positive summary alone cannot qualify record equivalence.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/store-move/tests/move.rs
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

File-specific proposed acceptance (NotRun): Mock fixture returns success-shaped summary with no independently observed destination readback; mark summary present, record-equivalence verification NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0597 · rust/apps/store-move/tests/move.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/tests/move.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/tests/move.rs.md)

Source Git blob: 93749c1b06ca80080dc9e3cddea3f9ae0d6e1283. Companion SHA-256: 7133c55f5f7d70600326ce262bc7d42c26ab03a7cf5afff3f4074277b223272e.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/Cargo.toml): vimbai_store_move. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn a_book_at, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/tests/move.rs#L14)
- [fn the_move_is_reported_as_faithful_and_the_records_are_there_afterwards, L37](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/tests/move.rs#L37)
- [fn a_store_that_is_neither_a_file_nor_neo4j_is_refused_by_name, L79](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/tests/move.rs#L79)

Local test declarations located: 3; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
