# Batch 184 — Contracts, financial instruments and economic events implementation work packages

Design only. Fresh pinned ledger.rs inspection: commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 59a910da33250918945d6c4d50e9ce5c8f9facb4. Numeric JSON uses f64; malformed amounts become zero; missing party/type becomes empty; linear party lookup. This is legacy projection only, not authoritative occurrence or ledger processing. No Rust execution. No new paths or dependency admission.

## FC-268 — `src/contracts/amendments/lineage.rs`

- **Responsibility:** Validate amendment lineage
- **Inputs:** Prior revision, successor, effective date, scope
- **Outputs:** Revision graph
- **Invariant:** No destructive rewrite
- **Failure:** Cycle or conflicting successor
- **Semantic prerequisite:** identity/revisions.rs
- **Acceptance:** Backdated amendment preserves earlier knowledge

**Inherited interface:**

```rust
pub fn validate_lineage(revision: &ContractRevision, snapshot: &ContractSnapshot, budget: &mut WorkBudget) -> Result<(), ContractError>;
```
Reject cycles and missing parents; preserve competing amendments.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Reject cycles and missing parents; preserve competing amendments. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-268 | `src/contracts/amendments/lineage.rs` | 2 | 6 | FC-273 |  | Backdated amendment preserves earlier knowledge |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-269 — `src/contracts/amendments/mod.rs`

- **Responsibility:** Declare and curate contracts/amendments module
- **Inputs:** Qualified child declarations: src/contracts/amendments/lineage.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/amendments/lineage.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: lineage.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/contracts/amendments/lineage.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-269 | `src/contracts/amendments/mod.rs` | 3 | 7 | FC-268 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-270 — `src/contracts/evidence/mod.rs`

- **Responsibility:** Declare and curate contracts/evidence module
- **Inputs:** Qualified child declarations: src/contracts/evidence/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/evidence/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: validation.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/contracts/evidence/validation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-270 | `src/contracts/evidence/mod.rs` | 3 | 10 | FC-271 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-271 — `src/contracts/evidence/validation.rs`

- **Responsibility:** Validate contract evidence references
- **Inputs:** Revision, source digest, provenance, completeness
- **Outputs:** Evidence status
- **Invariant:** Digest not proof of enforceability
- **Failure:** Missing source or mismatch
- **Semantic prerequisite:** identity/revisions.rs; Common cryptography
- **Acceptance:** Matching digest alone cannot establish consent

**Inherited interface:**

```rust
pub fn validate_evidence(evidence: &ContractEvidence, revision: &ContractRevision, budget: &mut WorkBudget) -> Result<EvidenceAssessment, ContractError>;
```
Bind evidence to revision; authenticity external.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Bind evidence to revision; authenticity external. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-271 | `src/contracts/evidence/validation.rs` | 2 | 9 | FC-273 | FC-115 | Matching digest alone cannot establish consent |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-272 — `src/contracts/identity/mod.rs`

- **Responsibility:** Declare and curate contracts/identity module
- **Inputs:** Qualified child declarations: src/contracts/identity/revisions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/identity/revisions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: revisions.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/contracts/identity/revisions.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-272 | `src/contracts/identity/mod.rs` | 2 | 6 | FC-273 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-273 — `src/contracts/identity/revisions.rs`

- **Responsibility:** Identify contract and immutable revisions
- **Inputs:** Namespace, contract ID, revision, dates
- **Outputs:** Qualified revision reference
- **Invariant:** Revision distinct from identity
- **Failure:** Conflicting revision binding
- **Semantic prerequisite:** Common identifiers and versions
- **Acceptance:** Same contract retains multiple revisions

**Inherited interface:**

```rust
pub fn resolve_revision(id: &ContractRevisionId, snapshot: &ContractSnapshot, budget: &mut WorkBudget) -> Result<ContractRevision, ContractError>;
```
No silent latest substitution.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** No silent latest substitution. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-273 | `src/contracts/identity/revisions.rs` | 1 | 5 |  | FC-135, FC-140 | Same contract retains multiple revisions |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-274 — `src/contracts/mod.rs`

