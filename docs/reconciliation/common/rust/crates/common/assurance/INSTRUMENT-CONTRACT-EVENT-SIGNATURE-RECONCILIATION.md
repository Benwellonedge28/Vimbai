# Batch 129 — Instrument, contract and event signatures
Fresh complete common/src/ledger.rs at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 59a910da33250918945d6c4d50e9ce5c8f9facb4. Numeric JSON passes through f64; malformed/missing amounts become zero; missing party/type becomes empty; linear party lookup. Preserve legacy first-appearance ordering only in qualified adapter. No authoritative replay in Common. Other evidence from Batch 108.
Proposed signatures only. Borrow immutable inputs; owned results; budget failures propagate through typed errors. Snapshot edition and effective/knowledge cutoff must be bound where historical selection occurs. No I/O or posting. Type names and provider edges require qualification.
### FC-268 — `src/contracts/amendments/lineage.rs`
```rust
pub fn validate_lineage(revision: &ContractRevision, snapshot: &ContractSnapshot, budget: &mut WorkBudget) -> Result<(), ContractError>;
```
Reject cycles and missing parents; preserve competing amendments.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-269 — `src/contracts/amendments/mod.rs`
Assembly only: lineage.rs. Verify visibility and no duplicate implementations.

### FC-270 — `src/contracts/evidence/mod.rs`
Assembly only: validation.rs. Verify visibility and no duplicate implementations.

### FC-271 — `src/contracts/evidence/validation.rs`
```rust
pub fn validate_evidence(evidence: &ContractEvidence, revision: &ContractRevision, budget: &mut WorkBudget) -> Result<EvidenceAssessment, ContractError>;
```
Bind evidence to revision; authenticity external.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-272 — `src/contracts/identity/mod.rs`
Assembly only: revisions.rs. Verify visibility and no duplicate implementations.

### FC-273 — `src/contracts/identity/revisions.rs`
```rust
pub fn resolve_revision(id: &ContractRevisionId, snapshot: &ContractSnapshot, budget: &mut WorkBudget) -> Result<ContractRevision, ContractError>;
```
No silent latest substitution.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-274 — `src/contracts/mod.rs`
Assembly only: amendments, evidence, identity, terms. Verify visibility and no duplicate implementations.

### FC-275 — `src/contracts/terms/consideration.rs`
```rust
pub fn consideration(terms: &ContractTerms, budget: &mut WorkBudget) -> Result<Vec<ConsiderationTerm>, ContractError>;
```
Preserve currency and nonmonetary consideration; no posting.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-276 — `src/contracts/terms/contingencies.rs`
```rust
pub fn contingencies(terms: &ContractTerms, budget: &mut WorkBudget) -> Result<Vec<Condition>, ContractError>;
```
Unknown condition remains unknown.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-277 — `src/contracts/terms/mod.rs`
Assembly only: consideration.rs, contingencies.rs, rights.rs, schedules.rs. Verify visibility and no duplicate implementations.

### FC-278 — `src/contracts/terms/rights.rs`
```rust
pub fn rights(terms: &ContractTerms, budget: &mut WorkBudget) -> Result<Vec<RightReference>, ContractError>;
```
Distinguish right from exercised right.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-279 — `src/contracts/terms/schedules.rs`
```rust
pub fn schedule(terms: &ContractTerms, calendar: &CalendarEdition, budget: &mut WorkBudget) -> Result<Vec<ScheduledObligation>, ContractError>;
```
Explicit calendar and date conventions.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-280 — `src/financial_instruments/classification/evidence.rs`
```rust
pub fn classification_evidence(instrument: &InstrumentDefinition, scheme: &SchemeEdition, budget: &mut WorkBudget) -> Result<ClassificationEvidence, InstrumentError>;
```
No accounting classification verdict.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-281 — `src/financial_instruments/classification/mod.rs`
Assembly only: evidence.rs. Verify visibility and no duplicate implementations.

### FC-282 — `src/financial_instruments/history/mod.rs`
Assembly only: revisions.rs. Verify visibility and no duplicate implementations.

### FC-283 — `src/financial_instruments/history/revisions.rs`
```rust
pub fn resolve_revision(id: &InstrumentRevisionId, snapshot: &InstrumentSnapshot, budget: &mut WorkBudget) -> Result<InstrumentRevision, InstrumentError>;
```
Immutable revision and lineage.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-284 — `src/financial_instruments/identity/mod.rs`
Assembly only: registry.rs. Verify visibility and no duplicate implementations.

### FC-285 — `src/financial_instruments/identity/registry.rs`
```rust
pub fn resolve_instrument(id: &InstrumentId, snapshot: &InstrumentSnapshot, budget: &mut WorkBudget) -> Result<InstrumentDefinition, InstrumentError>;
```
Reject unknown identity.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-286 — `src/financial_instruments/mod.rs`
Assembly only: classification, history, identity, terms. Verify visibility and no duplicate implementations.

