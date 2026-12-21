# ledger-recovery.rs design contract

**Contract:** TRUST8-003 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/bin/ledger-recovery.rs). Pinned source sampled (d7cb4b91b1cb599bf0a89c24dacb8ef9bc668b15). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Design read-only preview distinct from explicitly approved recovery activation; classify typed failures and not verified.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RecoveryPreviewNotAuthority cannot promote production route. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-003-A1

Preview qualified isolated archive and show active data unchanged. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Separate bounded verification from publishing authority

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d7cb4b91b1cb599bf0a89c24dacb8ef9bc668b15`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Recovery CLI and Security

**Typed input and preconditions:** Exact sealed cut, Book/archive and checkpoint identity, bounded config and custody evidence; pinned Verify emits verified evidence and config is strictly parsed..

**Required result:** Emit verification receipt only; distinct approved publication operation binds destination and authority before load. Insufficient or unsupported configuration rejects first.

**Failure/no-effect boundary:** No publish permission from successful verification or matching identity alone.

**Acceptance cases (NotRun):**

- B110-20-A: Verified qualified archive produces only verification result and leaves destination absent.
- B110-20-B: Wrong checkpoint or zero approved resource budget fails before opening destination.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/api-server/src/bin/ledger-recovery.rs:144](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/src/bin/ledger-recovery.rs#L144).

Observed source: Pinned recovery command defines a separate approval configuration descriptor.

Required boundary: A recovery approval descriptor is not owner activation or restore evidence; missing required approved configuration/owner outcome stays nonqualified.

**File-specific proposed acceptance (NotRun):** Use inert recovery-report descriptions with approval reference present and missing; missing required evidence yields blocked activation report and no restore or ledger operation.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the entry point’s registration and dispatch boundary in [`rust/apps/api-server/src/bin/ledger-recovery.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/bin/ledger-recovery.rs). Start at the pinned review anchor **mod ledger_recovery_activation**, line 48; an anchor is not a verified runtime effect.

## Does not own

This file does not own the business, policy or persistence rules delegated to authoritative providers. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/src/bin/ledger-recovery.rs
   ↓
qualified view or downstream adapter
```

## Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

## Determinism

Pin selected provider and configuration versions; do not use request arrival as durable ordering.

## Resource safety

Bound startup, cancellation and bounded dispatch; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

## Serialization

Preserve the external request/response adapter contract and internal typed boundaries.

## Testing

Check the exercised entry point with both available and unavailable dependencies. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0441 · rust/apps/api-server/src/bin/ledger-recovery.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/bin/ledger-recovery.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/bin/ledger-recovery.rs.md)

Source Git blob: d7cb4b91b1cb599bf0a89c24dacb8ef9bc668b15. Companion SHA-256: c585c7ebc2d0e3d3ad4fc6f2096ec9df74712c4c6e9a248c7587fe204ebae07a.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: entry point. Static source verified; runtime NotRun.

#### Review anchors

- [mod ledger_recovery_activation, L48](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/bin/ledger-recovery.rs#L48)
- [struct Configuration, L52](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/bin/ledger-recovery.rs#L52)
- [struct KeyCustodyConfiguration, L71](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/bin/ledger-recovery.rs#L71)

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
