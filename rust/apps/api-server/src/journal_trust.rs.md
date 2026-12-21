# journal_trust.rs design contract

**Contract:** TRUST8-008 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/journal_trust.rs). Pinned source sampled (b8578d9e3dde256a9a1da116c646bee457bfd171). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Bind current policy, exact approved submission and protective proof; composition is not writer outcome.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

JournalTrustUnverified stops protected handoff. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-008-A1

Swap approved bytes post-review and observe no journal mutation. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/api-server/src/journal_trust.rs:69](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/src/journal_trust.rs#L69).

Observed source: Pinned source has an explicit journal-mode type, separate from trust configuration.

Required boundary: Preserve supplied mode descriptor distinct from owner qualification evidence; mode presence does not authorize a protected journal effect.

**File-specific proposed acceptance (NotRun):** Toy mode descriptions M1 and M2 with qualification Unknown remain independently recorded and nonqualified, no ledger or access operation.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/apps/api-server/src/journal_trust.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/journal_trust.rs). Start at the pinned review anchor **const TRUST_DIR**, line 25; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 21, source observation at 2187ba166dcc (Git blob b8578d9e3dde256a9a1da116c646bee457bfd171): requested_book requires exactly one well-formed Book ID and mode distinguishes resolved trust from Legacy.

Proposed protected behavior: For an already protected Book, maintain authoritative protected state through any configuration failure. An unavailable key, policy, evidence snapshot or store returns Blocked for its intended action. Do not manufacture an all-clear or transition to Legacy. Prefer separate recover and read permissions.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/src/journal_trust.rs
   ↓
qualified view or downstream adapter
```

## Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

## Serialization

Protected representation: Bind decision and obligations to Book, operation, revisions and exact payload fingerprint, excluding secret values from external errors.

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

## Testing

Proposed acceptance IDs BT03, BT04, BT12, BT16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0448 · rust/apps/api-server/src/journal_trust.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/journal_trust.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/journal_trust.rs.md)

Source Git blob: b8578d9e3dde256a9a1da116c646bee457bfd171. Companion SHA-256: 471e0de8460a9918827f9c99df14998794ac1aeeef8a1765ee2d96b74fa27d8b.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const TRUST_DIR, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/journal_trust.rs#L25)
- [const TRUST_BYTES, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/journal_trust.rs#L26)
- [const DEFAULT_TRUST_BYTES, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/journal_trust.rs#L27)

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
