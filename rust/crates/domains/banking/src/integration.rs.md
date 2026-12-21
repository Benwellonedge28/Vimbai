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