- **Responsibility:** Declare and curate contracts module
- **Inputs:** Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/amendments/mod.rs; src/contracts/evidence/mod.rs; src/contracts/identity/mod.rs; src/contracts/terms/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: amendments, evidence, identity, terms. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-274 | `src/contracts/mod.rs` | 4 | 15 | FC-269, FC-270, FC-272, FC-277 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-275 — `src/contracts/terms/consideration.rs`

- **Responsibility:** Describe promised consideration
- **Inputs:** Party reference, amount or quantity, currency or unit
- **Outputs:** Typed consideration term
- **Invariant:** Promise not settlement
- **Failure:** Missing unit or party
- **Semantic prerequisite:** Common Money; Units
- **Acceptance:** Noncash consideration remains noncash

**Inherited interface:**

```rust
pub fn consideration(terms: &ContractTerms, budget: &mut WorkBudget) -> Result<Vec<ConsiderationTerm>, ContractError>;
```
Preserve currency and nonmonetary consideration; no posting.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Preserve currency and nonmonetary consideration; no posting. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-275 | `src/contracts/terms/consideration.rs` | 1 | 13 |  | FC-125, FC-176 | Noncash consideration remains noncash |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-276 — `src/contracts/terms/contingencies.rs`

- **Responsibility:** Describe conditional terms
- **Inputs:** Predicate reference, triggering evidence, alternative terms
- **Outputs:** Conditional term with unresolved state
- **Invariant:** Unknown condition not false
- **Failure:** Invalid predicate or missing branch
- **Semantic prerequisite:** identity/revisions.rs
- **Acceptance:** Unknown trigger cannot activate payment

**Inherited interface:**

```rust
pub fn contingencies(terms: &ContractTerms, budget: &mut WorkBudget) -> Result<Vec<Condition>, ContractError>;
```
Unknown condition remains unknown.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Unknown condition remains unknown. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-276 | `src/contracts/terms/contingencies.rs` | 2 | 6 | FC-273 |  | Unknown trigger cannot activate payment |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-277 — `src/contracts/terms/mod.rs`

- **Responsibility:** Declare and curate contracts/terms module
- **Inputs:** Qualified child declarations: src/contracts/terms/consideration.rs, src/contracts/terms/contingencies.rs, src/contracts/terms/rights.rs, src/contracts/terms/schedules.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/terms/consideration.rs; src/contracts/terms/contingencies.rs; src/contracts/terms/rights.rs; src/contracts/terms/schedules.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: consideration.rs, contingencies.rs, rights.rs, schedules.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/contracts/terms/consideration.rs, src/contracts/terms/contingencies.rs, src/contracts/terms/rights.rs, src/contracts/terms/schedules.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-277 | `src/contracts/terms/mod.rs` | 3 | 14 | FC-275, FC-276, FC-278, FC-279 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-278 — `src/contracts/terms/rights.rs`

- **Responsibility:** Describe rights and obligations
- **Inputs:** Parties, resource, direction, scope, validity
- **Outputs:** Typed term references
- **Invariant:** No legal enforcement decision
- **Failure:** Missing party or invalid scope
- **Semantic prerequisite:** identity/revisions.rs
- **Acceptance:** Right and obligation retain distinct directions

**Inherited interface:**

```rust
pub fn rights(terms: &ContractTerms, budget: &mut WorkBudget) -> Result<Vec<RightReference>, ContractError>;
```
Distinguish right from exercised right.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Distinguish right from exercised right. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-278 | `src/contracts/terms/rights.rs` | 2 | 6 | FC-273 |  | Right and obligation retain distinct directions |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-279 — `src/contracts/terms/schedules.rs`

- **Responsibility:** Describe contractual schedule
- **Inputs:** Dates, recurrence, calendar edition, term reference
- **Outputs:** Schedule occurrences
- **Invariant:** No posting or automatic settlement
- **Failure:** Invalid recurrence or resource exhaustion
- **Semantic prerequisite:** Calendar; identity/revisions.rs
- **Acceptance:** Holiday adjustment uses pinned calendar

**Inherited interface:**

