# hash_chain.rs design contract

**Contract:** TRUST6-109 · **Owner lane:** Ledger Core · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-core/src/hash_chain.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify canonical bytes and predecessor links under exact codec/genesis rules. Distinguish local prefix from separately pinned whole frontier.

## Boundary and compatibility

Core owns exact journal validation, reversal rules and integrity primitives under the pinned responsibility split. Pure validation is not evidence of a committed writer effect. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ChainFrontierIncomplete when expected terminal link missing. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-109-A1

Drop final entry: prefix may verify, separately qualified full frontier must fail. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Proof versus authenticity

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `af6e101fc01bb67ca67d6980dae0ba59e1bd15f2`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Core owns digest-chain computation, checkpoint owners supply authoritative anchored head.

**Typed input and preconditions:** LedgerId, CanonicalVersion, OrderedEntryDigests, TrustedCutRef.

**Required result:** Verify expected sequence and ancestry using original encoding; authorize reads independently.

**Failure/no-effect boundary:** Hash equality alone proves neither current scope nor full coverage; mismatch halts qualification.

**Acceptance cases (NotRun):**

- B101-03-A: One-character mutation changes verified chain result.
- B101-03-B: Identical prefix with missing final entry cannot pass a full-cut proof.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/kernel/ledger-core/src/hash_chain.rs:95](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/src/hash_chain.rs#L95).

Observed source: Pinned library exposes a ChainReport result type; this is a report of chain evidence rather than a transaction authority or proof of full population.

Required boundary: Preserve exact supplied report identity, recorded coverage and owner evidence references separately from financial effect qualification. A legacy reported chain result is not proof of independently complete financial history or posting.

**File-specific proposed acceptance (NotRun):** Two synthetic ChainReport descriptors share label but differ declared covered scope, and one lacks independent source-range evidence pointer. Reader shows the difference and never treats either as owner receipt, without performing cryptography or financial writes.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/kernel/ledger-core/src/hash_chain.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/hash_chain.rs). Start at the pinned review anchor **const GENESIS_HASH**, line 15; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 46 source observation at 2187ba166dcc (blob af6e101fc01bb67ca67d6980dae0ba59e1bd15f2): Hashes are based on canonical payload and predecessor.

Proposed protected behavior: Bind chain scope and trusted head; verify continuity and covered interval, not just local checksum.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

The chain binds ordered canonical records at a named cut. It does not by itself establish that every owner receipt is present, authorized or restorable.

## Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/kernel/ledger-core/src/hash_chain.rs
   ↓
authorized domain or financial reader
```

## Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

## Serialization

Keep exact decimal text, currency, input digest, cut and durable effect proof distinct; compatibility values cannot qualify as exact.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

## Testing

Proposed acceptance IDs ML08, ML13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.

J10: inspect the record/edge inventory and exact link identities instead of accepting an unrelated equal total. Proposed fixture; NotRun.


---




---

## F1614 · rust/crates/kernel/ledger-core/src/hash_chain.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/hash_chain.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/hash_chain.rs.md)

Source Git blob: af6e101fc01bb67ca67d6980dae0ba59e1bd15f2. Companion SHA-256: d79141e473dfbdb21a03e32086d9415966e11bb6d2764c92a6e47b32de00f5e2.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/Cargo.toml): vimbai-ledger-core. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const GENESIS_HASH, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/hash_chain.rs#L15)
- [enum ChainError, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/hash_chain.rs#L20)
- [struct EntryDigest, L40](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/hash_chain.rs#L40)

Local test declarations located: 5; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
