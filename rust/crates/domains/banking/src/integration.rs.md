# integration.rs design contract

**Contract:** TRUST9-040 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/integration.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Recheck provider grant, Book and scope before qualified handoff. External provider receipt is not financial commit.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankIntegrationGrantUnavailable prevents external call. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-040-A1

Expired grant causes zero provider calls and aggregate remains incomplete. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Separate active connection from actual provider evidence

[Review scope](../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `42a81d24a493581fd626d58385601591f9036b9d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Banking connection owner

**Typed input and preconditions:** ConnectionId, scoped account identity, state and independent feed receipt; pinned active sync can stamp time and disconnect retains record..

**Required result:** Keep historical connection; distinguish SyncRecorded from observed import coverage and Disconnected from deleted.

**Failure/no-effect boundary:** Sync timestamp no proof of authentic provider coverage or posting.

**Acceptance cases (NotRun):**

- B112-16-A: Active legacy sync updates timestamp while coverage Pending.
- B112-16-B: Disconnected connection remains historical and refuses a new sync.


## Bank availability separates placeholder, observed and spendable

### Ownership

This file owns qualified Banking account balance categories and freshness.

### Does not own

This file does not own making external transfers or treating provider placeholders as custody proof.

### Invariants

Preserve legacy balance responses as compatibility. Separately project observed, available and restricted amounts with independent source and observation cutoff. A caller may not subtract a restriction from a legacy observation to assert spendable cash unless authoritative basis and completeness qualify. Degraded state never silently emits verified zero.

### Integration

~~~text
Resolved bank mapping and authorized owner balance observation
   ↓
Bank availability separates placeholder, observed and spendable
   ↓
Treasury and reconciliation readers
~~~

### Scalability

Read bounded views per account and currency cut, with explicit missing coverage.

### Determinism

Original scoped bank account, currency, source edition and observed basis pin any derived view.

### Resource safety

Do not disclose cross-Book account references and never initiate a transfer on read.

### Errors

BalanceUnverified, AvailabilityBasisMissing, StaleObservation.

### Serialization

Account/source revision, exact amount per category and currency, time and readiness reason.

### Testing

**Proposed; NotRun.** Legacy USD 0 placeholder and observed USD 100 with USD 20 restriction do not prove USD 80 spendable. A verified available amount is shown separately.


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the integration module surface contract for Banking `integration`. The planned target `src/integration/mod.rs` appears in the [pinned master](../BANKING-DESIGN.md) at source line 1043.

Future planned module rust/crates/domains/banking/src/integration/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../BANKING-DESIGN.md) line 1027.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Observe only explicit allowed read scopes using approved connectors and no credential exposure. Recheck current permission before refresh or export. Do not call arbitrary destinations or request bank transfers/authorizations from read scopes. Expose exact direct child interfaces: `account_discovery.rs`, `account_linking.rs`, `banking_connection.rs`, `connection_capability.rs`, `connection_definition.rs`, `connection_disconnect.rs`, `connection_health.rs`, `connection_history.rs`, `connection_lifecycle.rs`, `connection_registry.rs`, `connection_status.rs`, `connection_sync.rs`, `legacy_integration_adapter.rs`. Separately owned sibling provider dependencies: `src/providers/contracts/mod.rs`, `src/providers/profiles/mod.rs`, `src/providers/provider.rs`, `src/providers/provider_availability.rs`, `src/providers/provider_capabilities.rs`, `src/providers/provider_descriptor.rs`, `src/providers/provider_error.rs`, `src/providers/provider_id.rs`, `src/providers/provider_registry.rs`, `src/providers/provider_version.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](integration.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: The existing flat integration source remains the only active root. The 13 direct integration children compose connection descriptors, while separately located provider children remain distinct dependencies, never aliases or integration exports. Provider capability, request and observed connection outcome do not authorize operations. Exact direct child designs: `account_discovery.rs.md`, `account_linking.rs.md`, `banking_connection.rs.md`, `connection_capability.rs.md`, `connection_definition.rs.md`, `connection_disconnect.rs.md`, `connection_health.rs.md`, `connection_history.rs.md`, `connection_lifecycle.rs.md`, `connection_registry.rs.md`, `connection_status.rs.md`, `connection_sync.rs.md`, `legacy_integration_adapter.rs.md`.

# Integration

```text
authorized read-only bank source, scoped account grant and provider contract
   ↓
integration module surface
   ↓
bounded banking data adapter
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentRevoked`, `ProviderUnsupported`, `AccessDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConnectionId`, `AccountScope`, `ProviderRef`, `ConsentRef`, `GrantEdition`, `Capability`, `ObservedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture C1 has descriptor, pending disconnect request and provider capability observed; review 13 exact direct integration children plus independent provider facade references, preserve current caller imports, no actual disconnect or network activity.

Apply [G](../BANKING-ACCEPTANCE-157.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/banking/src/integration.rs` to the master-planned future façade `rust/crates/domains/banking/src/integration/mod.rs` (master `rust/crates/domains/banking/BANKING-DESIGN.md:1027`). The current flat module remains the single active implementation. Current source SHA-256: `2e6fa82859cb904b44e119bf354df5bf053b279c8ee2e4bb8e8e3e2b0bb55ec7`, predecessor design SHA-256: `c53ab5d724076398c03eb6ec852b83fe3dbf7cdda24bc76ccaa4243b060bee51`. The current owner contract describes: Recheck provider grant, Book and scope before qualified handoff. External provider receipt is not financial commit.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 13 of 13 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `integration.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `connect` (L51), `list_connections` (L98), `sync` (L107), `list_connection_transactions` (L134), `reconcile_bank_transaction` (L158), `disconnect` (L194), `balance_of` (L213), `amount_text` (L230).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
integration flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`banking_connection.rs.md`](integration/banking_connection.rs.md) (SHA-256 `900212ed2196e349606501b0be535836406f4ef5b6ee5dcfe54ba10ce7211e03`).
- [`connection_definition.rs.md`](integration/connection_definition.rs.md) (SHA-256 `5637761b5a0fc5355fed81e9f336f4b7db1766e8ab31f6d192af80e30301918a`).
- [`connection_registry.rs.md`](integration/connection_registry.rs.md) (SHA-256 `78290313813a2707273f5d06b07832db4307db8d31d6e5e281b17fea5ba4265b`).
- [`connection_capability.rs.md`](integration/connection_capability.rs.md) (SHA-256 `ad05135552e46a75b4744db3d82fbfd468f50a84cbcc08167e620c7c4cefda2c`).
- [`connection_status.rs.md`](integration/connection_status.rs.md) (SHA-256 `4911f24ba9683cdeb6dcd44e7758e23f143b7747f2b8ea1498f52d19429be2c6`).
- [`connection_health.rs.md`](integration/connection_health.rs.md) (SHA-256 `614574f6f97b604869613cf686ff7d946845c2ad7a168c8fbb17bbd400398f83`).
- [`connection_lifecycle.rs.md`](integration/connection_lifecycle.rs.md) (SHA-256 `153c95d9a31b5c2d5e5f6b6925fef4694a346a047bb573f3f6d4b3771fd8d5d5`).
- [`connection_history.rs.md`](integration/connection_history.rs.md) (SHA-256 `bf0711336a202c2899ac0eb11c30bb3389897d70978e1febc0c53cab1514c36c`).
- [`account_discovery.rs.md`](integration/account_discovery.rs.md) (SHA-256 `fa88dbad505fffdd8ba3d85bc53c8cb32ade4fbfc23b34d30b9d60ff36a49bb6`).
- [`account_linking.rs.md`](integration/account_linking.rs.md) (SHA-256 `4b14cf50752d97450a718fd00147ffa387398dbc7554bf68ddfd815cdccb9255`).
- [`connection_sync.rs.md`](integration/connection_sync.rs.md) (SHA-256 `84dae2aa4d0f642c682cfcf1b29dfec06285afb8ef0eb90c9d06bd1c0b40653f`).
- [`connection_disconnect.rs.md`](integration/connection_disconnect.rs.md) (SHA-256 `5b1b9d6f13a0c2804c31f6fab952ac142c0ef203dff4c2cfce77aa852ba49c34`).
- [`legacy_integration_adapter.rs.md`](integration/legacy_integration_adapter.rs.md) (SHA-256 `e5a95ac7331d63a7df89f6b83d2ead026c6bea75faf54968a78d50c7f5129a42`).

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

**Proposed EXT142-FACADE-4650 (NotRun).** Compare the pinned `connect` declaration at source line 51 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_disconnected_account_is_not_swept`, `a_second_connection_to_the_same_account_is_refused`, `a_connection_opens_against_an_account_it_can_be_asked_about`, `a_sync_of_a_disconnected_account_is_refused`, `a_sync_records_its_moment_on_the_connection`, `a_transaction_is_only_reconciled_through_its_own_connection`, `reconciling_a_transaction_marks_it_reconciled_for_both_doors`, `disconnecting_keeps_the_connection`, `the_transactions_of_one_connection_are_paged` No source migration, build, or runtime acceptance was performed.