```rust
pub fn schedule(terms: &ContractTerms, calendar: &CalendarEdition, budget: &mut WorkBudget) -> Result<Vec<ScheduledObligation>, ContractError>;
```
Explicit calendar and date conventions.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Explicit calendar and date conventions. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-279 | `src/contracts/terms/schedules.rs` | 2 | 12 | FC-273 | FC-190 | Holiday adjustment uses pinned calendar |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-280 — `src/financial_instruments/classification/evidence.rs`

- **Responsibility:** Bind instrument classification evidence
- **Inputs:** Instrument revision, scheme edition, source
- **Outputs:** Classification references
- **Invariant:** No accounting classification verdict
- **Failure:** Missing or ambiguous mapping
- **Semantic prerequisite:** identity/registry.rs; Classification
- **Acceptance:** Multiple candidates remain visible

**Inherited interface:**

```rust
pub fn classification_evidence(instrument: &InstrumentDefinition, scheme: &SchemeEdition, budget: &mut WorkBudget) -> Result<ClassificationEvidence, InstrumentError>;
```
No accounting classification verdict.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** No accounting classification verdict. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-280 | `src/financial_instruments/classification/evidence.rs` | 2 | 10 | FC-285 | FC-220 | Multiple candidates remain visible |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-281 — `src/financial_instruments/classification/mod.rs`

- **Responsibility:** Declare and curate financial_instruments/classification module
- **Inputs:** Qualified child declarations: src/financial_instruments/classification/evidence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_instruments/classification/evidence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: evidence.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/financial_instruments/classification/evidence.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-281 | `src/financial_instruments/classification/mod.rs` | 3 | 11 | FC-280 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-282 — `src/financial_instruments/history/mod.rs`

- **Responsibility:** Declare and curate financial_instruments/history module
- **Inputs:** Qualified child declarations: src/financial_instruments/history/revisions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_instruments/history/revisions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: revisions.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/financial_instruments/history/revisions.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-282 | `src/financial_instruments/history/mod.rs` | 3 | 7 | FC-283 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-283 — `src/financial_instruments/history/revisions.rs`

- **Responsibility:** Preserve instrument term changes
- **Inputs:** Prior revision, successor, effective and recorded dates
- **Outputs:** Versioned lineage
- **Invariant:** No retroactive overwrite
- **Failure:** Cycle or conflicting revision
- **Semantic prerequisite:** identity/registry.rs
- **Acceptance:** Earlier as-known terms remain reproducible

**Inherited interface:**

```rust
pub fn resolve_revision(id: &InstrumentRevisionId, snapshot: &InstrumentSnapshot, budget: &mut WorkBudget) -> Result<InstrumentRevision, InstrumentError>;
```
Immutable revision and lineage.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Immutable revision and lineage. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-283 | `src/financial_instruments/history/revisions.rs` | 2 | 6 | FC-285 |  | Earlier as-known terms remain reproducible |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-284 — `src/financial_instruments/identity/mod.rs`

- **Responsibility:** Declare and curate financial_instruments/identity module
- **Inputs:** Qualified child declarations: src/financial_instruments/identity/registry.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_instruments/identity/registry.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: registry.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/financial_instruments/identity/registry.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-284 | `src/financial_instruments/identity/mod.rs` | 2 | 6 | FC-285 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-285 — `src/financial_instruments/identity/registry.rs`

- **Responsibility:** Identify instruments and term editions
- **Inputs:** Namespace, ID, issuer reference, revision
- **Outputs:** Validated instrument reference
- **Invariant:** Ticker not identity
- **Failure:** Conflicting binding
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Reused ticker not merged

**Inherited interface:**

```rust
pub fn resolve_instrument(id: &InstrumentId, snapshot: &InstrumentSnapshot, budget: &mut WorkBudget) -> Result<InstrumentDefinition, InstrumentError>;
```
Reject unknown identity.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Reject unknown identity. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-285 | `src/financial_instruments/identity/registry.rs` | 1 | 5 |  | FC-135 | Reused ticker not merged |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-286 — `src/financial_instruments/mod.rs`

