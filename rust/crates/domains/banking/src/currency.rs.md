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
