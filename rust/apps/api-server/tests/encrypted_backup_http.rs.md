# encrypted_backup_http.rs design contract

**Contract:** TRUST9-008 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/encrypted_backup_http.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Test scoped export, proper provider and isolated restore manifest before separately approved activation.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BackupHttpProofRejected never implies plaintext or live overwrite. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-008-A1

Wrong provider scope or interrupted verification leaves active root unchanged. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Keep compatibility backup state distinct from sealed evidence

[Review scope](../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `53a0ac94082d4cc3b2144a00f684ef7df9cfed05`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** API compatibility suite and recovery owners

**Typed input and preconditions:** Pinned fixtures cover completed zero-byte metadata and Book scoping; separately sealed test fixture scope and isolation evidence..

**Required result:** Preserve existing API shape and add distinct new cases checking archive bytes, restore readback and no cross-scope result.

**Failure/no-effect boundary:** Neither completed metadata nor HTTP status qualifies durable restore.

**Acceptance cases (NotRun):**

- B110-22-A: Legacy response remains compatible without archive-qualified status.
- B110-22-B: Synthetic Book B cannot observe backup/restore evidence for Book A.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/api-server/tests/encrypted_backup_http.rs:41](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/tests/encrypted_backup_http.rs#L41).

Observed source: Pinned test distinguishes backup, restore and deletion in its named scenario.

Required boundary: Separate proposed backup archive, owner restore result and verified disposal evidence; never report a restore as a deletion or prove either from file metadata.

**File-specific proposed acceptance (NotRun):** Toy backup record B1 backup observation Complete, restore Unknown and deletion NotRun, preserve all stages without backup, restore, deletion or crypto.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns verification fixture and assertions in [`rust/apps/api-server/tests/encrypted_backup_http.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/encrypted_backup_http.rs). Start at the pinned review anchor **fn router**, line 11; an anchor is not a verified runtime effect.

## Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/tests/encrypted_backup_http.rs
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


---




---

## F0494 · rust/apps/api-server/tests/encrypted_backup_http.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/encrypted_backup_http.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/encrypted_backup_http.rs.md)

Source Git blob: 53a0ac94082d4cc3b2144a00f684ef7df9cfed05. Companion SHA-256: 7c12d76fba1d904c5fb976bd035979628ed190d5fb6275d19c46f9897c6efc2b.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: test. Static source verified; runtime NotRun.

#### Review anchors

- [fn router, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/encrypted_backup_http.rs#L11)
- [fn call, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/encrypted_backup_http.rs#L15)
- [fn a_backup_is_taken_restored_and_deleted, L41](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/encrypted_backup_http.rs#L41)

Local test declarations located: 1; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

#### Protected migration boundary

The pinned HTTP test verifies backup status, associated restore record and delete/read behavior. Preserve that compatibility, and test actual archive verification through a separate protected recovery seam. A completed HTTP record cannot mark a device writable. Case MX02. Apply the [shared transition contract](../../../crates/platform/offline-sync/OFFLINE-SYNC-CONTRACT.md).
