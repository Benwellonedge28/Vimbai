# currency.rs design contract

**Contract:** TRUST9-039 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/currency.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind exact currency metadata and meaning to observation cut, treat rate proof as separately owned.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankCurrencyUnknown yields no qualified conversion. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-039-A1

Equal numbers with different currencies are distinct typed values. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Name directed quote path and calendar cut

[Review scope](../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `9c3b784e961a967346b109a45e2ecfe3f73e5d53`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Banking FX reads; quote authority independent

**Typed input and preconditions:** Observed cut, direct/inverse/cross rule version, directed pair, quoted amount and method scale; pinned legacy chooses direct then inverse then USD path..

**Required result:** Keep exact target rounding per qualified method and evidence used for every leg; no settlement implication.

**Failure/no-effect boundary:** No rate fallback without scoped provenance; if exact eligible path missing, no qualified value.

**Acceptance cases (NotRun):**

- B112-18-A: Eligible direct rate suppresses inverse and cross candidates.
- B112-18-B: Where direct missing, explicit inverse/cross path qualifies only with complete quote lineage and matching cut.


## Reconciled implementation contract: Currency

### Ownership

This file owns Currency evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Historical Currency mappings remain scoped by original provider context where applicable; display conversions cannot make booked or restricted balances verified available.

### Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Currency
   ↓
Authorized evidence, historical review, reconciliation and advisory consumers
~~~

### Scalability

Page by stable scoped original keys and a qualified cutoff; expose incomplete coverage independent of measure.

### Determinism

Keep original identities, evidence roles, owner revisions, exact quantities and effective/recorded scope distinct.

### Resource safety

Safe Rust only; use bounded work and retained evidence; honor cancellation without any inferred business effects.

### Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, UnsupportedEdition or NotEvaluated.

### Serialization

Serialize versioned source references, scope and exact typed units; unknown, withheld, zero and unusable remain distinguishable.

### Testing

**Proposed; NotRun.** An account carries placeholder USD 0, observed USD 100 and a USD 20 restriction. Report each separately; do not assert spendable USD 80 without qualified bank availability and the defined basis. Additional module case: Replay unchanged list_currencies response at original scoped cut and compare strengthened qualification independently. Keep missing, exact zero and booked USD100 distinct from USD20 verified available. Expected: Historical Currency mappings remain scoped by original provider context where applicable; display conversions cannot make booked or restricted balances verified available.


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the currency module surface contract for Banking `currency`. The planned target `src/currency/mod.rs` appears in the [pinned master](../BANKING-DESIGN.md) at source line 2067.

Future planned module rust/crates/domains/banking/src/currency/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../BANKING-DESIGN.md) line 2067.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Read and record only evidence; initiation, custody, execution and legally binding orders are out of scope. Distinguish authorization, instruction, clearing, booked, reversal and externally verified settlement. FX needs qualified direction and source; initial amount cannot prove conversion. Expose declared child interfaces: `account_currency_configuration.rs`, `banking_currency_reference.rs`, `currency_availability.rs`, `currency_precision_reference.rs`, `currency_registry_reference.rs`, `currency_validation.rs`, `legacy_currency_adapter.rs`, `supported_currency_profile.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](currency.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: The existing flat currency source remains the active root; eight planned direct child contracts retain exact currency metadata, conversion reference and value provenance without implicit new financial effects. Exact direct child designs: `account_currency_configuration.rs.md`, `banking_currency_reference.rs.md`, `currency_availability.rs.md`, `currency_precision_reference.rs.md`, `currency_registry_reference.rs.md`, `currency_validation.rs.md`, `legacy_currency_adapter.rs.md`, `supported_currency_profile.rs.md`.

# Integration

```text
authorized observations from bank/payment sources
   ↓
currency module surface
   ↓
settlement evidence and review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible currency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `QuoteMissing`, `SourceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `SourceRef`, `InstrumentId`, `OperationId`, `Amount`, `Currency`, `Direction`, `ValueDate`, `SettlementRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture EUR0 observed and USD0 observed remain distinct by currency, no conversion evidence inferred; exact eight children and existing imports unchanged.

Apply [F](../BANKING-ACCEPTANCE-157.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
