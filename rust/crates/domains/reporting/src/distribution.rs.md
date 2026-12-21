# distribution.rs design contract

**Contract:** TRUST7-071 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/distribution.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Stage exact authorized recipient/report edition and recheck immediately before release. Rendering is not delivery.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReportRecipientStale withholds access and dispatch. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-071-A1

Revoke after rendering and observe no release despite existing draft. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Freeze audience and verify transport outcome

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `1d06607a1d1dadfcc2aed94b216de9d8c474913c`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Reporting owns delivery plan; approved transport provides independent receipts.

**Typed input and preconditions:** Scoped report revision and digest, approved frozen recipient set, DispatchId per recipient, attempt and provider evidence.

**Required result:** Keep planned, submitted, accepted, delivered and unknown states distinct. Update by append-only matched outcome; acceptance for queueing is not delivery. Dispatch identity is bound to exact recipient and artifact.

**Failure/no-effect boundary:** Unknown requires lookup by original DispatchId; never redispatch under new ID or route to a modified recipient list. Inactive or unapproved scopes enqueue none.

**Acceptance cases (NotRun):**

- B104-21-A: Provider accepts for delivery without proving completion: Accepted, not Delivered.
- B104-21-B: Late duplicate matched receipt does not add terminal effect; evidence bound to another artifact cannot mutate earlier history.


## Per-recipient distribution completion

### Ownership

Reporting owns a frozen report edition/audience and its aggregate delivery projection.

### Does not own

It does not own transport success, recipient processing or approval of another report edition.

### Invariants

The legacy distributor records a sent log with a recipient list. Retain that response without treating it as delivery evidence. A qualified edition tracks each approved recipient and channel separately. A queued receipt qualifies only Accepted; a scoped transport delivery receipt can qualify Delivered. None establishes recipient processing. A revoked recipient is recorded as Withheld, never silently removed from the original denominator. Report partial completion when only a subset qualifies; an edition with no eligible or no attempted recipients cannot display all delivered.

### Integration

~~~text
Approved report edition + frozen audience
   ↓
Reporting per-recipient ledger of distribution evidence
   ↓
Qualified reporting view and transport reconciliation
~~~

### Scalability

Process bounded ordered pages against one audience snapshot; missing pages leave completion unknown.

### Determinism

Use the edition ID, exact artifact ref, recipient ID, channel and original dispatch ID as the match scope. Delivery IDs have one logical recipient and artifact.

### Resource safety

Use safe Rust, minimum recipient references and current recipient checks immediately before disclosure; no recipient contents in aggregate metrics.

### Errors

AudienceChanged prevents a new recipient from inheriting approval; RecipientWithheld, TransportOutcomeUnknown and EvidenceMismatch do not create an extra send.

### Serialization

Carry edition/audience revision and per-recipient terminal disposition, separately counting delivered, accepted only, withheld, failed and unknown. Keep distinct transport and receiver proof kinds.

### Testing

**Proposed; NotRun.** Three approved recipients: two have qualified deliveries and one has provider acceptance only. Display 2 delivered of 3 planned. If the third is revoked before sending, show it withheld, not 3 of 3 or all delivered. No duplicate send after a lost acknowledgement.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/distribution.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/reporting/REPORTING-DESIGN.md` line 1901; direct owner-local child documentation verified: distribution_context.rs, distribution_request.rs, distribution_identity.rs, distribution_policy.rs, recipients/mod.rs, subscriptions/mod.rs, channels/mod.rs, delivery/mod.rs, history/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Distribution root exposes request, artifact edition, recipient descriptor and independently supplied delivery observation as distinct metadata; no external distribution.

Proposed acceptance (NotRun): Fixture D1 contains recorded recipient descriptor but missing delivery evidence; D2 has supplied receipt pointer. View distinguishes evidence coverage and no report sent.

Named existing case: `rust/crates/domains/reporting/REPORTING-ACCEPTANCE-155.md#h` (NotRun).

### Ownership

This file owns the distribution module surface contract for Reporting `distribution`. The planned target `src/distribution/mod.rs` appears in the [pinned master](../REPORTING-DESIGN.md) at source line 1901.

### Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

### Invariants

A recipient list or scheduling success is not proof of dispatch, acceptance or delivery. Recheck audience before effect. Use a stable operation and occurrence ID; uncertain outcomes resolve before retries. No real communication is performed by the package. Expose only declared child interfaces: `channels/`, `delivery/`, `distribution_context.rs`, `distribution_identity.rs`, `distribution_policy.rs`, `distribution_request.rs`, `history/`, `recipients/`, `subscriptions/`. Import does not render, publish, transmit or grant access. Keep the [existing flat module](distribution.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved report edition and current scoped recipients
   ↓
distribution module surface
   ↓
qualified delivery handoff and status review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

### Scalability

No semantic limit is imposed on eligible distribution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `AuthorityRevoked`, `OutcomeUnknown`, `ReceiptMissing`, `ScheduleConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ReportId`, `Edition`, `OperationId`, `RecipientRef`, `Channel`, `PolicyEdition`, `ProviderReceipt`, `Outcome`, `ScheduleOccurrence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [H](../REPORTING-ACCEPTANCE-155.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/reporting/src/distribution.rs` to the master-planned future façade `rust/crates/domains/reporting/src/distribution/mod.rs` (master `rust/crates/domains/reporting/REPORTING-DESIGN.md:1901`). The current flat module remains the single active implementation. Current source SHA-256: `a4bf07ec8ca52040471c168787d8f6e1e0e59d2209b0fe97fc52c1b4890885e5`, predecessor design SHA-256: `db14b799113e177303cd443b0ee3d896c07261f02e04cf94dd0700982aedd801`. The current owner contract describes: Stage exact authorized recipient/report edition and recheck immediately before release. Rendering is not delivery.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 4 of 4 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `distribution.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_list` (L133), `list_lists` (L160), `create_subscription` (L165), `list_subscriptions` (L226), `distribute_report` (L240), `list_logs` (L281).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
distribution flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`distribution_context.rs.md`](distribution/distribution_context.rs.md) (SHA-256 `f6887893c17911616eba63baeb73d2356b8f7d17160d4ac5d3bc5b30f70b31cf`).
- [`distribution_request.rs.md`](distribution/distribution_request.rs.md) (SHA-256 `746a99eee9973f99ebe4123bd56e44d6659183de2bbdc11b329eeb1147b5e167`).
- [`distribution_identity.rs.md`](distribution/distribution_identity.rs.md) (SHA-256 `90208ae48424bd14964ae8d36ea4d2143b7ed22e21144491006c3db4ec3a13fc`).
- [`distribution_policy.rs.md`](distribution/distribution_policy.rs.md) (SHA-256 `23ed38276ae56defef13447bd4fbefb9e755e583f878a7ae58e67df0891aeceb`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-9237 (NotRun).** Compare the pinned `create_list` declaration at source line 133 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_list_that_names_no_channel_is_an_email_list`, `a_subscription_needs_a_list_that_exists`, `a_subscription_runs_on_one_of_four_frequencies`, `a_distribution_is_recorded_against_the_subscription_and_keeps_its_recipients`, `a_distribution_goes_over_the_lists_first_channel`, `an_inactive_subscription_is_refused_rather_than_quietly_sending_nothing`, `a_subscription_narrows_to_the_active_ones`, `a_log_listing_keeps_the_newest_and_narrows_to_one_subscription`, `another_books_list_is_not_mine_to_subscribe` No source migration, build, or runtime acceptance was performed.
