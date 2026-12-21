# cutover.rs design contract

**Contract:** TRUST9-029 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/store-move/tests/cutover.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify exact fence and owner transition under approved source/target cut.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StoreMoveStaleApproval refuses promotion. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-029-A1

Change target owner before barrier and assert no activated writer. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Test cutover guard at commit rather than estimate

[Review scope](../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8a7a3a6c53053ec005b0bdc4420ffec4ad8303e1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Migration coordinator and deployment qualification suite.

**Typed input and preconditions:** One staged target, authorized source cut, independently committed competing reservation and fake router..

**Required result:** Preserve existing plan, occupied target, receipt and Neo4j source-only product coverage. New fixtures must assert actual destination and route evidence, not just stdout.

**Failure/no-effect boundary:** Textual faithful verdict never proves route switched, nor does an occupied-target refusal prove zero writes on a different run.

**Acceptance cases (NotRun):**

- B105-03-A: Perform read-only qualified plan with known endpoint IDs; compare target contents and route before and after.
- B105-03-B: Target changes after plan: activation fenced; route continues to source and staged data not served.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/apps/store-move/tests/cutover.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/tests/cutover.rs). Start at the pinned review anchor **fn place**, line 13; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/store-move/tests/cutover.rs:44` (`fn a_plan_says_what_would_move_and_whether_the_destination_is_empty() {`): The existing fixture distinguishes plan description from destination state before a move.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: A plan read result retains proposed source and destination identities and observed destination classification, without claiming a real transfer occurred.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/store-move/tests/cutover.rs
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

File-specific proposed acceptance (NotRun): With synthetic planned source A and destination B with unknown instead of explicit empty state, present plan metadata and destination unknown, actual migration NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0596 · rust/apps/store-move/tests/cutover.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/tests/cutover.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/tests/cutover.rs.md)

Source Git blob: 8a7a3a6c53053ec005b0bdc4420ffec4ad8303e1. Companion SHA-256: 03d6bc7c4bcd65e315fac973872008cb263790a92d1f22ef213529735e8bba2f.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/Cargo.toml): vimbai_store_move. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn place, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/tests/cutover.rs#L13)
- [fn an_account, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/tests/cutover.rs#L21)
- [fn seed, L32](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/tests/cutover.rs#L32)

Local test declarations located: 5; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

 
# Ownership

This file owns the proposed coordinated decomposition and existing public compatibility boundary for `rust/apps/store-move/tests/cutover.rs`; it preserves the preceding design bytes. The current [flat source](cutover.rs) SHA-256 `b6b956e122fc44f924431b2d651dd34a0401d5fd016deffa8043d1593ea32c14` remains active. [Master proposal](../STORE-MOVE-DESIGN.md#L3049) (lines 3049–3056) explicitly names future child paths; Existing cutover.rs integration test harness and five pinned tests (plan, occupied destination refusal, receipt, rehearsal, unsupported destination); proposed nested files are not automatically assumed registered.. 6 child contracts are documented, with exact identities below. The design does not authorize implementation migration.

- [`rust/apps/store-move/tests/cutover/occupied_destination.rs.md`](cutover/occupied_destination.rs.md) SHA-256 `9ff41997b95a14ee08dd9502fb4946b2487a333c25110e7960c9a6a404c6e8bb`
- [`rust/apps/store-move/tests/cutover/staging_isolation.rs.md`](cutover/staging_isolation.rs.md) SHA-256 `ac38ab9111c29fde0b66302b0bd5498ebaf84dc6f3af72406e3ed8d8b0244199`
- [`rust/apps/store-move/tests/cutover/source_fencing.rs.md`](cutover/source_fencing.rs.md) SHA-256 `562d4f741059b41ca2a7225e63c5c60162c31169087f72bc54da8b373c04e08e`
- [`rust/apps/store-move/tests/cutover/final_verification.rs.md`](cutover/final_verification.rs.md) SHA-256 `a147286e66882cac19b4400d9be3924da54a1ed845f2615aaebac4e5d2f8b371`
- [`rust/apps/store-move/tests/cutover/concurrent_activation.rs.md`](cutover/concurrent_activation.rs.md) SHA-256 `c3aed29f2498f861f93ec9a41665dad04a9c3fe4ab055e90915f08ee962e51e8`
- [`rust/apps/store-move/tests/cutover/destination_readiness.rs.md`](cutover/destination_readiness.rs.md) SHA-256 `16d93f0444bb07373b3ae38080b7721dde18e21e3aebceb8623c8a4c86d269dd`

# Does not own

This document does not own a competing active `mod.rs`, automatic test registration, source moves, actual publishing, live migration, deployment decisions or declarations of runtime success. Any eventual source refactor must coordinate the flat root and new paths in one reviewed implementation change while preserving the existing public behavior and test entry point.

# Invariants

Only one active source root and one authoritative implementation/test entry point exist. The original document bytes and source are preserved. Each planned child is identified by exact path, scope and digest. Prior approval of a design does not establish future runtime acceptance. Retain all public signatures and current test identities until the coordinated compatibility run proves parity.

# Integration

```text
existing cutover flat source and existing caller / test fixture
    ↓
future coordinated leaf contracts (design-only)
    ↓
one preserved public interface / registered test harness
```

# Scalability

No semantic limit is imposed on legitimate scoped fixture records and child references. Explicit budgets bound staging, comparison and cancellation; incomplete work cannot qualify migration.

# Determinism

Pin original source digest, exact child design digests, consumer fixture inputs and expected output; preserve existing semantic ordering and recorded compatibility expectations. Change of any input requires new evidence.

# Resource safety

Future Safe Rust and isolated test fixtures; preserve source, old docs and prior complete state. No network, live store or active repository writes are performed by these contracts.

# Errors

A missing child, source drift, duplicate active root, changed public behavior, incomplete harness registration or missing acceptance evidence leaves migration unqualified. Report the discrepancy and retain original scope.

# Serialization

Record exact source and child hashes, versioned original public-interface references, fixture IDs and distinct NotRun/Blocked/Fail/Pass outcomes. Preserve original bytes, status and original operation identity. Do not infer operational commitment.

# Testing

**Proposed; NotRun.** MIG145-cutover-root: compare a complete manifest of the 6 exact child contracts to a candidate missing only `rust/apps/store-move/tests/cutover/destination_readiness.rs.md`; report incomplete closure. Even when restored, candidate source/public interface and test harness parity must be validated with the same pinned original fixtures before any actual migration. Existing source and predecessor document SHA-256 `652a028ab61d607c52d82aba2ecaedf6c8d47b54befbbce05e9ae4d6ceac18ef` are retained.