- **Responsibility:** Declare and curate financial_instruments module
- **Inputs:** Qualified child declarations: src/financial_instruments/classification/mod.rs, src/financial_instruments/history/mod.rs, src/financial_instruments/identity/mod.rs, src/financial_instruments/terms/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_instruments/classification/mod.rs; src/financial_instruments/history/mod.rs; src/financial_instruments/identity/mod.rs; src/financial_instruments/terms/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: classification, history, identity, terms. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/financial_instruments/classification/mod.rs, src/financial_instruments/history/mod.rs, src/financial_instruments/identity/mod.rs, src/financial_instruments/terms/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-286 | `src/financial_instruments/mod.rs` | 4 | 18 | FC-281, FC-282, FC-284, FC-293 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-287 — `src/financial_instruments/terms/cash_flows.rs`

- **Responsibility:** Describe conditional cash-flow terms
- **Inputs:** Amount expression, currency, date, condition
- **Outputs:** Cash-flow candidates
- **Invariant:** No actual settlement assertion
- **Failure:** Unknown condition or currency
- **Semantic prerequisite:** Contracts; Calendar; Common Money
- **Acceptance:** Unresolved coupon not zero

**Inherited interface:**

```rust
pub fn cash_flows(terms: &InstrumentTerms, context: &PayoffContext, budget: &mut WorkBudget) -> Result<Vec<ContractualCashFlow>, InstrumentError>;
```
Distinguish conditional from fixed flows.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Distinguish conditional from fixed flows. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | 1 | 16 |  | FC-125, FC-190, FC-274 | Unresolved coupon not zero |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-288 — `src/financial_instruments/terms/collective.rs`

- **Responsibility:** Describe pooled instrument terms
- **Inputs:** Unit rights, pool reference, redemption terms
- **Outputs:** Collective instrument descriptor
- **Invariant:** No NAV calculation
- **Failure:** Missing unit rights
- **Semantic prerequisite:** Contracts; identity/registry.rs
- **Acceptance:** Redemption restriction retained

**Inherited interface:**

```rust
pub fn collective_terms(terms: &CollectiveTerms, budget: &mut WorkBudget) -> Result<ParticipationTerms, InstrumentError>;
```
No fabricated NAV.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** No fabricated NAV. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-288 | `src/financial_instruments/terms/collective.rs` | 2 | 16 | FC-285 | FC-274 | Redemption restriction retained |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-289 — `src/financial_instruments/terms/contingent.rs`

- **Responsibility:** Describe contingent instrument obligations
- **Inputs:** Trigger evidence, cap, currency, expiry
- **Outputs:** Conditional payoff terms
- **Invariant:** Unknown trigger not satisfied
- **Failure:** Missing evidence or invalid cap
- **Semantic prerequisite:** Contracts; Common Money
- **Acceptance:** Guarantee not automatically paid

**Inherited interface:**

```rust
pub fn contingent_payoff(terms: &ContingentTerms, evidence: &ConditionEvidence, budget: &mut WorkBudget) -> Result<PayoffOutcome, InstrumentError>;
```
Unresolved conditions not zero.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Unresolved conditions not zero. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-289 | `src/financial_instruments/terms/contingent.rs` | 1 | 16 |  | FC-125, FC-274 | Guarantee not automatically paid |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-290 — `src/financial_instruments/terms/debt.rs`

- **Responsibility:** Describe debt instrument terms
- **Inputs:** Principal, rate convention, maturity, schedule
- **Outputs:** Debt descriptor
- **Invariant:** No accrual posting
- **Failure:** Invalid maturity or missing convention
- **Semantic prerequisite:** Contracts; Calendar; Financial Mathematics
- **Acceptance:** Floating coupon without fixing unresolved

**Inherited interface:**

```rust
pub fn debt_schedule(terms: &DebtTerms, calendar: &CalendarEdition, budget: &mut WorkBudget) -> Result<Vec<ContractualCashFlow>, InstrumentError>;
```
Exact principal and explicit accrual convention.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Exact principal and explicit accrual convention. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-290 | `src/financial_instruments/terms/debt.rs` | 1 | 16 |  | FC-190, FC-274 | Floating coupon without fixing unresolved |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-291 — `src/financial_instruments/terms/derivatives.rs`

