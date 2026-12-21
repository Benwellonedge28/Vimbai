# journal_read.rs design contract

**Contract:** TRUST8-007 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/journal_read.rs). Pinned source sampled (583bfeb077a71af7319594f1dd2992ecc8aaabfd). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Return authorized projection at exact coherent cut and recheck scope before releases.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

JournalPageUnavailable does not masquerade as empty complete result. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-007-A1

Revoke after first page and observe no protected next page. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound implementation handoff (NotRun)

Pinned source [journal_read.rs](journal_read.rs) line 174. The pinned report parameter map distinguishes account-posting pagination fields from period-report query fields.

Required invariant: Preserve report-specific query and page continuation meaning; a returned page is not a complete reporting snapshot without qualified completion evidence.

Proposed acceptance (NotRun): A synthetic account posting page has limit 2 and includes 2 records with continuation present; report partial data without claiming complete account activity.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns the declarations and behavior scoped to this module in [`rust/apps/api-server/src/journal_read.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/journal_read.rs). Start at the pinned review anchor **struct NativeLedgerPage**, line 38; an anchor is not a verified runtime effect.

#### Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

#### Invariants

Revision 51 source observation at 2187ba166dcc (blob 583bfeb077a71af7319594f1dd2992ecc8aaabfd): Dedicated journal read module is separate from workflow.

Proposed readiness behavior: Apply current scoped authorization and stable cut, and preserve exact amount text and immutable receipt provenance.

Revision 46 source observation at 2187ba166dcc (blob 583bfeb077a71af7319594f1dd2992ecc8aaabfd): Dedicated read module separate from journal workflow.

Proposed protected behavior: Return exact strings and committed receipt separately, scoped to requested Book/current authorization.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

#### Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/src/journal_read.rs
   ↓
qualified view or downstream adapter
```

#### Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

#### Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

#### Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

#### Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

#### Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Keep exact decimal text, currency, input digest, cut and durable effect proof distinct; compatibility values cannot qualify as exact.

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

#### Testing

Proposed acceptance IDs GW06, GW07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs ML01, ML10, ML11, ML13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

#### journal_read.rs design contract

**Contract:** TRUST8-007 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/journal_read.rs). Pinned source sampled (583bfeb077a71af7319594f1dd2992ecc8aaabfd). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Return authorized projection at exact coherent cut and recheck scope before releases.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

JournalPageUnavailable does not masquerade as empty complete result. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-007-A1

Revoke after first page and observe no protected next page. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

#### F0447 · rust/apps/api-server/src/journal_read.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/journal_read.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/journal_read.rs.md)

Source Git blob: 583bfeb077a71af7319594f1dd2992ecc8aaabfd. Companion SHA-256: fb4a18018652a716ba40721ce00a5f3858869fb3327e65873e725914e388c57e.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct NativeLedgerPage, L38](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/journal_read.rs#L38)
- [fn protected_response, L40](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/journal_read.rs#L40)
- [fn report_response, L101](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/journal_read.rs#L101)

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
