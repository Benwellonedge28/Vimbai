# lib.rs design contract

**Contract:** TRUST6-110 · **Owner lane:** Ledger Core · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-core/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose pure ledger validation and integrity primitives without claiming commit or idempotency. Preserve existing public exports.

## Boundary and compatibility

Core owns exact journal validation, reversal rules and integrity primitives under the pinned responsibility split. Pure validation is not evidence of a committed writer effect. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

UnqualifiedGuarantee when writer receipt absent. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-110-A1

Balanced fixture passes validation but is not posted without a durable owner receipt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Kernel export and effect boundary

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `cb8a40c66fbf9e23f024b88a51705eb0456ffba2`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Core owns validation and canonical proof, not orchestration or Book persistence.

**Typed input and preconditions:** PublicModule, CallingOwner, ExportedType, FeatureSet.

**Required result:** Keep existing exports; scope optional compile targets and explicit consumer ownership before any change.

**Failure/no-effect boundary:** No route or successful effect inferred by an exported validator; missing Safe Rust evidence holds.

**Acceptance cases (NotRun):**

- B101-05-A: Existing exact validator imports compile on candidate.
- B101-05-B: A correct validated plan with no writer receipt stays unposted.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/kernel/ledger-core/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/lib.rs). Start at the pinned review anchor **mod analytics**, line 17; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/kernel/ledger-core/src/lib.rs:17` (`pub mod analytics;`): The crate declares analytics as one module separately from its other ledger modules.

**Revision 99 repository observation** (Git blob `cb8a40c66fbf9e23f024b88a51705eb0456ffba2`): The crate root publicly exposes analytics, double_entry, hash_chain and reversal modules. Compatibility root exports coexist with the exact paths available through the exact validator/reversal modules.

**Proposed qualified behavior:** Maintain public compatibility while staging controlled qualified entry points. Pure verification interfaces consume exact scoped owner evidence; database execution, authority issuance, sync and activation remain outside the kernel.

Revision 46 source observation at 2187ba166dcc (blob cb8a40c66fbf9e23f024b88a51705eb0456ffba2): Crate forbids unsafe code and exports trusted valuation-independent ledger rules.

Proposed protected behavior: Do not absorb Accounting, store effects or dispatch as validation becomes native.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Keep analytics results and ledger record validation evidence owner-specific; a library export is not proof that a given operation ran.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/kernel/ledger-core/src/lib.rs
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Keep exact decimal text, currency, input digest, cut and durable effect proof distinct; compatibility values cannot qualify as exact.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Mock analytics result available but journal validation evidence unavailable; facade lists two outcomes separately and does not qualify a journal.

Revision 99 proposed acceptance cases 04, 10, 13 in the [owning design](../LEDGER-DESIGN.md) remain NotRun.

Proposed acceptance IDs ML06, ML08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1615 · rust/crates/kernel/ledger-core/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/lib.rs.md)

Source Git blob: cb8a40c66fbf9e23f024b88a51705eb0456ffba2. Companion SHA-256: 511c926b821525f7dc442296d60cfc9f69613005c40b4d6eae2bb1bb5f010c4a.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/Cargo.toml): vimbai-ledger-core. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod analytics, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/lib.rs#L17)
- [mod double_entry, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/lib.rs#L18)
- [mod hash_chain, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/lib.rs#L19)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