- **Responsibility:** Describe derivative payoff expression
- **Inputs:** Underlying reference, strike, exercise terms, notional
- **Outputs:** Typed payoff expression
- **Invariant:** No valuation or execution
- **Failure:** Incompatible units or unknown underlying
- **Semantic prerequisite:** Contracts; Common numeric
- **Acceptance:** Option payoff at strike exactly zero

**Inherited interface:**

```rust
pub fn derivative_payoff(terms: &DerivativeTerms, observation: &QualifiedObservation, budget: &mut WorkBudget) -> Result<PayoffOutcome, InstrumentError>;
```
Payoff not fair value; reject missing observation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Payoff not fair value; reject missing observation. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-291 | `src/financial_instruments/terms/derivatives.rs` | 1 | 16 |  | FC-132, FC-274 | Option payoff at strike exactly zero |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-292 — `src/financial_instruments/terms/equity.rs`

- **Responsibility:** Describe equity instrument rights
- **Inputs:** Class, voting and distribution terms, issuer
- **Outputs:** Equity descriptor
- **Invariant:** No ownership register or dividend declaration
- **Failure:** Missing class or rights
- **Semantic prerequisite:** Contracts; identity/registry.rs
- **Acceptance:** Preferred and ordinary rights distinct

**Inherited interface:**

```rust
pub fn equity_rights(terms: &EquityTerms, budget: &mut WorkBudget) -> Result<EquityRights, InstrumentError>;
```
No assumed dividend or market value.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** No assumed dividend or market value. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-292 | `src/financial_instruments/terms/equity.rs` | 2 | 16 | FC-285 | FC-274 | Preferred and ordinary rights distinct |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-293 — `src/financial_instruments/terms/mod.rs`

- **Responsibility:** Declare and curate financial_instruments/terms module
- **Inputs:** Qualified child declarations: src/financial_instruments/terms/cash_flows.rs, src/financial_instruments/terms/collective.rs, src/financial_instruments/terms/contingent.rs, src/financial_instruments/terms/debt.rs, src/financial_instruments/terms/derivatives.rs, src/financial_instruments/terms/equity.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_instruments/terms/cash_flows.rs; src/financial_instruments/terms/collective.rs; src/financial_instruments/terms/contingent.rs; src/financial_instruments/terms/debt.rs; src/financial_instruments/terms/derivatives.rs; src/financial_instruments/terms/equity.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: cash_flows.rs, collective.rs, contingent.rs, debt.rs, derivatives.rs, equity.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/financial_instruments/terms/cash_flows.rs, src/financial_instruments/terms/collective.rs, src/financial_instruments/terms/contingent.rs, src/financial_instruments/terms/debt.rs, src/financial_instruments/terms/derivatives.rs, src/financial_instruments/terms/equity.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-293 | `src/financial_instruments/terms/mod.rs` | 3 | 17 | FC-287, FC-288, FC-289, FC-290, FC-291, FC-292 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-294 — `src/economic_events/effects/mod.rs`

- **Responsibility:** Declare and curate economic_events/effects module
- **Inputs:** Qualified child declarations: src/economic_events/effects/references.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/effects/references.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: references.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/economic_events/effects/references.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-294 | `src/economic_events/effects/mod.rs` | 3 | 7 | FC-295 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-295 — `src/economic_events/effects/references.rs`

- **Responsibility:** Reference proposed or observed effects
- **Inputs:** Occurrence ID, effect ID, status, evidence
- **Outputs:** Typed effect reference
- **Invariant:** No ledger receipt fabrication
- **Failure:** Missing occurrence or contradictory status
- **Semantic prerequisite:** identity/occurrence.rs
- **Acceptance:** Proposed effect not committed

**Inherited interface:**

```rust
pub fn validate_effect_refs(event: &EconomicOccurrence, refs: &[EffectReference], budget: &mut WorkBudget) -> Result<(), EventError>;
```
References only; no journal creation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** References only; no journal creation. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-295 | `src/economic_events/effects/references.rs` | 2 | 6 | FC-301 |  | Proposed effect not committed |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-296 — `src/economic_events/evidence/mod.rs`

