# Table-backed currency metadata

Pinned source: [rust/crates/common/src/iso_currencies.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/iso_currencies.rs). Git blob `c16034b4a11abc8c199742f77ce7c98422919e23`.

**Observed at the pin.** IsoCurrency, ISO_4217, find and catalogue expose known names and decimal scales from repository data.

**Implementation and preservation contract.** Keep existing entries and metadata versions; table is not live FX, trade availability or an assertion of latest external standard.

**Acceptance and floor.** Check deterministic catalog output, known no/three-decimal entries and unknown-code handling.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Replay scale under catalog revision

[Review scope](../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c16034b4a11abc8c199742f77ce7c98422919e23`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Common currency catalog owns validated descriptors, not the history of business documents.

**Typed input and preconditions:** CatalogRevision, CurrencyCode, PriorDescriptorEvidence and migration mapping if changed.

**Required result:** Bind historical decoding to original validated catalog revision and declared minor units. A new catalog build governs newly admitted records only under explicit activation.

**Failure/no-effect boundary:** Missing historic descriptor blocks exact readback or routes to preserved legacy view; a new catalog cannot silently reinterpret integers.

**Acceptance cases (NotRun):**

- B103-05-A: A stored JPY quantity 123 at scale 0 remains 123 after a new catalog build.
- B103-05-B: An archived amount marked USD but lacking original revision and scale is unqualified until mapped with evidence, not guessed.


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/common/src/iso_currencies.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/iso_currencies.rs). Start at the pinned review anchor **struct IsoCurrency**, line 13; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/common/src/iso_currencies.rs:13` (`pub struct IsoCurrency {`): The currency catalogue defines a typed currency metadata record.

Revision 46 source observation at 2187ba166dcc (blob c16034b4a11abc8c199742f77ce7c98422919e23): Data maps currencies and declared decimal places.

Proposed protected behavior: Freeze effective version so catalogue changes cannot reinterpret historical postings.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Retain catalogue currency identifier, edition and scale as distinct from case-normalized display label; unknown code remains unsupported instead of assigned default metadata.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/common/src/iso_currencies.rs
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Keep exact decimal text, currency, input digest, cut and durable effect proof distinct; compatibility values cannot qualify as exact.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Read synthetic catalogue entries with distinct codes and scale and an unknown code; return exact known identities/scales and explicit unknown third code.

Proposed acceptance IDs ML02, ML03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0868 · rust/crates/common/src/iso_currencies.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/iso_currencies.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/iso_currencies.rs.md)

Source Git blob: c16034b4a11abc8c199742f77ce7c98422919e23. Companion SHA-256: dc9e3578734d7194bf0e542d2b61a0823201486d460f56d4d27c80e9af73fe7f.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/Cargo.toml): vimbai_common. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct IsoCurrency, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/iso_currencies.rs#L13)
- [const ISO_4217, L23](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/iso_currencies.rs#L23)
- [fn find, L810](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/iso_currencies.rs#L810)

Local test declarations located: 2; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Currency catalogue ingestion and historical registry contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Currency catalogue ingestion and historical registry contract

Status: D2 candidate. Source: rust/crates/common/src/iso_currencies.rs; blob c16034b4a11abc8c199742f77ce7c98422919e23; complete source inspected at 0801fdb6807c99f985a6a8ace878cf9de42345c6.

### Authority and evidence
IsoCurrency contains static code/name/minor_units; ISO_4217 is a compiled slice; find normalizes then scans; catalogue emits currencies and count. Tests check selected scales, sorted codes and count above 150, not authoritative completeness. ZWG/ZWL are both present; the source comment about ISO status is not independently verified. This module owns catalogue ingestion and immutable reference data; currencies.rs owns monetary-unit resolution and conversion policy, Money owns arithmetic. Do not duplicate these authorities.

### Proposed data contract
CatalogueSnapshot { issuer_namespace, revision, effective_at, recorded_at, source_digest, entries, signature_evidence }; UnitDefinition { stable_unit_id, namespace, code, numeric_code: Option, names, kind, valid_from, valid_until, lifecycle, minor_unit: Option<Scale>, predecessor: Option<UnitId> }. Unit identity is independent of display code. ISO units and local units use separate namespaces; local registration cannot impersonate ISO. Unknown minor units remain unknown, not two. Historical definitions remain addressable after retirement. Redenomination is a separate explicit rational conversion event, never inferred from a code change.

### Ingestion algorithm
Read bounded input from approved local source; verify digest, provenance and signature where available under deployment trust policy. Parse strict schema; reject duplicate identities, overlapping effective intervals for the same namespace/code, invalid scales, cyclic predecessor relations and ambiguous aliases. Build immutable indexed snapshot; compare with prior revision, produce reviewable diff; authorize activation, atomically publish revision and audit receipt. On failure retain previous verified snapshot and report stale state. Do not accept remote updates implicitly. Resolve by namespace, code, effective date and pinned revision; ambiguous or absent resolution returns typed error. Pagination binds revision and cursor; deterministic ordering by namespace/code/effective date. Keep historical snapshots referenced by records.

### Integration and resilience
currency resolution returns immutable definition reference; posting binds unit ID, definition revision and quantization policy. Display names localized separately. Export includes referenced definitions and provenance; import verifies conflicts before activation. Offline operation uses locally approved snapshots, no central service. Catalogue updates cannot rewrite existing balances. Per-deployment resource budgets bound bytes, rows and validation work; no arbitrary global currency count. Use Safe Rust, no secret material; protect registry writes with scoped administrative authorization and audit. Read-only public catalogue projection excludes private local unit metadata unless authorized. Legacy catalogue is a bootstrap candidate, not proof of current ISO completeness; migrate each code with explicit historical mapping and quarantine ambiguity.

### Acceptance criteria
1. Duplicate or overlapping definitions rejected atomically.
2. Unknown scale never defaults to two.
3. Retired unit resolves for historical date but not new posting without policy.
4. Same code in two namespaces remains distinct.
5. Redenomination preserves old records and explicit conversion evidence.
6. Invalid signature/digest leaves active snapshot unchanged.
7. Concurrent readers see one complete revision.
8. Offline restore reproduces historical lookup.
9. Pagination has no duplicates or omissions within snapshot.
10. Large catalogue and malformed inputs respect configurable budgets.

Freeze requires authoritative dataset licensing/provenance review, consumer and schema reconciliation, nested instructions and tests. No external catalogue verification or runtime tests performed.