### FC-287 — `src/financial_instruments/terms/cash_flows.rs`
```rust
pub fn cash_flows(terms: &InstrumentTerms, context: &PayoffContext, budget: &mut WorkBudget) -> Result<Vec<ContractualCashFlow>, InstrumentError>;
```
Distinguish conditional from fixed flows.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-288 — `src/financial_instruments/terms/collective.rs`
```rust
pub fn collective_terms(terms: &CollectiveTerms, budget: &mut WorkBudget) -> Result<ParticipationTerms, InstrumentError>;
```
No fabricated NAV.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-289 — `src/financial_instruments/terms/contingent.rs`
```rust
pub fn contingent_payoff(terms: &ContingentTerms, evidence: &ConditionEvidence, budget: &mut WorkBudget) -> Result<PayoffOutcome, InstrumentError>;
```
Unresolved conditions not zero.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-290 — `src/financial_instruments/terms/debt.rs`
```rust
pub fn debt_schedule(terms: &DebtTerms, calendar: &CalendarEdition, budget: &mut WorkBudget) -> Result<Vec<ContractualCashFlow>, InstrumentError>;
```
Exact principal and explicit accrual convention.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-291 — `src/financial_instruments/terms/derivatives.rs`
```rust
pub fn derivative_payoff(terms: &DerivativeTerms, observation: &QualifiedObservation, budget: &mut WorkBudget) -> Result<PayoffOutcome, InstrumentError>;
```
Payoff not fair value; reject missing observation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-292 — `src/financial_instruments/terms/equity.rs`
```rust
pub fn equity_rights(terms: &EquityTerms, budget: &mut WorkBudget) -> Result<EquityRights, InstrumentError>;
```
No assumed dividend or market value.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-293 — `src/financial_instruments/terms/mod.rs`
Assembly only: cash_flows.rs, collective.rs, contingent.rs, debt.rs, derivatives.rs, equity.rs. Verify visibility and no duplicate implementations.

### FC-294 — `src/economic_events/effects/mod.rs`
Assembly only: references.rs. Verify visibility and no duplicate implementations.

### FC-295 — `src/economic_events/effects/references.rs`
```rust
pub fn validate_effect_refs(event: &EconomicOccurrence, refs: &[EffectReference], budget: &mut WorkBudget) -> Result<(), EventError>;
```
References only; no journal creation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-296 — `src/economic_events/evidence/mod.rs`
Assembly only: provenance.rs. Verify visibility and no duplicate implementations.

### FC-297 — `src/economic_events/evidence/provenance.rs`
```rust
pub fn validate_provenance(event: &EconomicOccurrence, evidence: &OccurrenceEvidence, budget: &mut WorkBudget) -> Result<EvidenceAssessment, EventError>;
```
Bind occurrence and evidence revision.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-298 — `src/economic_events/facts/mod.rs`
Assembly only: resources.rs. Verify visibility and no duplicate implementations.

### FC-299 — `src/economic_events/facts/resources.rs`
```rust
pub fn validate_resources(facts: &[ResourceFact], budget: &mut WorkBudget) -> Result<(), EventError>;
```
Qualified quantities and currency; no inventory mutation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-300 — `src/economic_events/identity/mod.rs`
Assembly only: occurrence.rs. Verify visibility and no duplicate implementations.

### FC-301 — `src/economic_events/identity/occurrence.rs`
```rust
pub fn validate_occurrence(event: &EconomicOccurrence, budget: &mut WorkBudget) -> Result<OccurrenceId, EventError>;
```
Distinct occurrence and idempotency identity.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-302 — `src/economic_events/mod.rs`
Assembly only: effects, evidence, facts, identity, relationships, taxonomy, temporal. Verify visibility and no duplicate implementations.

### FC-303 — `src/economic_events/relationships/causality.rs`
```rust
pub fn validate_causality(graph: &CausalGraph, budget: &mut WorkBudget) -> Result<(), EventError>;
```
Reject cycles in asserted causal precedence; no inferred causation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-304 — `src/economic_events/relationships/mod.rs`
Assembly only: causality.rs. Verify visibility and no duplicate implementations.

### FC-305 — `src/economic_events/taxonomy/kinds.rs`
```rust
pub fn resolve_kind(id: &EventKindId, snapshot: &EventTaxonomy, budget: &mut WorkBudget) -> Result<EventKind, EventError>;
```
Versioned taxonomy; unknown kind fails.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-306 — `src/economic_events/taxonomy/mod.rs`
Assembly only: kinds.rs. Verify visibility and no duplicate implementations.

### FC-307 — `src/economic_events/temporal/mod.rs`
Assembly only: occurrence.rs. Verify visibility and no duplicate implementations.

### FC-308 — `src/economic_events/temporal/occurrence.rs`
```rust
pub fn validate_occurrence_time(time: &OccurrenceTime, budget: &mut WorkBudget) -> Result<OccurrenceTime, EventError>;
```
Separate effective, observed and recorded times.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.


## Batch 184 — Contracts, financial instruments and economic events enrichment

See `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` for FC-268–308, 41 contracts (18 assembly, 23 functional). Cumulative 308/487 enriched. Pinned ledger.rs inspected; no Rust execution; all admissions pending.