- **Responsibility:** Declare and curate economic_events/evidence module
- **Inputs:** Qualified child declarations: src/economic_events/evidence/provenance.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/evidence/provenance.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: provenance.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/economic_events/evidence/provenance.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-296 | `src/economic_events/evidence/mod.rs` | 2 | 10 | FC-297 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-297 — `src/economic_events/evidence/provenance.rs`

- **Responsibility:** Bind occurrence source evidence
- **Inputs:** Source ID, digest, acquisition context, revision
- **Outputs:** Provenance reference
- **Invariant:** Digest not truth or authorization
- **Failure:** Missing source or digest mismatch
- **Semantic prerequisite:** Common cryptography
- **Acceptance:** Conflicting observations retained

**Inherited interface:**

```rust
pub fn validate_provenance(event: &EconomicOccurrence, evidence: &OccurrenceEvidence, budget: &mut WorkBudget) -> Result<EvidenceAssessment, EventError>;
```
Bind occurrence and evidence revision.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Bind occurrence and evidence revision. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-297 | `src/economic_events/evidence/provenance.rs` | 1 | 9 |  | FC-115 | Conflicting observations retained |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-298 — `src/economic_events/facts/mod.rs`

- **Responsibility:** Declare and curate economic_events/facts module
- **Inputs:** Qualified child declarations: src/economic_events/facts/resources.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/facts/resources.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: resources.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/economic_events/facts/resources.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-298 | `src/economic_events/facts/mod.rs` | 3 | 14 | FC-299 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-299 — `src/economic_events/facts/resources.rs`

- **Responsibility:** Describe resource changes
- **Inputs:** Resource ID, quantity, unit, direction, parties
- **Outputs:** Typed resource fact
- **Invariant:** No accounting recognition
- **Failure:** Missing unit or ambiguous direction
- **Semantic prerequisite:** Units; identity/occurrence.rs
- **Acceptance:** Physical movement not automatically expense

**Inherited interface:**

```rust
pub fn validate_resources(facts: &[ResourceFact], budget: &mut WorkBudget) -> Result<(), EventError>;
```
Qualified quantities and currency; no inventory mutation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Qualified quantities and currency; no inventory mutation. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-299 | `src/economic_events/facts/resources.rs` | 2 | 13 | FC-301 | FC-176 | Physical movement not automatically expense |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-300 — `src/economic_events/identity/mod.rs`

- **Responsibility:** Declare and curate economic_events/identity module
- **Inputs:** Qualified child declarations: src/economic_events/identity/occurrence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/identity/occurrence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: occurrence.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/economic_events/identity/occurrence.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-300 | `src/economic_events/identity/mod.rs` | 2 | 6 | FC-301 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-301 — `src/economic_events/identity/occurrence.rs`

- **Responsibility:** Identify economic occurrence
- **Inputs:** Namespace, occurrence ID, source reference
- **Outputs:** Stable occurrence reference
- **Invariant:** Not ledger idempotency authority
- **Failure:** Conflicting identity binding
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Two identical amounts may be distinct occurrences

**Inherited interface:**

```rust
pub fn validate_occurrence(event: &EconomicOccurrence, budget: &mut WorkBudget) -> Result<OccurrenceId, EventError>;
```
Distinct occurrence and idempotency identity.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Distinct occurrence and idempotency identity. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-301 | `src/economic_events/identity/occurrence.rs` | 1 | 5 |  | FC-135 | Two identical amounts may be distinct occurrences |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-302 — `src/economic_events/mod.rs`

- **Responsibility:** Declare and curate economic_events module
- **Inputs:** Qualified child declarations: src/economic_events/effects/mod.rs, src/economic_events/evidence/mod.rs, src/economic_events/facts/mod.rs, src/economic_events/identity/mod.rs, src/economic_events/relationships/mod.rs, src/economic_events/taxonomy/mod.rs, src/economic_events/temporal/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/effects/mod.rs; src/economic_events/evidence/mod.rs; src/economic_events/facts/mod.rs; src/economic_events/identity/mod.rs; src/economic_events/relationships/mod.rs; src/economic_events/taxonomy/mod.rs; src/economic_events/temporal/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: effects, evidence, facts, identity, relationships, taxonomy, temporal. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/economic_events/effects/mod.rs, src/economic_events/evidence/mod.rs, src/economic_events/facts/mod.rs, src/economic_events/identity/mod.rs, src/economic_events/relationships/mod.rs, src/economic_events/taxonomy/mod.rs, src/economic_events/temporal/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-302 | `src/economic_events/mod.rs` | 4 | 15 | FC-294, FC-296, FC-298, FC-300, FC-304, FC-306, FC-307 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-303 — `src/economic_events/relationships/causality.rs`

