# protected_ledger_read.rs design contract

**Contract:** TRUST7-017 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/protected_ledger_read.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Return authorized exact-cut projection and bound page continuation, no hidden counts.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ProtectedReadRecheckFailed prevents completed response. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-017-A1

Revoke between pages and concurrently update ledger: no unauthorized bytes or mixed cut. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/adapters/database/src/protected_ledger_read.rs:8](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/src/protected_ledger_read.rs#L8).

Observed source: The pinned module has typed resource-kind selectors; the shape of a selector is independent of current scope qualification or actual ledger-read result.

Required boundary: Read-side diagnostic summary retains requested resource kind, opaque scope/cut and externally observed result status separately; no hidden data or presence is inferred from request shape or cursor label. Preserve SR10 NotRun.

**File-specific proposed acceptance (NotRun):** An inert ledger-read request descriptor has resource kind only and missing external qualification; report unknown/withheld without protected rows, counts, or reading any ledger.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/adapters/database/src/protected_ledger_read.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/protected_ledger_read.rs). Start at the pinned review anchor **enum LedgerResource**, line 8; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 46 source observation at 2187ba166dcc (blob b4dbb755f8eb40db6f256af065efc0ce4b312d86): Typed LedgerRead selects protected resources.

Proposed protected behavior: Use attributed edition cursor/cut and explicit row scope; withhold results if read access changed.

Revision 44 source observation at 2187ba166dcc (blob b4dbb755f8eb40db6f256af065efc0ce4b312d86): Typed LedgerRead selects a ledger resource.

Proposed protected behavior: Bind snapshot generation, scope and stable-key pagination; stale writer/reader context cannot reuse cursor.

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Require exact transaction fence, owner readback and verified archive bytes before target activation.

## Integration

```text
scoped command, original key and immutable request
   ↓
rust/crates/adapters/database/src/protected_ledger_read.rs
   ↓
effect owner or authorized recovery reader
```

## Scalability

No semantic limit is imposed on the number of valid operations or size of recoverable history by this design. Existing limits remain visible compatibility behavior; meter in-flight attempts and recovery reads explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Keep stable retry identity; return a typed conflict on divergent input and Unknown on incomplete evidence.

## Serialization

Keep exact decimal text, currency, input digest, cut and durable effect proof distinct; compatibility values cannot qualify as exact.

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence.

Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

## Testing

Proposed acceptance IDs ML10, ML11, ML13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs SR10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0630 · rust/crates/adapters/database/src/protected_ledger_read.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/protected_ledger_read.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/protected_ledger_read.rs.md)

Source Git blob: b4dbb755f8eb40db6f256af065efc0ce4b312d86. Companion SHA-256: dbcc6eb90ca101e588c578a0eb1b31da4da7ed9ae7fa40e3fec51f8b33735a5a.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml): vimbai_store. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [enum LedgerResource, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/protected_ledger_read.rs#L8)
- [fn resource_type, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/protected_ledger_read.rs#L14)
- [fn kind, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/protected_ledger_read.rs#L21)

#### Implementation boundary

**Preserve:** Require exact transaction fence, owner readback and verified archive bytes before target activation.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