- **Responsibility:** Describe causal relationships
- **Inputs:** Occurrence IDs, relation, evidence
- **Outputs:** Typed causal graph
- **Invariant:** Temporal order alone not causation
- **Failure:** Dangling edge or causal cycle
- **Semantic prerequisite:** identity/occurrence.rs
- **Acceptance:** Later observation may describe earlier cause

**Inherited interface:**

```rust
pub fn validate_causality(graph: &CausalGraph, budget: &mut WorkBudget) -> Result<(), EventError>;
```
Reject cycles in asserted causal precedence; no inferred causation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Reject cycles in asserted causal precedence; no inferred causation. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-303 | `src/economic_events/relationships/causality.rs` | 2 | 6 | FC-301 |  | Later observation may describe earlier cause |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-304 — `src/economic_events/relationships/mod.rs`

- **Responsibility:** Declare and curate economic_events/relationships module
- **Inputs:** Qualified child declarations: src/economic_events/relationships/causality.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/relationships/causality.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: causality.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/economic_events/relationships/causality.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-304 | `src/economic_events/relationships/mod.rs` | 3 | 7 | FC-303 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-305 — `src/economic_events/taxonomy/kinds.rs`

- **Responsibility:** Resolve versioned event kind
- **Inputs:** Scheme, edition, kind ID
- **Outputs:** Qualified event classification
- **Invariant:** No automatic journal mapping
- **Failure:** Unknown kind or edition
- **Semantic prerequisite:** Classification
- **Acceptance:** New kind extensible without hardcoded enum

**Inherited interface:**

```rust
pub fn resolve_kind(id: &EventKindId, snapshot: &EventTaxonomy, budget: &mut WorkBudget) -> Result<EventKind, EventError>;
```
Versioned taxonomy; unknown kind fails.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Versioned taxonomy; unknown kind fails. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-305 | `src/economic_events/taxonomy/kinds.rs` | 1 | 10 |  | FC-220 | New kind extensible without hardcoded enum |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-306 — `src/economic_events/taxonomy/mod.rs`

- **Responsibility:** Declare and curate economic_events/taxonomy module
- **Inputs:** Qualified child declarations: src/economic_events/taxonomy/kinds.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/taxonomy/kinds.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: kinds.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/economic_events/taxonomy/kinds.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-306 | `src/economic_events/taxonomy/mod.rs` | 2 | 11 | FC-305 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-307 — `src/economic_events/temporal/mod.rs`

- **Responsibility:** Declare and curate economic_events/temporal module
- **Inputs:** Qualified child declarations: src/economic_events/temporal/occurrence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/temporal/occurrence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: occurrence.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/economic_events/temporal/occurrence.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-307 | `src/economic_events/temporal/mod.rs` | 2 | 9 | FC-308 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-308 — `src/economic_events/temporal/occurrence.rs`

- **Responsibility:** Represent occurrence and knowledge times
- **Inputs:** Effective interval, observed time, recorded time
- **Outputs:** Temporal evidence
- **Invariant:** No ledger ordering inferred
- **Failure:** Invalid interval or missing required time
- **Semantic prerequisite:** Common temporal
- **Acceptance:** Late recording preserves effective date

**Inherited interface:**

```rust
pub fn validate_occurrence_time(time: &OccurrenceTime, budget: &mut WorkBudget) -> Result<OccurrenceTime, EventError>;
```
Separate effective, observed and recorded times.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Separate effective, observed and recorded times. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-308 | `src/economic_events/temporal/occurrence.rs` | 1 | 8 |  | FC-142 | Late recording preserves effective date |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.
