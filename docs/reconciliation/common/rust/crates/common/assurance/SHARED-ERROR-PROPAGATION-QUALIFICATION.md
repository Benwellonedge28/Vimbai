# Batch 136 — Shared error hierarchy and propagation

Archive-based review of Batch 135 lexical inventory; no fresh repository fetch or compilation. Error providers below are proposals except existing MoneyError. No new paths, identifiers or edges admitted.

## Error family binding

| Family | Proposed owner | Referencing contracts | Required distinction |
|---|---|---|---|
| `ActuarialError` | Actuarial specialist foundation | FC-346, FC-348, FC-350, FC-352, FC-355, FC-358, FC-359, FC-362 | Preserve typed cause; no silent fallback |
| `AllocationError` | monetary allocation | FC-035, FC-036, FC-037, FC-038 | Preserve typed cause; no silent fallback |
| `ArithmeticError` | numeric compatibility | FC-046, FC-069, FC-070, FC-071, FC-072 | Preserve typed cause; no silent fallback |
| `CalendarError` | Calendar specialist foundation | FC-179, FC-180, FC-183, FC-184, FC-186, FC-188, FC-192 | Preserve typed cause; no silent fallback |
| `ClassificationError` | Classification specialist foundation | FC-209, FC-210, FC-213, FC-215, FC-216, FC-218, FC-221 | Preserve typed cause; no silent fallback |
| `CommodityError` | Commodity specialist foundation | FC-254, FC-256, FC-257, FC-260, FC-263, FC-264, FC-266 | Preserve typed cause; no silent fallback |
| `CompatibilityError` | compatibility adapters | FC-042, FC-043, FC-045, FC-047, FC-059, FC-066, FC-084, FC-089 | Preserve typed cause; no silent fallback |
| `ContractError` | Contract specialist foundation | FC-268, FC-271, FC-273, FC-275, FC-276, FC-278, FC-279 | Preserve typed cause; no silent fallback |
| `ConversionError` | conversion boundary | FC-048, FC-105, FC-106 | Preserve typed cause; no silent fallback |
| `CurrencyError` | Currency specialist foundation | FC-157, FC-160, FC-161, FC-162, FC-164, FC-166 | Preserve typed cause; no silent fallback |
| `EventError` | Event specialist foundation | FC-295, FC-297, FC-299, FC-301, FC-303, FC-305, FC-308 | Preserve typed cause; no silent fallback |
| `FinancialMathError` | FinancialMath specialist foundation | FC-310, FC-311, FC-314, FC-317, FC-318, FC-320, FC-322, FC-324 | Preserve typed cause; no silent fallback |
| `InstrumentError` | Instrument specialist foundation | FC-280, FC-283, FC-285, FC-287, FC-288, FC-289, FC-290, FC-291, FC-292 | Preserve typed cause; no silent fallback |
| `JurisdictionError` | Jurisdiction specialist foundation | FC-193, FC-195, FC-197, FC-199, FC-203, FC-205, FC-206 | Preserve typed cause; no silent fallback |
| `LocaleError` | Locale specialist foundation | FC-239, FC-241, FC-243, FC-244, FC-247, FC-249, FC-251 | Preserve typed cause; no silent fallback |
| `MarketDataError` | MarketData specialist foundation | FC-364, FC-366, FC-367, FC-370, FC-372, FC-373, FC-376, FC-377, FC-380 | Preserve typed cause; no silent fallback |
| `MoneyError` | existing money.rs | FC-024, FC-027, FC-028, FC-029, FC-030, FC-031, FC-032, FC-033, FC-034, FC-039, FC-040, FC-041, FC-156 | Preserve typed cause; no silent fallback |
| `NumericError` | numeric | FC-001, FC-002, FC-003, FC-004, FC-005, FC-006, FC-007, FC-008, FC-010, FC-011, FC-013, FC-014, FC-015, FC-016, FC-017, FC-018, FC-019, FC-020, FC-021, FC-022, FC-023, `src/numeric/differentiation/gradient.rs`, `src/numeric/differentiation/hessian.rs`, `src/numeric/differentiation/jacobian.rs`, `src/numeric/differentiation/scalar.rs`, `src/numeric/linear_algebra/decomposition.rs`, `src/numeric/linear_algebra/matrix.rs`, `src/numeric/linear_algebra/shape.rs`, `src/numeric/linear_algebra/solve.rs`, `src/numeric/optimisation/constraints.rs`, `src/numeric/optimisation/objective.rs`, `src/numeric/optimisation/termination.rs` | Preserve typed cause; no silent fallback |
| `RepresentationError` | canonical representation | FC-049, FC-090, FC-091, FC-092, FC-093, FC-094, FC-095 | Preserve typed cause; no silent fallback |
| `ResourceError` | resource budget | FC-050, FC-057, FC-087, FC-088, FC-102 | Preserve typed cause; no silent fallback |
| `SequenceError` | sequence primitives | FC-062, FC-063 | Preserve typed cause; no silent fallback |
| `StandardsError` | Standards specialist foundation | FC-223, FC-226, FC-227, FC-230, FC-233, FC-235, FC-237 | Preserve typed cause; no silent fallback |
| `StatisticsError` | Statistics specialist foundation | FC-327, FC-329, FC-330, FC-331, FC-334, FC-336, FC-339, FC-341, FC-343, FC-344 | Preserve typed cause; no silent fallback |
| `TemporalError` | temporal primitives | FC-051, FC-075, FC-076, FC-077, FC-078, FC-079, FC-080, FC-081, FC-083, FC-110 | Preserve typed cause; no silent fallback |
| `UnitError` | Unit specialist foundation | FC-168, FC-169, FC-170, FC-172, FC-175, FC-177 | Preserve typed cause; no silent fallback |
| `ValidationError` | shared validation primitives | FC-044, FC-052, FC-053, FC-054, FC-055, FC-056, FC-058, FC-060, FC-064, FC-065, FC-068, FC-073, FC-074, FC-085, FC-086, FC-096, FC-097, FC-098, FC-099, FC-100, FC-101, FC-103, FC-107, FC-108 | Preserve typed cause; no silent fallback |
| `ValuationError` | Valuation specialist foundation | FC-381, FC-382, FC-383, FC-386, FC-387, FC-389, FC-391, FC-393, FC-396, FC-398, FC-400 | Preserve typed cause; no silent fallback |

## Failure semantics and propagation

| Condition | Outcome | Recovery owner |
|---|---|---|
| Missing input | Missing, not zero | Caller supplies evidence |
| Malformed input | Invalid representation | Caller corrects input |
| Unknown reference | Missing reference | Reference provider |
| Conflicting eligible revisions | Ambiguous reference | Selection policy owner |
| Division by zero | Undefined arithmetic | Caller changes inputs |
| Uncertain rounding | Precision insufficient | Caller authorizes refinement |
| No root / multiple roots | Qualified mathematical outcome, not generic failure | Financial model caller |
| Singular matrix | Qualified rank/solution outcome or unresolved numerical failure | Numerical solver |
| Exhausted budget | Resource exhaustion | Runtime/caller may supply new budget |
| Cancellation | Cancelled, no authoritative partial result | Runtime/caller |
| Unsupported edition | Unsupported semantics | Reference or model owner |
| Invalid currency pair | Currency mismatch | Caller |

Use typed nested causes rather than converting to strings; map at public compatibility boundaries only. Error codes are stable and versioned; messages are presentation, never control flow. Preserve existing MoneyError public compatibility; do not assume its variants. Proposed ReferenceError is not in extracted inventory; admission pending. ArithmeticError versus NumericError, ConversionError versus RepresentationError, and CalendarError versus TemporalError need explicit non-overlapping ownership. No blanket conversion that erases context. Resource and cancellation failures propagate through nested calls without resetting budget. No retry inside pure Common; retry orchestration belongs to Runtime or caller. No logging secrets, payloads or financial values by default. Wire maps errors to versioned external codes; Ledger Core owns transaction rollback and posting outcomes. Common must not claim durable rollback.

Acceptance: test each listed condition, nested cause preservation, compatibility mapping, deterministic codes, redaction and no partial authoritative result. These are design requirements, not executed tests.


## Batch 150 — Shared error and resource contracts

Ten canonical anchors refined in `assurance/SHARED-ERROR-RESOURCE-CONTRACT-DECISIONS.md`; proposed single budget owner FC-102, checked reservations and joins, explicit cancellation and typed causes. Python integer model: 1771 conservation cases and 105 refusal predicate checks passed. No Rust or fresh source verification; no gate closure or new edges.


## B416 — Consolidated resource and error amendment overlay

This proposed overlay applies to B414 representative declarations, not historical source or approved APIs. For every mandatory row below, add a caller-owned `&mut WorkBudget` to the existing fallible operation unless a later approved declaration already contains it; preserve return type and semantic inputs. Conditional rows require proof or the same amendment; bounded candidates require proof before exemption. Do not add a second budget to already amended FC-018, FC-029, FC-157, FC-166, FC-215 or FC-221. FC-102 owns accounting; FC-050 owns resource failure.

| FC | Existing error | Amendment disposition |
|---|---|---|
| FC-007 | NumericError | Budget required |
| FC-011 | NumericError | Conditional proof |
| FC-014 | NumericError | Conditional proof |
| FC-015 | NumericError | Bounded candidate |
| FC-018 | NumericError | Budget required |
| FC-019 | NumericError | Conditional proof |
| FC-020 | NumericError | Budget required |
| FC-024 | MoneyError | Budget required |
| FC-029 | MoneyError | Budget required |
| FC-039 | MoneyError | Budget required |
| FC-040 | MoneyError | Budget required |
| FC-041 | MoneyError | Budget required |
| FC-042 | CompatibilityError | Conditional proof |
| FC-043 | CompatibilityError | Conditional proof |
| FC-044 | ValidationError | Budget required |
| FC-045 | CompatibilityError | Budget required |
| FC-053 | ValidationError | Budget required |
| FC-056 | ValidationError | Budget required |
| FC-059 | CompatibilityError | Budget required |
| FC-060 | ValidationError | Conditional proof |
| FC-062 | SequenceError | Conditional proof |
| FC-064 | ValidationError | Conditional proof |
| FC-065 | ValidationError | Conditional proof |
| FC-074 | ValidationError | Conditional proof |
| FC-075 | TemporalError | Bounded candidate |
| FC-076 | TemporalError | Bounded candidate |
| FC-077 | TemporalError | Conditional proof |
| FC-078 | TemporalError | Bounded candidate |
| FC-079 | TemporalError | Conditional proof |
| FC-081 | TemporalError | Conditional proof |
| FC-083 | TemporalError | Conditional proof |
| FC-084 | CompatibilityError | Bounded candidate |
| FC-085 | ValidationError | Conditional proof |
| FC-086 | ValidationError | Conditional proof |
| FC-089 | CompatibilityError | Budget required |
| FC-094 | RepresentationError | Budget required |
| FC-096 | ValidationError | Budget required |
| FC-097 | ValidationError | Bounded candidate |
| FC-100 | ValidationError | Bounded candidate |
| FC-101 | ValidationError | Conditional proof |
| FC-105 | ConversionError | Conditional proof |
| FC-107 | ValidationError | Budget required |
| FC-108 | ValidationError | Budget required |
| FC-110 | TemporalError | Budget required |
| FC-157 | CurrencyError | Budget required |
| FC-164 | CurrencyError | Budget required |
| FC-166 | CurrencyError | Budget required |
| FC-175 | UnitError | Budget required |
| FC-180 | CalendarError | Budget required |
| FC-183 | CalendarError | Conditional proof |
| FC-184 | CalendarError | Budget required |
| FC-188 | CalendarError | Conditional proof |
| FC-192 | CalendarError | Budget required |
| FC-195 | JurisdictionError | Budget required |
| FC-197 | JurisdictionError | Budget required |
| FC-199 | JurisdictionError | Budget required |
| FC-213 | ClassificationError | Budget required |
| FC-215 | ClassificationError | Budget required |
| FC-216 | ClassificationError | Budget required |
| FC-221 | ClassificationError | Budget required |
| FC-226 | StandardsError | Budget required |
| FC-227 | StandardsError | Budget required |
| FC-230 | StandardsError | Budget required |
| FC-233 | StandardsError | Budget required |
| FC-239 | LocaleError | Budget required |
| FC-244 | LocaleError | Budget required |
| FC-254 | CommodityError | Budget required |
| FC-256 | CommodityError | Budget required |
| FC-257 | CommodityError | Budget required |
| FC-260 | CommodityError | Budget required |
| FC-263 | CommodityError | Budget required |

### Error family reconciliation against B136

| Error token | B136 proposed owner | B414 entry count |
|---|---|---|
| ActuarialError | Actuarial specialist foundation | 8 |
| AllocationError | monetary allocation | 4 |
| ArithmeticError | numeric compatibility | 4 |
| CalendarError | Calendar specialist foundation | 7 |
| ClassificationError | Classification specialist foundation | 7 |
| CommodityError | Commodity specialist foundation | 7 |
| CompatibilityError | compatibility adapters | 7 |
| ContractError | Contract specialist foundation | 7 |
| ConversionError | conversion boundary | 2 |
| CurrencyError | Currency specialist foundation | 6 |
| EventError | Event specialist foundation | 7 |
| FinancialMathError | FinancialMath specialist foundation | 8 |
| InstrumentError | Instrument specialist foundation | 9 |
| JurisdictionError | Jurisdiction specialist foundation | 7 |
| LocaleError | Locale specialist foundation | 7 |
| MarketDataError | MarketData specialist foundation | 9 |
| MoneyError | existing money.rs | 12 |
| NumericError | numeric | 21 |
| RepresentationError | canonical representation | 6 |
| ResourceError | resource budget | 4 |
| SequenceError | sequence primitives | 1 |
| StandardsError | Standards specialist foundation | 7 |
| StatisticsError | Statistics specialist foundation | 10 |
| TemporalError | temporal primitives | 9 |
| UnitError | Unit specialist foundation | 6 |
| ValidationError | shared validation primitives | 23 |
| ValuationError | Valuation specialist foundation | 11 |

All owner labels are historical proposals, not verified Rust definitions. Preserve MoneyError compatibility; no blanket From implementation or string conversion. FC-050 must not depend on specialist errors. NumericError versus ArithmeticError: numeric operation context versus shared arithmetic cause; avoid reciprocal nesting. ConversionError owns conversion loss; RepresentationError owns encoding validity. CalendarError adds calendar edition context to TemporalError, not a second clock authority. Exact enum locations and public exports remain subject to approval.

Acceptance: for every amended operation exercise success, budget exhaustion, cancellation and allocation failure where applicable; preserve causal category and no partial authoritative output. Bounded exemptions must cover delegated work and decoding. No tests executed in this batch.


## B417 — Exact error placement qualification

Canonical path lookup against the 487 work packages. Existing MoneyError location is a compatibility anchor, not permission to change its variants. Seven foundational error files are canonical placement candidates. The other nineteen families have namespace anchors only: assembly-only modules must not define enums. Their physical definition requires either an approved existing functional owner with coherent responsibilities or an explicit new file amendment. No new file or edge is admitted here.

| Error | FC anchor | Canonical path | Placement disposition |
|---|---|---|---|
| ActuarialError | FC-356 | `src/actuarial/mod.rs` | Namespace only; definition unresolved |
| AllocationError | FC-122 | `src/monetary/allocation/mod.rs` | Namespace only; definition unresolved |
| ArithmeticError | FC-046 | `src/errors/arithmetic.rs` | Dedicated canonical error file; proposed definition |
| CalendarError | FC-190 | `src/calendar/mod.rs` | Namespace only; definition unresolved |
| ClassificationError | FC-220 | `src/classification/mod.rs` | Namespace only; definition unresolved |
| CommodityError | FC-261 | `src/commodities/mod.rs` | Namespace only; definition unresolved |
| CompatibilityError | FC-047 | `src/errors/compatibility.rs` | Dedicated canonical error file; proposed definition |
| ContractError | FC-274 | `src/contracts/mod.rs` | Namespace only; definition unresolved |
| ConversionError | FC-048 | `src/errors/conversion.rs` | Dedicated canonical error file; proposed definition |
| CurrencyError | FC-167 | `src/currency/mod.rs` | Namespace only; definition unresolved |
| EventError | FC-302 | `src/economic_events/mod.rs` | Namespace only; definition unresolved |
| FinancialMathError | FC-313 | `src/financial_math/mod.rs` | Namespace only; definition unresolved |
| InstrumentError | FC-286 | `src/financial_instruments/mod.rs` | Namespace only; definition unresolved |
| JurisdictionError | FC-201 | `src/jurisdiction/mod.rs` | Namespace only; definition unresolved |
| LocaleError | FC-246 | `src/internationalisation/mod.rs` | Namespace only; definition unresolved |
| MarketDataError | FC-369 | `src/market_data/mod.rs` | Namespace only; definition unresolved |
| MoneyError | FC-153 | `src/money.rs` | Existing compatibility anchor |
| NumericError | FC-132 | `src/numeric/mod.rs` | Namespace only; definition unresolved |
| RepresentationError | FC-049 | `src/errors/representation.rs` | Dedicated canonical error file; proposed definition |
| ResourceError | FC-050 | `src/errors/resource.rs` | Dedicated canonical error file; proposed definition |
| SequenceError | FC-138 | `src/primitives/sequences/mod.rs` | Namespace only; definition unresolved |
| StandardsError | FC-229 | `src/standards/mod.rs` | Namespace only; definition unresolved |
| StatisticsError | FC-337 | `src/statistics/mod.rs` | Namespace only; definition unresolved |
| TemporalError | FC-051 | `src/errors/temporal.rs` | Dedicated canonical error file; proposed definition |
| UnitError | FC-176 | `src/units/mod.rs` | Namespace only; definition unresolved |
| ValidationError | FC-052 | `src/errors/validation.rs` | Dedicated canonical error file; proposed definition |
| ValuationError | FC-394 | `src/valuation/mod.rs` | Namespace only; definition unresolved |

Export rule: FC-120 selectively reexports the seven shared error families; specialist namespace anchors may reexport only an approved definition. No reciprocal error nesting, no wildcard exports or blanket conversions. ResourceError is a leaf cause. Exact visibility and conversion implementations remain unapproved.


## B418 — Proposed physical error definition closure

Prefer dedicated namespace-local error files over placing shared error definitions in an arbitrary algorithm module. This avoids coupling unrelated algorithms to a registry, solver or validation implementation merely to name an error. The following nineteen paths are a single conditional amendment proposal (AM418-01), not canonical admissions. Existing eight placement anchors remain unchanged.

| Error family | Assembly anchor | Proposed definition path |
|---|---|---|
| ActuarialError | FC-356 | `src/actuarial/errors.rs` |
| AllocationError | FC-122 | `src/monetary/allocation/errors.rs` |
| CalendarError | FC-190 | `src/calendar/errors.rs` |
| ClassificationError | FC-220 | `src/classification/errors.rs` |
| CommodityError | FC-261 | `src/commodities/errors.rs` |
| ContractError | FC-274 | `src/contracts/errors.rs` |
| CurrencyError | FC-167 | `src/currency/errors.rs` |
| EventError | FC-302 | `src/economic_events/errors.rs` |
| FinancialMathError | FC-313 | `src/financial_math/errors.rs` |
| InstrumentError | FC-286 | `src/financial_instruments/errors.rs` |
| JurisdictionError | FC-201 | `src/jurisdiction/errors.rs` |
| LocaleError | FC-246 | `src/internationalisation/errors.rs` |
| MarketDataError | FC-369 | `src/market_data/errors.rs` |
| NumericError | FC-132 | `src/numeric/errors.rs` |
| SequenceError | FC-138 | `src/primitives/sequences/errors.rs` |
| StandardsError | FC-229 | `src/standards/errors.rs` |
| StatisticsError | FC-337 | `src/statistics/errors.rs` |
| UnitError | FC-176 | `src/units/errors.rs` |
| ValuationError | FC-394 | `src/valuation/errors.rs` |

All nineteen paths are distinct and absent from the 487 canonical work-package paths. The prior eighteen candidate paths are not superseded. Candidate inventory becomes 37 subject to approval and cross-candidate collision qualification.

Each proposed errors.rs defines only its namespace error taxonomy, stable codes, redacted diagnostics and explicit typed cause mappings. It may depend on approved foundational error types; it must not depend on its own assembly module, algorithm modules, other specialist error enums, Runtime, Ledger Core or consumers. Where contextual identifiers would create a cycle, keep context in the calling result/evidence layer or use an already admitted foundational identifier. ResourceError remains a leaf; preserve BudgetExceeded, AllocationFailed and Cancelled separately. No blanket From, wildcard export or automatic conversion that loses context. Cross-specialist calls must explicitly map failure categories and preserve required evidence without reciprocal enum nesting. Exact variant layouts and compatibility mappings require approval and compiled verification.

Assembly anchor declares private `mod errors;` and selectively reexports the named error type only at the visibility already authorized by the interface contract. No new public root exports by default. Acceptance: one definition per type, all existing signatures resolve, private modules inaccessible externally, no dependency cycles, lossless resource cause mapping, stable codes, MoneyError compatibility and no consumer-specific registration. These are unexecuted acceptance obligations. No canonical graph edges added.


## B421 — Exact foundational error variant overlay and sequence placement correction

Proposed declarations, not compiled or admitted. Preserve existing semantic variants; use a single typed ResourceError cause. ArithmeticError::BudgetExceeded is retained as a compatibility candidate only, never emitted instead of a typed resource cause by new operations. No blanket From conversions.

| FC | Error | Proposed variant set |
|---|---|---|
| FC-046 | ArithmeticError | `ZeroDenominator, Unrepresentable, BudgetExceeded, Resource(ResourceError)` |
| FC-047 | CompatibilityError | `IncompatibleEdition, CurrencyMismatch, UnsupportedCapability, Resource(ResourceError)` |
| FC-048 | ConversionError | `Inexact, InvalidSource, Unrepresentable, Resource(ResourceError)` |
| FC-049 | RepresentationError | `Malformed, UnsupportedEncoding, NonCanonical, Resource(ResourceError)` |
| FC-050 | ResourceError | `BudgetExceeded, AllocationFailed, Cancelled` |
| FC-051 | TemporalError | `InvalidDate, InvalidOffset, OutOfRange, Ambiguous, Resource(ResourceError)` |
| FC-052 | ValidationError | `Missing, Malformed, Conflict, OutOfRange, Resource(ResourceError)` |
| FC-063 | SequenceError | `Exhausted` |

FC-063 already explicitly declares SequenceError::Exhausted in src/primitives/sequences/exhaustion.rs. B418 proposed separate sequences/errors.rs is redundant unless a later approved restructuring moves that definition. Prefer FC-063 as sole definition and selectively reexport it; do not add another enum. Retain the B418 candidate in the historical inventory but mark it recommended for withdrawal at ratification. FC-062 fixed-width checked progression may qualify without a budget if no delegated variable work.

FC-094 canonical key comparison and FC-096 structured extraction must charge variable-length work; FC-101 generic Ord comparison and FC-064/065 generic constructors require a cost-aware comparator contract or a bounded-type proof, not merely a budget argument around arbitrary Ord. FC-088 finish requires proof of bounded finalization or an explicit caller budget. These are refinements to B415/B416, not new admitted edges.

MoneyError remains compatibility-sensitive: no invented variant set or breaking public enum change without source confirmation and compatibility review. Specialist variant sets remain open. Acceptance requires distinct exhaustion, allocation failure and cancellation through each applicable wrapper, no fabricated missing/invalid result, and preservation of existing semantic errors. No tests executed.


## B422 — Specialist semantic error preservation and resource overlay

Proposed design overlay, not admitted enum declarations. Each of the sixteen specialist error authorities must preserve its original semantic vocabulary and expose a typed `Resource(ResourceError)` cause for budget exhaustion, allocation failure and cancellation where applicable. Existing resource-related labels are compatibility mappings, not competing authorities. No automatic mapping of missing, ambiguous, invalid, unsupported, stale, conflict or nonconvergence into resource failures. No cross-specialist enum nesting or new dependency admission. The following source excerpts are indexed verbatim from the consolidated designs; they are evidence, not new variant names.

### ActuarialError

Source: `common/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md`. Proposed placement remains AM418-01.

- L1445: ### Typed error semantics
- L1446: Original 48 concepts (not newly admitted enum variants): InvalidAge, InvalidDuration, InvalidExposure, InvalidProbability, InvalidHazardRate, InvalidLifeCount, InvalidEventCount, InvalidLifeTable, InvalidMortalityTable, InvalidSurvivalCurve, InvalidTransitionMatrix, InvalidAssumption, InvalidPopulation, InvalidCohort, InvalidBenefit, InvalidCoverage, InvalidClaimsTriangle, InvalidPremiumBasis, InvalidReserveBasis, InvalidPensionBasis, InvalidModelDomain, MissingAssumption, MissingLifeTable, MissingPopulationData, MissingExposureData, MissingDiscountBasis, InsufficientExperience, UnsupportedPopulation, UnsupportedModel, UnknownModelVersion, IncompatibleAssumptions, CurrencyMismatch, TemporalMismatch, ProbabilityReconciliationFailure, PopulationReconciliationFailure, CashFlowReconciliationFailure, InvalidExtrapolation, CalibrationFailure, ModelInstability, NumericalFailure, PrecisionLoss, ConvergenceFailure, SimulationIncomplete, ResourceBudgetExceeded, ExecutionCancelled, PrivacyContractViolation, DatasetIntegrityFailure, CompatibilityFailure. Reuse canonical error envelope; machine-readable, localisable, no fabricated zero success. Distinguish invalid, missing, unsupported, incomplete and indeterminate.
- L1447: 
- L1448: ### Migration disposition
- L1449: Historical paths calculations/equity_payroll/src/pension.rs and calculations/group_accounting/src/pension.rs: mortality, future benefit projection and actuarial attribution belong to Actuarial; roll-forward, plan assets, expense, OCI and presentation remain Accounting/Reporting; compatibility external adapters. Do not copy accounting roll-forward. domains/payroll/src/benefits.rs: enrolment, contributions, leave and records remain Payroll; classifications external. domains/finance/src/insurance_claims.rs: records, settlement and retrieval-limit remediation external; expected loss, coverage and reserve mathematics Actuarial. common/src/normal.rs generic distributions Statistics and pricing Valuation; numbers.rs financial arithmetic Financial Mathematics; money.rs authoritative Money retained; dates.rs Calendar. These are original migration references, not new dependencies or current defect verification. Accounting independently reconciled; Ledger Core untouched.
- L1477: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, FORMULAE, ALGORITHMS, ASSUMPTIONS, MODEL_DOMAIN, NUMERICAL_SEMANTICS, UNCERTAINTY, TEMPORAL_SEMANTICS, PRECISION_POLICY, ERROR_SEMANTICS, PRIVACY, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Apply to canonical files, not every historical proposed leaf.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### CalendarError

Source: `common/rust/crates/common/calendar/CALENDAR-DESIGN.md`. Proposed placement remains AM418-01.

- L203: Original 48 error variants: UnknownCalendar, UnknownCalendarDefinition, UnknownCalendarVariant, UnknownTimeZone, UnknownTimeScale, UnknownHolidayCalendar, UnknownBusinessCalendar, UnknownFiscalCalendar, UnknownConvention, InvalidDate, InvalidYear, InvalidMonth, InvalidDay, InvalidLeapDay, InvalidTime, InvalidInstant, InvalidOffset, InvalidDuration, InvalidInterval, InvalidEra, InvalidRecurrence, InvalidSchedule, InvalidFiscalPeriod, InvalidHolidayDefinition, InvalidCalendarDefinition, AmbiguousDate, AmbiguousLocalTime, NonexistentLocalTime, HistoricalDateUnavailable, UnsupportedDateRange, UnsupportedPrecision, PrecisionLoss, ArithmeticOverflow, ArithmeticUnderflow, MissingReferencePeriod, MissingCalendarData, UnconfirmedCalendarData, StaleCalendarData, ConflictingDefinitions, ClockUnavailable, ClockUncertainty, SnapshotNotFound, UnsupportedSchema, IntegrityFailure, SignatureVerificationFailure, RegistryUpdateRejected, ResourceBudgetExceeded, CompatibilityFailure. Reuse generic error authorities; no default epoch/current date.
- L228: 19 file contract sections: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, ALGORITHMS, TEMPORAL_SEMANTICS, PRECISION, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Reconcile AGENTS.md. No placeholders, empty modules or fabricated datasets.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### ClassificationError

Source: `common/rust/crates/common/classification/CLASSIFICATION-DESIGN.md`. Proposed placement remains AM418-01.

- L731: Apply all original 21 headings to each FC-208–222 contract via shared clauses plus file-specific clauses: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, ALGORITHMS, SEMANTIC_RULES, TEMPORAL_SEMANTICS, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Facades are assembly only; no invented algorithm for facade. Empty modules, fabricated datasets, placeholder mappings and unimplemented algorithms fail implementation acceptance. Existing seven signatures remain controlling proposals. Additional semantic APIs require collective admission. No Rust tests executed; licensing evidence not acquired; source confirmation remains partial. Accounting and Ledger Core unchanged.
- L819: ### Original error vocabulary (semantic trace, not admitted enum)
- L820: UnknownScheme, UnknownSchemeRevision, UnknownConcept, UnknownConceptRevision, UnknownCode, UnknownNamespace, UnknownMapping, UnknownCrosswalk, UnknownDimension, InvalidScheme, InvalidConcept, InvalidCode, InvalidRelationship, InvalidHierarchy, InvalidAssignment, InvalidMapping, InvalidCrosswalk, InvalidAllocationWeight, InvalidRule, DuplicateCode, DuplicateIdentity, NamespaceConflict, HierarchyCycle, OrphanConcept, IncompatibleDimensions, AmbiguousClassification, AmbiguousMapping, UnmappedConcept, InformationLoss, ConflictingDefinitions, ConflictingAssignments, DeprecatedConcept, WithdrawnConcept, MissingReferenceData, StaleReferenceData, UnsupportedRevision, UnsupportedSchema, InvalidEffectivePeriod, LicensingRestriction, IntegrityFailure, SignatureVerificationFailure, RegistryUpdateRejected, ResourceBudgetExceeded, CompatibilityFailure. Preserve all 43 meanings through shared typed error and outcome contracts. Ambiguity, unmapped, loss and deprecated may be valid semantic outcomes rather than operational failures; do not duplicate shared errors or silently default missing data. Stable machine-readable diagnostics, localization external.
- L821: 
- L822: ### Migration and verification handoff
- L823: Original M1–31 sequence preserved as obligations: audit, design reconciliation, identities, acyclic dependencies, schemes/concepts, codes, taxonomy, relations, traversal, assignments, dimensions, crosswalks, history, snapshots, search, custom schemes, international and national datasets, localization, interchange, authenticated updates, external Accounting/Analytics/Commodities/Instruments/Jurisdiction/Calendar/Inventory/procurement/government/statistical/storage/sync reconciliation, duplicate retirement, independent verification. Consumer migration is external, not a prerequisite for independent semantic design. No account semantics migrated merely because called classification.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### CommodityError

Source: `common/rust/crates/common/commodities/COMMODITIES-DESIGN.md`. Proposed placement remains AM418-01.

- L676: Original CommodityError meanings (45): UnknownCommodity, UnknownDefinition, UnknownClassification, UnknownSpecification, UnknownGrade, UnknownCharacteristic, UnknownVariety, AmbiguousCommodity, AmbiguousAlias, InvalidIdentifier, IdentityCollision, NamespaceConflict, InvalidDefinition, InvalidClassification, ClassificationCycle, InvalidCharacteristic, InvalidCharacteristicValue, InvalidSpecification, InvalidGrade, InvalidQualityObservation, InvalidComposition, InvalidConstituentFraction, IncompatibleMeasurementUnit, MissingMeasurementContext, InvalidMeasurementBasis, MissingRequiredCharacteristic, InsufficientEvidence, ConflictingEvidence, InvalidOrigin, InvalidCertificationReference, InvalidRelationship, RelationshipCycle, IncompatibleCommodity, NonEquivalentSpecification, UnsupportedClassificationMapping, DefinitionNotFound, SnapshotNotFound, UnsupportedSchema, UnsupportedExtension, UntrustedSource, IntegrityFailure, SignatureVerificationFailure, RegistryUpdateRejected, ResourceBudgetExceeded, CompatibilityFailure. Preserve distinctions via shared typed localisable errors; no duplicate error authority. Unknown is not substitution; missing evidence is not pass.
- L741: Preserve all 16 headings: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Empty modules, fabricated specifications and unverified datasets cannot satisfy implementation acceptance. Existing source remains until explicitly approved migration. Approved datasets and redistribution rights, collective provider qualification, physical placement, workspace compilation/tests, independent approval and all existing gates remain outstanding. Source confirmation complete; specialist design candidate ready for collective review, not frozen or D4 certified. Next specialist: Contracts, consolidate existing ZIP evidence before targeted repository confirmation.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### ContractError

Source: `common/rust/crates/common/contracts/CONTRACTS-DESIGN.md`. Proposed placement remains AM418-01.

- L615: ### Typed error coverage
- L616: Preserve original 44 meanings (names historical, not new public variants): InvalidContractIdentity, InvalidContractDefinition, UnknownContractType, UnsupportedSchema, InvalidNamespace, MissingParty, InvalidPartyRole, MissingCapacityEvidence, InvalidFormationRecord, MissingClause, InvalidClauseReference, ConflictingClause, AmbiguousTerm, InvalidConsideration, InvalidMonetaryAmount, CurrencyMismatch, InvalidPaymentTerms, InvalidRight, InvalidObligation, InvalidCommitment, InvalidCondition, IndeterminateCondition, InvalidCovenant, InvalidPerformanceRequirement, InvalidGuarantee, InvalidCollateralReference, InvalidTemporalContext, InvalidContractRelationship, InvalidAmendment, RevisionConflict, InvalidAssignment, InvalidNovation, InvalidLifecycleTransition, InvalidTermination, MissingEvidence, ConflictingEvidence, InvalidJurisdictionReference, MissingExecutionEvidence, InvalidProvenance, IntegrityReferenceFailure, UnsupportedExtension, ResourceBudgetExceeded, CompatibilityFailure, HistoricalResolutionFailure. Bind to existing shared error contract during collective qualification; stable machine-readable codes and localisation, no silent success. Distinguish invalid input from valid indeterminate evaluation outcome.
- L617: 
- L618: ### Proposed regression obligations (not executed)
- L619: 1. Signing without recognition evidence emits no journal instruction.
- L685: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, CONTRACTUAL_SEMANTICS, LEGAL_BOUNDARIES, VALIDATION, TEMPORAL_SEMANTICS, IDENTITY_SEMANTICS, ERROR_SEMANTICS, SECURITY, PRIVACY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Apply to existing FC268–279, not every historical proposed filename. Additional interface candidates remain unadmitted.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### CurrencyError

Source: `common/rust/crates/common/currency/CURRENCY-DESIGN.md`. Proposed placement remains AM418-01.

- L804: 1. Verify pinned baseline and existing Rust tests. 2. Qualify existing temporal and currency contracts against strict error semantics and resource budgets. 3. Verify reference edition provenance before admission. 4. Qualify lossless exchange-rate ingestion with G2. 5. Verify legacy compatibility with G5 and record independent evidence. No new contracts or dependencies admitted. No Rust execution or source edits. All gates remain open. Selected lexical evidence only.
- L896: - Typed errors distinguish unknown/ambiguous/invalid identity, collisions, namespace conflict/authority, unknown/unsupported precision, invalid definition/period/lifecycle/denomination/redenomination, missing definition/snapshot, snapshot conflict, schema/manifest, integrity/signature, untrusted/incomplete source, rejected update, budget and compatibility. Missing, invalid, unsupported and temporary failures distinct.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### EventError

Source: `common/rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md`. Proposed placement remains AM418-01.

- L583: ### Typed error meanings
- L584: Preserve original 39 diagnostic meanings (names historical, not approved new enum variants): InvalidEventIdentity, InvalidEventDefinition, UnknownEventType, UnknownSchemaVersion, UnsupportedSchema, InvalidNamespace, InvalidParticipant, MissingParticipant, InvalidParticipantRole, InvalidResource, MissingResource, InvalidResourceRole, InvalidQuantity, IncompatibleUnit, InvalidMonetaryAmount, CurrencyMismatch, MissingMeasurement, InvalidConsideration, InvalidEconomicEffect, InconsistentEconomicEffect, InvalidTemporalContext, InvalidEventRelationship, InvalidEventComposition, InvalidLifecycleTransition, InvalidCorrection, RevisionConflict, DuplicateIdentityConflict, MissingEvidence, ConflictingEvidence, InvalidProvenance, InvalidClassification, AmbiguousClassification, InvalidCustomDefinition, UnsupportedExtension, IntegrityReferenceFailure, PrivacyContractViolation, ResourceBudgetExceeded, CompatibilityFailure, HistoricalResolutionFailure. Map to existing EventError and shared diagnostics during collective qualification; typed machine-readable localisable diagnostics, no unknown-type success fallback. Distinguish unsupported from malformed and missing from conflicting.
- L585: 
- L586: ### Fifteen mandatory invariants
- L587: Identity stable; revisions traceable; effects compatible with definition; participant roles explicit; resource references authoritative; no unintended monetary precision loss; compatible quantity units; independent time dimensions; evidence claims distinct from verification; versioned classification; applicable relationship constraints; reproducible historical interpretation; minimum disclosure; approved declarative extensions; no direct ledger mutation. Conservation is definition-specific: assembly can change item count; mass reconciliation requires compatible basis and evidence, not a universal equation. No implied conservation of money across unrelated denominations.
- L606: The original section 67 contains 23 headings: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, ECONOMIC_SEMANTICS, VALIDATION, TEMPORAL_SEMANTICS, IDENTITY_SEMANTICS, ERROR_SEMANTICS, SECURITY, PRIVACY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Apply these as applicable to FC294–308 and FC476–478 evidence anchors; assembly files do not acquire independent business semantics. Existing individual specifications remain authoritative within the master contract register. Missing or inapplicable headings must be explained, not filled with invented implementations.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### FinancialMathError

Source: `common/rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md`. Proposed placement remains AM418-01.

- L1227: Preserve original error meanings: InvalidAmount, InvalidRate, InvalidPercentage, InvalidRatio, InvalidWeight, InvalidSpread, InvalidCurrency, InvalidPeriod, InvalidDate, InvalidDayCountReference, InvalidCompoundingConvention, InvalidPaymentTiming, InvalidCashFlow, InvalidSchedule, InvalidPrecisionPolicy, InvalidRoundingPolicy, InvalidSolverPolicy, InvalidMathematicalDomain, MissingInput, MissingRate, MissingCurrency, MissingTemporalConvention, MissingCashFlow, CurrencyMismatch, UnitMismatch, TemporalMismatch, DivisionByZero, UndefinedRatio, InvalidLogarithm, InvalidExponent, ArithmeticOverflow, ArithmeticUnderflow, PrecisionLoss, ApproximationFailure, ApproximationToleranceExceeded, NumericalInstability, InvalidRootBracket, MultipleRoots, RootNotEstablished, ConvergenceFailure, ScheduleReconciliationFailure, AllocationReconciliationFailure, ResourceBudgetExceeded, ExecutionCancelled, UnsupportedMethod, UnknownMethodVersion, CompatibilityFailure, IntegrityFailure. These are semantic requirements, not a new enum; multiple roots are a solution outcome, not necessarily failure. Machine-readable deterministic localisable diagnostics; no database errors in pure contracts.
- L1239: File contract headings confirmed so far: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, FORMULAE, ALGORITHMS, MATHEMATICAL_DOMAIN, NUMERICAL_SEMANTICS, PRECISION_POLICY, ROUNDING_POLICY, TEMPORAL_SEMANTICS, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA. Section 64 continues. Apply to admitted canonical files, not every illustrative proposed file.
- L1249: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, FORMULAE, ALGORITHMS, MATHEMATICAL_DOMAIN, NUMERICAL_SEMANTICS, PRECISION_POLICY, ROUNDING_POLICY, TEMPORAL_SEMANTICS, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Apply to admitted canonical files, not every historical proposed path. No empty modules, placeholder algorithms, fabricated outputs or unverified approximations qualify.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### InstrumentError

Source: `common/rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md`. Proposed placement remains AM418-01.

- L323: ### Error meanings
- L324: Preserve 36 original semantic errors without automatically admitting enum variants: UnknownInstrument, AmbiguousInstrument, InvalidIdentifier, InvalidIdentifierChecksum, IdentifierCollision, NamespaceConflict, UnauthorisedNamespace, UnknownInstrumentType, UnsupportedInstrumentType, InvalidDefinition, IncompleteDefinition, InvalidClassification, InvalidCurrencyReference, InvalidPartyReference, InvalidContractualTerms, InvalidCouponTerms, InvalidPaymentFrequency, InvalidMaturity, InvalidConversionRatio, InvalidUnderlyingReference, InvalidCollateralReference, InvalidRelationship, CircularRelationship, InvalidLifecycleTransition, InvalidEffectivePeriod, DefinitionNotFound, SnapshotNotFound, SnapshotConflict, UnsupportedSchema, UnsupportedExtension, UntrustedSource, IntegrityFailure, SignatureVerificationFailure, RegistryUpdateRejected, ResourceBudgetExceeded, CompatibilityFailure. Typed machine-readable localisable errors; distinguish absent, ambiguous, invalid, unsupported, untrusted and exhausted. Namespace authorisation evidence supplied by external authority, not inferred from syntax. No invented defaults.
- L325: 
- L326: ### Migration disposition
- L327: Original M1 relevant repository/consumer inspection (consumer part external); M2 identify duplicate fields (external migration evidence); M3 preserve behavioural fixtures (provider and external owner); M4 canonical identity/definition; M5 identifiers; M6 contractual primitives/templates; M7 immutable registry semantics (storage external); M8 generic compatibility mappings; M9 debenture, M10 share-class, M11 investment references, M12 loan/credit, M13 IFRS inputs, M14 valuation/risk, M15 application/storage/wire, M16 Ledger Core compatibility, M17 removal of duplicated definitions by owning components; M18 production verification (independent and system evidence separately). Preserve readable legacy records and unresolved fields; never invent issuer, currency, coupon frequency or historical terms. Correcting monthly fallback is intentional compatibility change, not silent regression. No mandatory consumer registration or re-audit for independent design freeze.
- L332: Sixteen original file contract headings: Purpose, Status, Scope, Non-scope, Public contracts, Dependencies, Invariants, Data model, Error semantics, Security, Concurrency, Resource management, Compatibility, Verification, Acceptance criteria, Freeze criteria. Applicable AGENTS governance must be verified before freeze. Twelve D4 evidence groups: relevant source audit, ownership, acyclic graph, versioned schemas, templates, APIs, historical reproducibility, threat/trust model, source/licensing, consumer migration (external), acceptance tests, individual file contracts. Separate independent design freeze, provider qualification and system D4.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### LocaleError

Source: `common/rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md`. Proposed placement remains AM418-01.

- L839: Original 15 proposed types: LanguageId, LanguageTag, ScriptId, LocaleId, LocaleProfile, LocaleContext, TextDirection, NumberingSystemId, MessageId, TermId, DatasetVersion, ResolutionTrace, FormattingResult, ParsingResult, CoverageProfile. Not admitted signatures. Reuse canonical identity, context, budget, evidence and error contracts. Foundation contracts language/locale/text/formatting/parsing/provider/dataset. Sixteen error meanings: invalid language identifier, unsupported language, unsupported locale, invalid script, missing locale data, ambiguous number, ambiguous date, invalid grouping, unsupported numbering system, invalid message pattern, missing translation, incompatible dataset, malformed Unicode bytes, resource exhaustion, unsafe text representation, unavailable historical version. Stable machine codes independent of translated messages.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### JurisdictionError

Source: `common/rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md`. Proposed placement remains AM418-01.

- L220: Source commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 0d6c56d878649ac717061b1866a3c49567cf1ccf; characters 90001–103860. All 62 numbered sections inspected cumulatively. Book examples are not consumer registrations; basic recognition independent of subscription. Continuous accounting external. Twelve invariants: identity, temporal correctness, historical integrity, authority scope, territorial distinction, relationship semantics, neutrality, determinism, provenance, isolation, offline, security. Twenty-four suites: identity, countries, territories, administrative, authorities, legal systems, supranational, special jurisdictions, historical, temporal, recognition, treaties, scope resolution, localisation, registry, security, concurrency, recovery, offline, compatibility, property, fuzz, scale, integration. Seven 100% targets: approved ISO3166 parts 1/2/3, UN M49, baseline coverage, historical preservation, provenance. Ten zero targets: duplicate IDs, silent substitutions, unattributed claims, invalid hierarchy cycles, unauthorized overwrites, unsafe Rust, duplicate tax/compliance/ledger engines, arbitrary counts. Coverage against approved datasets only. Eighteen file contract sections: PURPOSE STATUS SCOPE NON_SCOPE PUBLIC_CONTRACTS DEPENDENCIES INVARIANTS DATA_MODEL TEMPORAL_SEMANTICS ERROR_SEMANTICS SECURITY PRIVACY CONCURRENCY RESOURCE_MANAGEMENT COMPATIBILITY VERIFICATION ACCEPTANCE_CRITERIA FREEZE_CRITERIA. Original 35 criteria retained in consolidated design. Original package proposal unapproved. Historical audit status not current implementation evidence.
- L395: STATUS: design candidate, not implemented or compiled. NON_SCOPE: no legal adjudication, consumer-specific policy, storage, network, cryptographic authentication, authorization or ledger posting. DEPENDENCIES: only admitted routes and qualified facade exports; unresolved routes block compilation admission. SECURITY: forbid unsafe owned Rust, validate all untrusted representations, no executable data. PRIVACY: use supplied minimal scoped evidence, never infer residence from identity or log raw sensitive context. CONCURRENCY: immutable snapshot reads, no mutable global registry; caller-owned budget; external atomic activation. RESOURCE_MANAGEMENT: charge work and reserve memory before allocation, checked counters, explicit cancellation, no fixed record count; reject incomplete authoritative validation. COMPATIBILITY: retain raw historical evidence and edition; no silent fallback or legacy retirement before qualification. ERROR_SEMANTICS: specialist context wraps shared causes, unresolved evidence is a successful typed outcome distinct from operational failure. TEMPORAL_SEMANTICS: independent effective and recorded axes; explicit open end, no current-time default. VERIFICATION: positive, negative, replay, malformed decoding, budget and cancellation cases as applicable; no executed Rust tests claimed. ACCEPTANCE_CRITERIA: satisfy file-specific invariants and relevant JUR-A criteria. FREEZE_CRITERIA: owner approval, exact provider export and canonical encoding qualification, no conflicting authority or unallocated feature, independent review. Each file row supplies PURPOSE, SCOPE, PUBLIC_CONTRACTS, DATA_MODEL and INVARIANTS in addition to these common clauses.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### MarketDataError

Source: `common/rust/crates/common/market_data/MARKET-DATA-DESIGN.md`. Proposed placement remains AM418-01.

- L1645: ### Original error meanings (52; semantic inventory, not admitted enum)
- L1646: UnknownObservation, UnknownSeries, UnknownSource, UnknownProvider, UnknownMarket, UnknownVenue, UnknownInstrument, UnknownCurrency, UnknownUnit, UnknownBenchmark;
- L1647: InvalidObservation, InvalidDecimal, InvalidPrice, InvalidExchangeRate, InvalidQuotationDirection, InvalidInterestRateConvention, InvalidPriceBasis, InvalidQuantity, InvalidTimestamp, InvalidSequence, InvalidRevision, InvalidSnapshot;
- L1648: DuplicateObservation, ConflictingObservation, ConflictingSource, AmbiguousInstrument, AmbiguousQuotation, MissingObservation, MissingReferenceData, MissingProvenance, MissingVerificationEvidence, StaleObservation, ExpiredQuotation, IncompleteSeries, SequenceGap, ProviderUnavailable, MarketUnavailable, UnsupportedObservationType, UnsupportedProviderSchema, UnsupportedQuotationConvention, UnresolvedCurrencyPair, UnresolvedInstrument, UnresolvedRatePath, LicensingRestriction, EntitlementRequired, IntegrityFailure, SignatureVerificationFailure, ResourceBudgetExceeded, StorageFailure, SnapshotUnavailable, UpdateRejected, CompatibilityFailure.
- L1649: Typed machine-readable localisable meanings; distinguish unavailable, invalid, restricted, unsupported and incomplete. External storage/authentication failures remain evidence from responsible adapters; no new engine. Avoid sensitive diagnostic payloads. No invalid/missing-to-zero substitution.
- L1677: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, ALGORITHMS, NUMERICAL_SEMANTICS, QUOTATION_SEMANTICS, TEMPORAL_SEMANTICS, REVISION_SEMANTICS, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, LICENSING, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Apply to admitted canonical files; proposed logical inventory does not approve physical files. No empty modules, placeholder algorithms, fabricated observations or unverified provider integrations count as acceptance.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### StandardsError

Source: `common/rust/crates/common/standards/STANDARDS-DESIGN.md`. Proposed placement remains AM418-01.

- L809: Original 22 file contract headings: PURPOSE STATUS SCOPE NON_SCOPE PUBLIC_CONTRACTS DEPENDENCIES INVARIANTS DATA_MODEL ALGORITHMS NORMATIVE_SEMANTICS TEMPORAL_SEMANTICS ERROR_SEMANTICS SECURITY CONCURRENCY RESOURCE_MANAGEMENT PROVENANCE LICENSING INTEROPERABILITY COMPATIBILITY VERIFICATION ACCEPTANCE_CRITERIA FREEZE_CRITERIA. Preserve original 36 D4 criteria; consumer audit and integration/migration remain external evidence, independent D4 separate from design freeze. Original separate package proposal not approved. No new FCs, paths, edges or implementation admission. No tests executed. Remaining truncated source section, collective provider qualification, licensing and owner approval open.
- L815: ### Error semantics (existing owners; no new exported enum approved)
- L816: Preserve all 50 original error meanings: UnknownStandard, UnknownAuthority, UnknownFamily, UnknownEdition, UnknownRevision, UnknownPublication, UnknownRequirement, UnknownClause, UnknownAmendment, UnknownInterpretation, UnknownProfile, UnknownAdoption, UnknownCapability; InvalidDesignation, InvalidAuthority, InvalidEdition, InvalidRequirement, InvalidDocumentStructure, InvalidReference, InvalidRelationship, InvalidAmendment, InvalidAdoption, InvalidProfile, InvalidApplicability, InvalidCapability, InvalidConformanceClaim, InvalidEffectivePeriod; DuplicateIdentity, NamespaceConflict, AmbiguousEdition, AmbiguousReference, UnresolvedReference, UnresolvedConflict, ConflictingRequirements, ConflictingAdoptions, UnsupportedRequirement, UnsupportedEdition, MissingApplicabilityContext, MissingVerificationEvidence, MissingReferenceData, StaleReferenceData, WithdrawnStandard, DraftStandard, LicensingRestriction, IntegrityFailure, SignatureVerificationFailure, UnsupportedSchema, RegistryUpdateRejected, ResourceBudgetExceeded, CompatibilityFailure. Typed machine-readable localisable diagnostics; shared errors reused; semantic outcomes remain distinct from operational failures. Missing requirement cannot imply compliance.
- L817: 
- L818: ### Security and resource obligations
- L819: Fourteen original threats and protections: forged package/authenticated verification; false issuer/provenance; requirement substitution/immutable revision and integrity; unauthorized update/external authorization; historical tampering/retention; false compliance/evidence validation; cross-tenant contamination/namespace isolation; malicious references/safe parsing; oversized packages/WorkBudget; unauthorized copyrighted content/rights checks; silent replacement/explicit lifecycle; failed activation/transactional recovery; rollback attack/authorized rollback and anti-rollback policy; conflicting amendments/explicit conflict. External security providers own enforcement and cryptography. All owned Rust forbids unsafe code. Selective loading, bounded snapshot-aware caching, isolated overlays, external sync, staging and recovery, immutable history. No arbitrary counts for standards, authorities, editions, requirements, profiles, amendments, jurisdictions or languages; representation and resource bounds explicit.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### StatisticsError

Source: `common/rust/crates/common/statistics/STATISTICS-DESIGN.md`. Proposed placement remains AM418-01.

- L1082: ### Original typed error meanings (42)
- L1083: InvalidObservation, MissingObservation, NonFiniteInput, InsufficientObservations, InvalidWeight, InvalidProbability, InvalidDistributionParameter, InvalidDistributionSupport, UndefinedStatistic, UndefinedMoment, DivisionByZero, NumericOverflow, NumericUnderflow, PrecisionRequirementNotMet, NumericalInstability, InvalidMatrixDimensions, SingularMatrix, InvalidCovarianceMatrix, InvalidCorrelationMatrix, InvalidSamplingFrame, InvalidSampleSize, InvalidHypothesis, InvalidConfidenceLevel, InvalidRegressionModel, InvalidTimeSeries, InvalidForecastHorizon, InvalidModelAssumption, InvalidSimulationConfiguration, InvalidRandomStream, InvalidSurvivalObservation, InvalidOptimisationConstraint, NonConvergence, UnsupportedMethod, UnsupportedExecutionMode, IncompatiblePartialStatistics, DuplicatePartition, ApproximationRequirementNotMet, MissingReproducibilityEvidence, PrivacyRequirementNotMet, ResourceBudgetExceeded, CalculationCancelled, CompatibilityFailure. Preserve meanings through canonical shared errors; no new enum admission. Undefined is not zero; machine-readable, localisable, testable.
- L1084: 
- L1085: ### Eighteen invariants
- L1086: Probability bounds; distribution support and normalisation; monotonic CDF; nonnegative variance within explicit numerical tolerance (no silent clipping); covariance symmetry and applicable matrix validity; correlation bounds; inclusion probability correctness; missing distinct from zero; declared quantile convention; explicit inference assumptions; forecasts distinct from observations; reproducible simulation configuration; explicit nonconvergence; declared precision/error; pinned historical methods and datasets; no ledger mutation; controlled budgets; authorised disclosure boundaries (external enforcement).
- L1104: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, MATHEMATICAL_DEFINITION, FORMULAS, ASSUMPTIONS, ALGORITHM, INPUT_DOMAIN, OUTPUT_DOMAIN, EDGE_CASES, INVARIANTS, NUMERICAL_PRECISION, NUMERICAL_STABILITY, CONVERGENCE, COMPLEXITY, ERROR_SEMANTICS, SECURITY, PRIVACY, CONCURRENCY, RESOURCE_MANAGEMENT, DETERMINISM, PROVENANCE, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Apply to admitted files; nonapplicable headings require rationale. Candidate file names do not supersede canonical FC326–344 or admit APIs.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### UnitError

Source: `common/rust/crates/common/units/UNITS-DESIGN.md`. Proposed placement remains AM418-01.

- L167: - Original 41 errors cover identity, definition, dimension, kind, expression/prefix/exponent, conversion domain/context/factor/cycle/path, division by zero, exact representability, precision/rounding, uncertainty, packaging/cycles, snapshots, schemas/extensions, trust/integrity/signatures, updates, budgets and compatibility. Typed deterministic localizable errors; never silently zero.
- L192: Representative mobile, PC, small business, enterprise, manufacturing, mining, government and distributed profiles. Report hardware, memory, dataset size, numeric complexity, concurrency and elapsed time; no unsupported throughput claims. Each admitted file: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. No placeholders or fabricated factors.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

### ValuationError

Source: `common/rust/crates/common/valuation/VALUATION-DESIGN.md`. Proposed placement remains AM418-01.

- L1770: Original error vocabulary (semantic inventory, not admitted enum): UnknownValuation, UnknownSubject, UnknownModel, UnknownModelVersion, UnknownMeasurementBasis, UnknownAssumptionSet, UnknownScenario, UnknownCurrency, UnsupportedSubject, UnsupportedMeasurementBasis, UnsupportedModel, IncompatibleModel, InvalidRequest, InvalidSubject, InvalidInput, InvalidParameter, InvalidAssumption, InvalidCashFlow, InvalidDiscountRate, InvalidGrowthRate, InvalidProbability, InvalidQuantity, InvalidCurrency, InvalidUnit, InvalidTimestamp, InvalidForecastHorizon, InvalidAdjustment, InvalidComparable, InvalidWeight, InvalidNumericalPolicy, MissingInput, MissingMarketObservation, MissingContractualInformation, MissingFinancialInformation, MissingAssumption, MissingEvidence, StaleMarketObservation, ConflictingInputs, ConflictingAssumptions, IncompatibleCashFlows, CurrencyMismatch, UnitMismatch, TemporalMismatch, DivisionByZero, InvalidMathematicalDomain, NumericalInstability, CalibrationFailure, ConvergenceFailure, ApproximationToleranceExceeded, IndeterminateValuation, IncompleteValuation, ResourceBudgetExceeded, ExecutionCancelled, ModelNotApproved, LicensingRestriction, IntegrityFailure, StorageFailure, SnapshotUnavailable, CompatibilityFailure. Stable machine-readable meanings, localisation external, no zero substitution; distinguish failed execution from valid indeterminate measurement and external storage failure from calculation failure.
- L1796: Every admitted file contract retains the original 25 headings: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, ALGORITHMS, FORMULAE, MODEL_ASSUMPTIONS, MODEL_APPLICABILITY, NUMERICAL_SEMANTICS, TEMPORAL_SEMANTICS, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, UNCERTAINTY, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Inapplicable headings require explicit rationale. Logical inventory does not authorise additional files beyond canonical contracts. No placeholder algorithms or fabricated success.

Preserve source-specific distinctions; qualify explicit mappings and payload visibility before approval.

NumericError and AllocationError retain their proposed local definitions pending exact taxonomy review. SequenceError withdrawal remains pending under B421. No additional candidate withdrawal is justified by this lexical extraction. Acceptance: each source semantic meaning maps to a distinct code or documented context-preserving mapping; all three resource causes survive; no partial authoritative result; no sensitive diagnostic payload; compile and compatibility tests required. No tests executed.


## B423 — Numerical and allocation error decision package (proposed)

The B124 declarations below are the historical source, not approved replacements. NumericError has 21 representative contracts and AllocationError four. Preserve the original return authorities. Proposed NumericError semantic categories: InvalidInput, ZeroDenominator, Unrepresentable, Inexact, UnsupportedPolicy, InvalidDomain, InvalidBounds, PrecisionInsufficient, NonFinite, Resource(ResourceError). Distinguish unresolved root or multiple roots in RootEvidence where a qualified result exists; never translate resource failure into nonconvergence. Proposed AllocationError categories: InvalidRecipient, DuplicateRecipient, InvalidWeight, ZeroTotalWeight, InvalidQuantum, NonIntegralQuanta, ConservationFailure, UnsupportedPolicy, Resource(ResourceError), Numerical(NumericError). Numerical mapping must lift Resource directly rather than wrap it twice; other numerical causes retain typed context. No new dependency edge is admitted by this proposal. Negative total is not intrinsically invalid; signed symmetry and zero-weight exclusion follow AM404-01. No arbitrary recipient limits. These categories are proposed minimum meanings, not exhaustive or approved enum layouts.

| FC | Historical declaration | Proposed qualification |
|---|---|---|
| FC-001 | `Decimal::from_parts(coefficient: BigInt, scale: Scale, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-002 | `parse_decimal(text: &str, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` | Use B410 grammar-aware declaration |
| FC-003 | `compare_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Ordering, NumericError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-004 | `add_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-005 | `canonical_decimal(value: &Decimal, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, NumericError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-006 | `checked_add(a: &BigInt, b: &BigInt, budget: &mut WorkBudget) -> Result<BigInt, NumericError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-007 | `to_i64(value: &BigInt) -> Result<i64, NumericError>` | to_i64(value: &BigInt, budget: &mut WorkBudget) -> Result<i64, NumericError> |
| FC-008 | `Rational::new(numerator: BigInt, denominator: BigInt, budget: &mut WorkBudget) -> Result<Rational, NumericError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-010 | `Percentage::from_ratio(value: &Ratio, budget: &mut WorkBudget) -> Result<Percentage, NumericError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-011 | `PrecisionContext::validate(&self) -> Result<(), NumericError>` | PrecisionContext::validate(&self, budget: &mut WorkBudget) -> Result<(), NumericError> |
| FC-013 | `is_representable(value: &Rational, scale: Scale, budget: &mut WorkBudget) -> Result<bool, NumericError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-014 | `Scale::try_from_i64(value: i64) -> Result<Scale, NumericError>` | Fixed-width conversion; prove bounded implementation before exemption |
| FC-015 | `RoundingMode::validate_for(&self, policy: &QuantizationPolicy) -> Result<(), NumericError>` | Bounded candidate only if policy inspection is bounded |
| FC-016 | `quantize(value: &Rational, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Decimal>, NumericError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-017 | `residual(original: &Rational, rounded: &Decimal, budget: &mut WorkBudget) -> Result<Rational, NumericError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-018 | `Enclosure::new(lower: Decimal, upper: Decimal) -> Result<Enclosure, NumericError>` | Use B410 generic budgeted enclosure |
| FC-019 | `Finite::try_from_f64(value: f64) -> Result<Finite, NumericError>` | Fixed-width finite check; prove bounded implementation before exemption |
| FC-020 | `Tolerance::validate(&self) -> Result<(), NumericError>` | Tolerance::validate(&self, budget: &mut WorkBudget) -> Result<(), NumericError> |
| FC-021 | `interpolate(points: &[Point], x: &Decimal, policy: &InterpolationPolicy, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-022 | `solve_root<F: ScalarFunction>(f: &F, bracket: &Interval, policy: &SolverPolicy, budget: &mut WorkBudget) -> Result<RootEvidence, NumericError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-023 | `evaluate_transcendental(op: TranscendentalOp, x: &Decimal, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-035 | `allocate_proportional(total: &Money, recipients: &[RecipientId], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-036 | `allocate_checked(total: &Money, shares: &[WeightedShare], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-037 | `rank_remainders(shares: &[ExactQuota], budget: &mut WorkBudget) -> Result<Vec<RecipientId>, AllocationError>` | Retain representative signature; preserve typed causes and shared caller budget. |
| FC-038 | `reconcile_allocation(target: &Money, result: &AllocationResult, budget: &mut WorkBudget) -> Result<(), AllocationError>` | Retain representative signature; preserve typed causes and shared caller budget. |

The FC-007/011/020 replacements are conservative proposals pending cost qualification; no claim that all implementations require variable work. FC-004/006/008 retain all B410 expanded arithmetic obligations, FC-021/023 retain explicit Decimal enclosure outputs. FC-035–038 retain monetary adapter signatures; generic allocation candidate remains internal and unadmitted. Acceptance: each category has a stable code, resource cause survives both direct and nested mapping, invalid weights never become zero allocations, conservation failure never publishes a result, no raw sensitive values in diagnostics. Compile and test all variants and compatibility boundaries before admission. No tests executed.



## B424 — Explicit specialist semantic mapping register (proposal)

Each row preserves a source label, not an approved Rust variant or wire code. Resource mappings refer to FC-050; cancellation and allocation failure remain separately available even where absent from historical vocabulary. Other labels retain namespace-qualified identity; no generic catch-all erases distinctions. Outcome-like labels (ambiguity, indeterminate, incomplete, multiple roots) must remain typed successful outcomes where the controlling interface permits them, rather than being forced into Err. External evidence failures do not authorize new storage or security engines.

| Family | Historical label | Proposed mapping |
|---|---|---|
| ActuarialError | InvalidAge | Retain distinct ActuarialError.InvalidAge semantic code |
| ActuarialError | InvalidDuration | Retain distinct ActuarialError.InvalidDuration semantic code |
| ActuarialError | InvalidExposure | Retain distinct ActuarialError.InvalidExposure semantic code |
| ActuarialError | InvalidProbability | Retain distinct ActuarialError.InvalidProbability semantic code |
| ActuarialError | InvalidHazardRate | Retain distinct ActuarialError.InvalidHazardRate semantic code |
| ActuarialError | InvalidLifeCount | Retain distinct ActuarialError.InvalidLifeCount semantic code |
| ActuarialError | InvalidEventCount | Retain distinct ActuarialError.InvalidEventCount semantic code |
| ActuarialError | InvalidLifeTable | Retain distinct ActuarialError.InvalidLifeTable semantic code |
| ActuarialError | InvalidMortalityTable | Retain distinct ActuarialError.InvalidMortalityTable semantic code |
| ActuarialError | InvalidSurvivalCurve | Retain distinct ActuarialError.InvalidSurvivalCurve semantic code |
| ActuarialError | InvalidTransitionMatrix | Retain distinct ActuarialError.InvalidTransitionMatrix semantic code |
| ActuarialError | InvalidAssumption | Retain distinct ActuarialError.InvalidAssumption semantic code |
| ActuarialError | InvalidPopulation | Retain distinct ActuarialError.InvalidPopulation semantic code |
| ActuarialError | InvalidCohort | Retain distinct ActuarialError.InvalidCohort semantic code |
| ActuarialError | InvalidBenefit | Retain distinct ActuarialError.InvalidBenefit semantic code |
| ActuarialError | InvalidCoverage | Retain distinct ActuarialError.InvalidCoverage semantic code |
| ActuarialError | InvalidClaimsTriangle | Retain distinct ActuarialError.InvalidClaimsTriangle semantic code |
| ActuarialError | InvalidPremiumBasis | Retain distinct ActuarialError.InvalidPremiumBasis semantic code |
| ActuarialError | InvalidReserveBasis | Retain distinct ActuarialError.InvalidReserveBasis semantic code |
| ActuarialError | InvalidPensionBasis | Retain distinct ActuarialError.InvalidPensionBasis semantic code |
| ActuarialError | InvalidModelDomain | Retain distinct ActuarialError.InvalidModelDomain semantic code |
| ActuarialError | MissingAssumption | Retain distinct ActuarialError.MissingAssumption semantic code |
| ActuarialError | MissingLifeTable | Retain distinct ActuarialError.MissingLifeTable semantic code |
| ActuarialError | MissingPopulationData | Retain distinct ActuarialError.MissingPopulationData semantic code |
| ActuarialError | MissingExposureData | Retain distinct ActuarialError.MissingExposureData semantic code |
| ActuarialError | MissingDiscountBasis | Retain distinct ActuarialError.MissingDiscountBasis semantic code |
| ActuarialError | InsufficientExperience | Retain distinct ActuarialError.InsufficientExperience semantic code |
| ActuarialError | UnsupportedPopulation | Retain distinct ActuarialError.UnsupportedPopulation semantic code |
| ActuarialError | UnsupportedModel | Retain distinct ActuarialError.UnsupportedModel semantic code |
| ActuarialError | UnknownModelVersion | Retain distinct ActuarialError.UnknownModelVersion semantic code |
| ActuarialError | IncompatibleAssumptions | Retain distinct ActuarialError.IncompatibleAssumptions semantic code |
| ActuarialError | CurrencyMismatch | Retain distinct ActuarialError.CurrencyMismatch semantic code |
| ActuarialError | TemporalMismatch | Retain distinct ActuarialError.TemporalMismatch semantic code |
| ActuarialError | ProbabilityReconciliationFailure | Retain distinct ActuarialError.ProbabilityReconciliationFailure semantic code |
| ActuarialError | PopulationReconciliationFailure | Retain distinct ActuarialError.PopulationReconciliationFailure semantic code |
| ActuarialError | CashFlowReconciliationFailure | Retain distinct ActuarialError.CashFlowReconciliationFailure semantic code |
| ActuarialError | InvalidExtrapolation | Retain distinct ActuarialError.InvalidExtrapolation semantic code |
| ActuarialError | CalibrationFailure | Retain distinct ActuarialError.CalibrationFailure semantic code |
| ActuarialError | ModelInstability | Retain distinct ActuarialError.ModelInstability semantic code |
| ActuarialError | NumericalFailure | Retain distinct ActuarialError.NumericalFailure semantic code |
| ActuarialError | PrecisionLoss | Retain distinct ActuarialError.PrecisionLoss semantic code |
| ActuarialError | ConvergenceFailure | Retain distinct ActuarialError.ConvergenceFailure semantic code |
| ActuarialError | SimulationIncomplete | Retain distinct ActuarialError.SimulationIncomplete semantic code |
| ActuarialError | ResourceBudgetExceeded | Resource(BudgetExceeded) |
| ActuarialError | ExecutionCancelled | Resource(Cancelled) |
| ActuarialError | PrivacyContractViolation | Retain distinct ActuarialError.PrivacyContractViolation semantic code |
| ActuarialError | DatasetIntegrityFailure | Retain distinct ActuarialError.DatasetIntegrityFailure semantic code |
| ActuarialError | CompatibilityFailure | Retain distinct ActuarialError.CompatibilityFailure semantic code |
| CalendarError | UnknownCalendar | Retain distinct CalendarError.UnknownCalendar semantic code |
| CalendarError | UnknownCalendarDefinition | Retain distinct CalendarError.UnknownCalendarDefinition semantic code |
| CalendarError | UnknownCalendarVariant | Retain distinct CalendarError.UnknownCalendarVariant semantic code |
| CalendarError | UnknownTimeZone | Retain distinct CalendarError.UnknownTimeZone semantic code |
| CalendarError | UnknownTimeScale | Retain distinct CalendarError.UnknownTimeScale semantic code |
| CalendarError | UnknownHolidayCalendar | Retain distinct CalendarError.UnknownHolidayCalendar semantic code |
| CalendarError | UnknownBusinessCalendar | Retain distinct CalendarError.UnknownBusinessCalendar semantic code |
| CalendarError | UnknownFiscalCalendar | Retain distinct CalendarError.UnknownFiscalCalendar semantic code |
| CalendarError | UnknownConvention | Retain distinct CalendarError.UnknownConvention semantic code |
| CalendarError | InvalidDate | Retain distinct CalendarError.InvalidDate semantic code |
| CalendarError | InvalidYear | Retain distinct CalendarError.InvalidYear semantic code |
| CalendarError | InvalidMonth | Retain distinct CalendarError.InvalidMonth semantic code |
| CalendarError | InvalidDay | Retain distinct CalendarError.InvalidDay semantic code |
| CalendarError | InvalidLeapDay | Retain distinct CalendarError.InvalidLeapDay semantic code |
| CalendarError | InvalidTime | Retain distinct CalendarError.InvalidTime semantic code |
| CalendarError | InvalidInstant | Retain distinct CalendarError.InvalidInstant semantic code |
| CalendarError | InvalidOffset | Retain distinct CalendarError.InvalidOffset semantic code |
| CalendarError | InvalidDuration | Retain distinct CalendarError.InvalidDuration semantic code |
| CalendarError | InvalidInterval | Retain distinct CalendarError.InvalidInterval semantic code |
| CalendarError | InvalidEra | Retain distinct CalendarError.InvalidEra semantic code |
| CalendarError | InvalidRecurrence | Retain distinct CalendarError.InvalidRecurrence semantic code |
| CalendarError | InvalidSchedule | Retain distinct CalendarError.InvalidSchedule semantic code |
| CalendarError | InvalidFiscalPeriod | Retain distinct CalendarError.InvalidFiscalPeriod semantic code |
| CalendarError | InvalidHolidayDefinition | Retain distinct CalendarError.InvalidHolidayDefinition semantic code |
| CalendarError | InvalidCalendarDefinition | Retain distinct CalendarError.InvalidCalendarDefinition semantic code |
| CalendarError | AmbiguousDate | Retain distinct CalendarError.AmbiguousDate semantic code |
| CalendarError | AmbiguousLocalTime | Retain distinct CalendarError.AmbiguousLocalTime semantic code |
| CalendarError | NonexistentLocalTime | Retain distinct CalendarError.NonexistentLocalTime semantic code |
| CalendarError | HistoricalDateUnavailable | Retain distinct CalendarError.HistoricalDateUnavailable semantic code |
| CalendarError | UnsupportedDateRange | Retain distinct CalendarError.UnsupportedDateRange semantic code |
| CalendarError | UnsupportedPrecision | Retain distinct CalendarError.UnsupportedPrecision semantic code |
| CalendarError | PrecisionLoss | Retain distinct CalendarError.PrecisionLoss semantic code |
| CalendarError | ArithmeticOverflow | Retain distinct CalendarError.ArithmeticOverflow semantic code |
| CalendarError | ArithmeticUnderflow | Retain distinct CalendarError.ArithmeticUnderflow semantic code |
| CalendarError | MissingReferencePeriod | Retain distinct CalendarError.MissingReferencePeriod semantic code |
| CalendarError | MissingCalendarData | Retain distinct CalendarError.MissingCalendarData semantic code |
| CalendarError | UnconfirmedCalendarData | Retain distinct CalendarError.UnconfirmedCalendarData semantic code |
| CalendarError | StaleCalendarData | Retain distinct CalendarError.StaleCalendarData semantic code |
| CalendarError | ConflictingDefinitions | Retain distinct CalendarError.ConflictingDefinitions semantic code |
| CalendarError | ClockUnavailable | Retain distinct CalendarError.ClockUnavailable semantic code |
| CalendarError | ClockUncertainty | Retain distinct CalendarError.ClockUncertainty semantic code |
| CalendarError | SnapshotNotFound | Retain distinct CalendarError.SnapshotNotFound semantic code |
| CalendarError | UnsupportedSchema | Retain distinct CalendarError.UnsupportedSchema semantic code |
| CalendarError | IntegrityFailure | Retain distinct CalendarError.IntegrityFailure semantic code |
| CalendarError | SignatureVerificationFailure | Retain distinct CalendarError.SignatureVerificationFailure semantic code |
| CalendarError | RegistryUpdateRejected | Retain distinct CalendarError.RegistryUpdateRejected semantic code |
| CalendarError | ResourceBudgetExceeded | Resource(BudgetExceeded) |
| CalendarError | CompatibilityFailure | Retain distinct CalendarError.CompatibilityFailure semantic code |
| ClassificationError | UnknownScheme | Retain distinct ClassificationError.UnknownScheme semantic code |
| ClassificationError | UnknownSchemeRevision | Retain distinct ClassificationError.UnknownSchemeRevision semantic code |
| ClassificationError | UnknownConcept | Retain distinct ClassificationError.UnknownConcept semantic code |
| ClassificationError | UnknownConceptRevision | Retain distinct ClassificationError.UnknownConceptRevision semantic code |
| ClassificationError | UnknownCode | Retain distinct ClassificationError.UnknownCode semantic code |
| ClassificationError | UnknownNamespace | Retain distinct ClassificationError.UnknownNamespace semantic code |
| ClassificationError | UnknownMapping | Retain distinct ClassificationError.UnknownMapping semantic code |
| ClassificationError | UnknownCrosswalk | Retain distinct ClassificationError.UnknownCrosswalk semantic code |
| ClassificationError | UnknownDimension | Retain distinct ClassificationError.UnknownDimension semantic code |
| ClassificationError | InvalidScheme | Retain distinct ClassificationError.InvalidScheme semantic code |
| ClassificationError | InvalidConcept | Retain distinct ClassificationError.InvalidConcept semantic code |
| ClassificationError | InvalidCode | Retain distinct ClassificationError.InvalidCode semantic code |
| ClassificationError | InvalidRelationship | Retain distinct ClassificationError.InvalidRelationship semantic code |
| ClassificationError | InvalidHierarchy | Retain distinct ClassificationError.InvalidHierarchy semantic code |
| ClassificationError | InvalidAssignment | Retain distinct ClassificationError.InvalidAssignment semantic code |
| ClassificationError | InvalidMapping | Retain distinct ClassificationError.InvalidMapping semantic code |
| ClassificationError | InvalidCrosswalk | Retain distinct ClassificationError.InvalidCrosswalk semantic code |
| ClassificationError | InvalidAllocationWeight | Retain distinct ClassificationError.InvalidAllocationWeight semantic code |
| ClassificationError | InvalidRule | Retain distinct ClassificationError.InvalidRule semantic code |
| ClassificationError | DuplicateCode | Retain distinct ClassificationError.DuplicateCode semantic code |
| ClassificationError | DuplicateIdentity | Retain distinct ClassificationError.DuplicateIdentity semantic code |
| ClassificationError | NamespaceConflict | Retain distinct ClassificationError.NamespaceConflict semantic code |
| ClassificationError | HierarchyCycle | Retain distinct ClassificationError.HierarchyCycle semantic code |
| ClassificationError | OrphanConcept | Retain distinct ClassificationError.OrphanConcept semantic code |
| ClassificationError | IncompatibleDimensions | Retain distinct ClassificationError.IncompatibleDimensions semantic code |
| ClassificationError | AmbiguousClassification | Retain distinct ClassificationError.AmbiguousClassification semantic code |
| ClassificationError | AmbiguousMapping | Retain distinct ClassificationError.AmbiguousMapping semantic code |
| ClassificationError | UnmappedConcept | Retain distinct ClassificationError.UnmappedConcept semantic code |
| ClassificationError | InformationLoss | Retain distinct ClassificationError.InformationLoss semantic code |
| ClassificationError | ConflictingDefinitions | Retain distinct ClassificationError.ConflictingDefinitions semantic code |
| ClassificationError | ConflictingAssignments | Retain distinct ClassificationError.ConflictingAssignments semantic code |
| ClassificationError | DeprecatedConcept | Retain distinct ClassificationError.DeprecatedConcept semantic code |
| ClassificationError | WithdrawnConcept | Retain distinct ClassificationError.WithdrawnConcept semantic code |
| ClassificationError | MissingReferenceData | Retain distinct ClassificationError.MissingReferenceData semantic code |
| ClassificationError | StaleReferenceData | Retain distinct ClassificationError.StaleReferenceData semantic code |
| ClassificationError | UnsupportedRevision | Retain distinct ClassificationError.UnsupportedRevision semantic code |
| ClassificationError | UnsupportedSchema | Retain distinct ClassificationError.UnsupportedSchema semantic code |
| ClassificationError | InvalidEffectivePeriod | Retain distinct ClassificationError.InvalidEffectivePeriod semantic code |
| ClassificationError | LicensingRestriction | Retain distinct ClassificationError.LicensingRestriction semantic code |
| ClassificationError | IntegrityFailure | Retain distinct ClassificationError.IntegrityFailure semantic code |
| ClassificationError | SignatureVerificationFailure | Retain distinct ClassificationError.SignatureVerificationFailure semantic code |
| ClassificationError | RegistryUpdateRejected | Retain distinct ClassificationError.RegistryUpdateRejected semantic code |
| ClassificationError | ResourceBudgetExceeded | Resource(BudgetExceeded) |
| ClassificationError | CompatibilityFailure | Retain distinct ClassificationError.CompatibilityFailure semantic code |
| CommodityError | UnknownCommodity | Retain distinct CommodityError.UnknownCommodity semantic code |
| CommodityError | UnknownDefinition | Retain distinct CommodityError.UnknownDefinition semantic code |
| CommodityError | UnknownClassification | Retain distinct CommodityError.UnknownClassification semantic code |
| CommodityError | UnknownSpecification | Retain distinct CommodityError.UnknownSpecification semantic code |
| CommodityError | UnknownGrade | Retain distinct CommodityError.UnknownGrade semantic code |
| CommodityError | UnknownCharacteristic | Retain distinct CommodityError.UnknownCharacteristic semantic code |
| CommodityError | UnknownVariety | Retain distinct CommodityError.UnknownVariety semantic code |
| CommodityError | AmbiguousCommodity | Retain distinct CommodityError.AmbiguousCommodity semantic code |
| CommodityError | AmbiguousAlias | Retain distinct CommodityError.AmbiguousAlias semantic code |
| CommodityError | InvalidIdentifier | Retain distinct CommodityError.InvalidIdentifier semantic code |
| CommodityError | IdentityCollision | Retain distinct CommodityError.IdentityCollision semantic code |
| CommodityError | NamespaceConflict | Retain distinct CommodityError.NamespaceConflict semantic code |
| CommodityError | InvalidDefinition | Retain distinct CommodityError.InvalidDefinition semantic code |
| CommodityError | InvalidClassification | Retain distinct CommodityError.InvalidClassification semantic code |
| CommodityError | ClassificationCycle | Retain distinct CommodityError.ClassificationCycle semantic code |
| CommodityError | InvalidCharacteristic | Retain distinct CommodityError.InvalidCharacteristic semantic code |
| CommodityError | InvalidCharacteristicValue | Retain distinct CommodityError.InvalidCharacteristicValue semantic code |
| CommodityError | InvalidSpecification | Retain distinct CommodityError.InvalidSpecification semantic code |
| CommodityError | InvalidGrade | Retain distinct CommodityError.InvalidGrade semantic code |
| CommodityError | InvalidQualityObservation | Retain distinct CommodityError.InvalidQualityObservation semantic code |
| CommodityError | InvalidComposition | Retain distinct CommodityError.InvalidComposition semantic code |
| CommodityError | InvalidConstituentFraction | Retain distinct CommodityError.InvalidConstituentFraction semantic code |
| CommodityError | IncompatibleMeasurementUnit | Retain distinct CommodityError.IncompatibleMeasurementUnit semantic code |
| CommodityError | MissingMeasurementContext | Retain distinct CommodityError.MissingMeasurementContext semantic code |
| CommodityError | InvalidMeasurementBasis | Retain distinct CommodityError.InvalidMeasurementBasis semantic code |
| CommodityError | MissingRequiredCharacteristic | Retain distinct CommodityError.MissingRequiredCharacteristic semantic code |
| CommodityError | InsufficientEvidence | Retain distinct CommodityError.InsufficientEvidence semantic code |
| CommodityError | ConflictingEvidence | Retain distinct CommodityError.ConflictingEvidence semantic code |
| CommodityError | InvalidOrigin | Retain distinct CommodityError.InvalidOrigin semantic code |
| CommodityError | InvalidCertificationReference | Retain distinct CommodityError.InvalidCertificationReference semantic code |
| CommodityError | InvalidRelationship | Retain distinct CommodityError.InvalidRelationship semantic code |
| CommodityError | RelationshipCycle | Retain distinct CommodityError.RelationshipCycle semantic code |
| CommodityError | IncompatibleCommodity | Retain distinct CommodityError.IncompatibleCommodity semantic code |
| CommodityError | NonEquivalentSpecification | Retain distinct CommodityError.NonEquivalentSpecification semantic code |
| CommodityError | UnsupportedClassificationMapping | Retain distinct CommodityError.UnsupportedClassificationMapping semantic code |
| CommodityError | DefinitionNotFound | Retain distinct CommodityError.DefinitionNotFound semantic code |
| CommodityError | SnapshotNotFound | Retain distinct CommodityError.SnapshotNotFound semantic code |
| CommodityError | UnsupportedSchema | Retain distinct CommodityError.UnsupportedSchema semantic code |
| CommodityError | UnsupportedExtension | Retain distinct CommodityError.UnsupportedExtension semantic code |
| CommodityError | UntrustedSource | Retain distinct CommodityError.UntrustedSource semantic code |
| CommodityError | IntegrityFailure | Retain distinct CommodityError.IntegrityFailure semantic code |
| CommodityError | SignatureVerificationFailure | Retain distinct CommodityError.SignatureVerificationFailure semantic code |
| CommodityError | RegistryUpdateRejected | Retain distinct CommodityError.RegistryUpdateRejected semantic code |
| CommodityError | ResourceBudgetExceeded | Resource(BudgetExceeded) |
| CommodityError | CompatibilityFailure | Retain distinct CommodityError.CompatibilityFailure semantic code |
| ContractError | InvalidContractIdentity | Retain distinct ContractError.InvalidContractIdentity semantic code |
| ContractError | InvalidContractDefinition | Retain distinct ContractError.InvalidContractDefinition semantic code |
| ContractError | UnknownContractType | Retain distinct ContractError.UnknownContractType semantic code |
| ContractError | UnsupportedSchema | Retain distinct ContractError.UnsupportedSchema semantic code |
| ContractError | InvalidNamespace | Retain distinct ContractError.InvalidNamespace semantic code |
| ContractError | MissingParty | Retain distinct ContractError.MissingParty semantic code |
| ContractError | InvalidPartyRole | Retain distinct ContractError.InvalidPartyRole semantic code |
| ContractError | MissingCapacityEvidence | Retain distinct ContractError.MissingCapacityEvidence semantic code |
| ContractError | InvalidFormationRecord | Retain distinct ContractError.InvalidFormationRecord semantic code |
| ContractError | MissingClause | Retain distinct ContractError.MissingClause semantic code |
| ContractError | InvalidClauseReference | Retain distinct ContractError.InvalidClauseReference semantic code |
| ContractError | ConflictingClause | Retain distinct ContractError.ConflictingClause semantic code |
| ContractError | AmbiguousTerm | Retain distinct ContractError.AmbiguousTerm semantic code |
| ContractError | InvalidConsideration | Retain distinct ContractError.InvalidConsideration semantic code |
| ContractError | InvalidMonetaryAmount | Retain distinct ContractError.InvalidMonetaryAmount semantic code |
| ContractError | CurrencyMismatch | Retain distinct ContractError.CurrencyMismatch semantic code |
| ContractError | InvalidPaymentTerms | Retain distinct ContractError.InvalidPaymentTerms semantic code |
| ContractError | InvalidRight | Retain distinct ContractError.InvalidRight semantic code |
| ContractError | InvalidObligation | Retain distinct ContractError.InvalidObligation semantic code |
| ContractError | InvalidCommitment | Retain distinct ContractError.InvalidCommitment semantic code |
| ContractError | InvalidCondition | Retain distinct ContractError.InvalidCondition semantic code |
| ContractError | IndeterminateCondition | Retain distinct ContractError.IndeterminateCondition semantic code |
| ContractError | InvalidCovenant | Retain distinct ContractError.InvalidCovenant semantic code |
| ContractError | InvalidPerformanceRequirement | Retain distinct ContractError.InvalidPerformanceRequirement semantic code |
| ContractError | InvalidGuarantee | Retain distinct ContractError.InvalidGuarantee semantic code |
| ContractError | InvalidCollateralReference | Retain distinct ContractError.InvalidCollateralReference semantic code |
| ContractError | InvalidTemporalContext | Retain distinct ContractError.InvalidTemporalContext semantic code |
| ContractError | InvalidContractRelationship | Retain distinct ContractError.InvalidContractRelationship semantic code |
| ContractError | InvalidAmendment | Retain distinct ContractError.InvalidAmendment semantic code |
| ContractError | RevisionConflict | Retain distinct ContractError.RevisionConflict semantic code |
| ContractError | InvalidAssignment | Retain distinct ContractError.InvalidAssignment semantic code |
| ContractError | InvalidNovation | Retain distinct ContractError.InvalidNovation semantic code |
| ContractError | InvalidLifecycleTransition | Retain distinct ContractError.InvalidLifecycleTransition semantic code |
| ContractError | InvalidTermination | Retain distinct ContractError.InvalidTermination semantic code |
| ContractError | MissingEvidence | Retain distinct ContractError.MissingEvidence semantic code |
| ContractError | ConflictingEvidence | Retain distinct ContractError.ConflictingEvidence semantic code |
| ContractError | InvalidJurisdictionReference | Retain distinct ContractError.InvalidJurisdictionReference semantic code |
| ContractError | MissingExecutionEvidence | Retain distinct ContractError.MissingExecutionEvidence semantic code |
| ContractError | InvalidProvenance | Retain distinct ContractError.InvalidProvenance semantic code |
| ContractError | IntegrityReferenceFailure | Retain distinct ContractError.IntegrityReferenceFailure semantic code |
| ContractError | UnsupportedExtension | Retain distinct ContractError.UnsupportedExtension semantic code |
| ContractError | ResourceBudgetExceeded | Resource(BudgetExceeded) |
| ContractError | CompatibilityFailure | Retain distinct ContractError.CompatibilityFailure semantic code |
| ContractError | HistoricalResolutionFailure | Retain distinct ContractError.HistoricalResolutionFailure semantic code |
| EventError | InvalidEventIdentity | Retain distinct EventError.InvalidEventIdentity semantic code |
| EventError | InvalidEventDefinition | Retain distinct EventError.InvalidEventDefinition semantic code |
| EventError | UnknownEventType | Retain distinct EventError.UnknownEventType semantic code |
| EventError | UnknownSchemaVersion | Retain distinct EventError.UnknownSchemaVersion semantic code |
| EventError | UnsupportedSchema | Retain distinct EventError.UnsupportedSchema semantic code |
| EventError | InvalidNamespace | Retain distinct EventError.InvalidNamespace semantic code |
| EventError | InvalidParticipant | Retain distinct EventError.InvalidParticipant semantic code |
| EventError | MissingParticipant | Retain distinct EventError.MissingParticipant semantic code |
| EventError | InvalidParticipantRole | Retain distinct EventError.InvalidParticipantRole semantic code |
| EventError | InvalidResource | Retain distinct EventError.InvalidResource semantic code |
| EventError | MissingResource | Retain distinct EventError.MissingResource semantic code |
| EventError | InvalidResourceRole | Retain distinct EventError.InvalidResourceRole semantic code |
| EventError | InvalidQuantity | Retain distinct EventError.InvalidQuantity semantic code |
| EventError | IncompatibleUnit | Retain distinct EventError.IncompatibleUnit semantic code |
| EventError | InvalidMonetaryAmount | Retain distinct EventError.InvalidMonetaryAmount semantic code |
| EventError | CurrencyMismatch | Retain distinct EventError.CurrencyMismatch semantic code |
| EventError | MissingMeasurement | Retain distinct EventError.MissingMeasurement semantic code |
| EventError | InvalidConsideration | Retain distinct EventError.InvalidConsideration semantic code |
| EventError | InvalidEconomicEffect | Retain distinct EventError.InvalidEconomicEffect semantic code |
| EventError | InconsistentEconomicEffect | Retain distinct EventError.InconsistentEconomicEffect semantic code |
| EventError | InvalidTemporalContext | Retain distinct EventError.InvalidTemporalContext semantic code |
| EventError | InvalidEventRelationship | Retain distinct EventError.InvalidEventRelationship semantic code |
| EventError | InvalidEventComposition | Retain distinct EventError.InvalidEventComposition semantic code |
| EventError | InvalidLifecycleTransition | Retain distinct EventError.InvalidLifecycleTransition semantic code |
| EventError | InvalidCorrection | Retain distinct EventError.InvalidCorrection semantic code |
| EventError | RevisionConflict | Retain distinct EventError.RevisionConflict semantic code |
| EventError | DuplicateIdentityConflict | Retain distinct EventError.DuplicateIdentityConflict semantic code |
| EventError | MissingEvidence | Retain distinct EventError.MissingEvidence semantic code |
| EventError | ConflictingEvidence | Retain distinct EventError.ConflictingEvidence semantic code |
| EventError | InvalidProvenance | Retain distinct EventError.InvalidProvenance semantic code |
| EventError | InvalidClassification | Retain distinct EventError.InvalidClassification semantic code |
| EventError | AmbiguousClassification | Retain distinct EventError.AmbiguousClassification semantic code |
| EventError | InvalidCustomDefinition | Retain distinct EventError.InvalidCustomDefinition semantic code |
| EventError | UnsupportedExtension | Retain distinct EventError.UnsupportedExtension semantic code |
| EventError | IntegrityReferenceFailure | Retain distinct EventError.IntegrityReferenceFailure semantic code |
| EventError | PrivacyContractViolation | Retain distinct EventError.PrivacyContractViolation semantic code |
| EventError | ResourceBudgetExceeded | Resource(BudgetExceeded) |
| EventError | CompatibilityFailure | Retain distinct EventError.CompatibilityFailure semantic code |
| EventError | HistoricalResolutionFailure | Retain distinct EventError.HistoricalResolutionFailure semantic code |
| FinancialMathError | InvalidAmount | Retain distinct FinancialMathError.InvalidAmount semantic code |
| FinancialMathError | InvalidRate | Retain distinct FinancialMathError.InvalidRate semantic code |
| FinancialMathError | InvalidPercentage | Retain distinct FinancialMathError.InvalidPercentage semantic code |
| FinancialMathError | InvalidRatio | Retain distinct FinancialMathError.InvalidRatio semantic code |
| FinancialMathError | InvalidWeight | Retain distinct FinancialMathError.InvalidWeight semantic code |
| FinancialMathError | InvalidSpread | Retain distinct FinancialMathError.InvalidSpread semantic code |
| FinancialMathError | InvalidCurrency | Retain distinct FinancialMathError.InvalidCurrency semantic code |
| FinancialMathError | InvalidPeriod | Retain distinct FinancialMathError.InvalidPeriod semantic code |
| FinancialMathError | InvalidDate | Retain distinct FinancialMathError.InvalidDate semantic code |
| FinancialMathError | InvalidDayCountReference | Retain distinct FinancialMathError.InvalidDayCountReference semantic code |
| FinancialMathError | InvalidCompoundingConvention | Retain distinct FinancialMathError.InvalidCompoundingConvention semantic code |
| FinancialMathError | InvalidPaymentTiming | Retain distinct FinancialMathError.InvalidPaymentTiming semantic code |
| FinancialMathError | InvalidCashFlow | Retain distinct FinancialMathError.InvalidCashFlow semantic code |
| FinancialMathError | InvalidSchedule | Retain distinct FinancialMathError.InvalidSchedule semantic code |
| FinancialMathError | InvalidPrecisionPolicy | Retain distinct FinancialMathError.InvalidPrecisionPolicy semantic code |
| FinancialMathError | InvalidRoundingPolicy | Retain distinct FinancialMathError.InvalidRoundingPolicy semantic code |
| FinancialMathError | InvalidSolverPolicy | Retain distinct FinancialMathError.InvalidSolverPolicy semantic code |
| FinancialMathError | InvalidMathematicalDomain | Retain distinct FinancialMathError.InvalidMathematicalDomain semantic code |
| FinancialMathError | MissingInput | Retain distinct FinancialMathError.MissingInput semantic code |
| FinancialMathError | MissingRate | Retain distinct FinancialMathError.MissingRate semantic code |
| FinancialMathError | MissingCurrency | Retain distinct FinancialMathError.MissingCurrency semantic code |
| FinancialMathError | MissingTemporalConvention | Retain distinct FinancialMathError.MissingTemporalConvention semantic code |
| FinancialMathError | MissingCashFlow | Retain distinct FinancialMathError.MissingCashFlow semantic code |
| FinancialMathError | CurrencyMismatch | Retain distinct FinancialMathError.CurrencyMismatch semantic code |
| FinancialMathError | UnitMismatch | Retain distinct FinancialMathError.UnitMismatch semantic code |
| FinancialMathError | TemporalMismatch | Retain distinct FinancialMathError.TemporalMismatch semantic code |
| FinancialMathError | DivisionByZero | Retain distinct FinancialMathError.DivisionByZero semantic code |
| FinancialMathError | UndefinedRatio | Retain distinct FinancialMathError.UndefinedRatio semantic code |
| FinancialMathError | InvalidLogarithm | Retain distinct FinancialMathError.InvalidLogarithm semantic code |
| FinancialMathError | InvalidExponent | Retain distinct FinancialMathError.InvalidExponent semantic code |
| FinancialMathError | ArithmeticOverflow | Retain distinct FinancialMathError.ArithmeticOverflow semantic code |
| FinancialMathError | ArithmeticUnderflow | Retain distinct FinancialMathError.ArithmeticUnderflow semantic code |
| FinancialMathError | PrecisionLoss | Retain distinct FinancialMathError.PrecisionLoss semantic code |
| FinancialMathError | ApproximationFailure | Retain distinct FinancialMathError.ApproximationFailure semantic code |
| FinancialMathError | ApproximationToleranceExceeded | Retain distinct FinancialMathError.ApproximationToleranceExceeded semantic code |
| FinancialMathError | NumericalInstability | Retain distinct FinancialMathError.NumericalInstability semantic code |
| FinancialMathError | InvalidRootBracket | Retain distinct FinancialMathError.InvalidRootBracket semantic code |
| FinancialMathError | MultipleRoots | Retain distinct FinancialMathError.MultipleRoots semantic code |
| FinancialMathError | RootNotEstablished | Retain distinct FinancialMathError.RootNotEstablished semantic code |
| FinancialMathError | ConvergenceFailure | Retain distinct FinancialMathError.ConvergenceFailure semantic code |
| FinancialMathError | ScheduleReconciliationFailure | Retain distinct FinancialMathError.ScheduleReconciliationFailure semantic code |
| FinancialMathError | AllocationReconciliationFailure | Retain distinct FinancialMathError.AllocationReconciliationFailure semantic code |
| FinancialMathError | ResourceBudgetExceeded | Resource(BudgetExceeded) |
| FinancialMathError | ExecutionCancelled | Resource(Cancelled) |
| FinancialMathError | UnsupportedMethod | Retain distinct FinancialMathError.UnsupportedMethod semantic code |
| FinancialMathError | UnknownMethodVersion | Retain distinct FinancialMathError.UnknownMethodVersion semantic code |
| FinancialMathError | CompatibilityFailure | Retain distinct FinancialMathError.CompatibilityFailure semantic code |
| FinancialMathError | IntegrityFailure | Retain distinct FinancialMathError.IntegrityFailure semantic code |
| InstrumentError | UnknownInstrument | Retain distinct InstrumentError.UnknownInstrument semantic code |
| InstrumentError | AmbiguousInstrument | Retain distinct InstrumentError.AmbiguousInstrument semantic code |
| InstrumentError | InvalidIdentifier | Retain distinct InstrumentError.InvalidIdentifier semantic code |
| InstrumentError | InvalidIdentifierChecksum | Retain distinct InstrumentError.InvalidIdentifierChecksum semantic code |
| InstrumentError | IdentifierCollision | Retain distinct InstrumentError.IdentifierCollision semantic code |
| InstrumentError | NamespaceConflict | Retain distinct InstrumentError.NamespaceConflict semantic code |
| InstrumentError | UnauthorisedNamespace | Retain distinct InstrumentError.UnauthorisedNamespace semantic code |
| InstrumentError | UnknownInstrumentType | Retain distinct InstrumentError.UnknownInstrumentType semantic code |
| InstrumentError | UnsupportedInstrumentType | Retain distinct InstrumentError.UnsupportedInstrumentType semantic code |
| InstrumentError | InvalidDefinition | Retain distinct InstrumentError.InvalidDefinition semantic code |
| InstrumentError | IncompleteDefinition | Retain distinct InstrumentError.IncompleteDefinition semantic code |
| InstrumentError | InvalidClassification | Retain distinct InstrumentError.InvalidClassification semantic code |
| InstrumentError | InvalidCurrencyReference | Retain distinct InstrumentError.InvalidCurrencyReference semantic code |
| InstrumentError | InvalidPartyReference | Retain distinct InstrumentError.InvalidPartyReference semantic code |
| InstrumentError | InvalidContractualTerms | Retain distinct InstrumentError.InvalidContractualTerms semantic code |
| InstrumentError | InvalidCouponTerms | Retain distinct InstrumentError.InvalidCouponTerms semantic code |
| InstrumentError | InvalidPaymentFrequency | Retain distinct InstrumentError.InvalidPaymentFrequency semantic code |
| InstrumentError | InvalidMaturity | Retain distinct InstrumentError.InvalidMaturity semantic code |
| InstrumentError | InvalidConversionRatio | Retain distinct InstrumentError.InvalidConversionRatio semantic code |
| InstrumentError | InvalidUnderlyingReference | Retain distinct InstrumentError.InvalidUnderlyingReference semantic code |
| InstrumentError | InvalidCollateralReference | Retain distinct InstrumentError.InvalidCollateralReference semantic code |
| InstrumentError | InvalidRelationship | Retain distinct InstrumentError.InvalidRelationship semantic code |
| InstrumentError | CircularRelationship | Retain distinct InstrumentError.CircularRelationship semantic code |
| InstrumentError | InvalidLifecycleTransition | Retain distinct InstrumentError.InvalidLifecycleTransition semantic code |
| InstrumentError | InvalidEffectivePeriod | Retain distinct InstrumentError.InvalidEffectivePeriod semantic code |
| InstrumentError | DefinitionNotFound | Retain distinct InstrumentError.DefinitionNotFound semantic code |
| InstrumentError | SnapshotNotFound | Retain distinct InstrumentError.SnapshotNotFound semantic code |
| InstrumentError | SnapshotConflict | Retain distinct InstrumentError.SnapshotConflict semantic code |
| InstrumentError | UnsupportedSchema | Retain distinct InstrumentError.UnsupportedSchema semantic code |
| InstrumentError | UnsupportedExtension | Retain distinct InstrumentError.UnsupportedExtension semantic code |
| InstrumentError | UntrustedSource | Retain distinct InstrumentError.UntrustedSource semantic code |
| InstrumentError | IntegrityFailure | Retain distinct InstrumentError.IntegrityFailure semantic code |
| InstrumentError | SignatureVerificationFailure | Retain distinct InstrumentError.SignatureVerificationFailure semantic code |
| InstrumentError | RegistryUpdateRejected | Retain distinct InstrumentError.RegistryUpdateRejected semantic code |
| InstrumentError | ResourceBudgetExceeded | Resource(BudgetExceeded) |
| InstrumentError | CompatibilityFailure | Retain distinct InstrumentError.CompatibilityFailure semantic code |
| MarketDataError | UnknownObservation | Retain distinct MarketDataError.UnknownObservation semantic code |
| MarketDataError | UnknownSeries | Retain distinct MarketDataError.UnknownSeries semantic code |
| MarketDataError | UnknownSource | Retain distinct MarketDataError.UnknownSource semantic code |
| MarketDataError | UnknownProvider | Retain distinct MarketDataError.UnknownProvider semantic code |
| MarketDataError | UnknownMarket | Retain distinct MarketDataError.UnknownMarket semantic code |
| MarketDataError | UnknownVenue | Retain distinct MarketDataError.UnknownVenue semantic code |
| MarketDataError | UnknownInstrument | Retain distinct MarketDataError.UnknownInstrument semantic code |
| MarketDataError | UnknownCurrency | Retain distinct MarketDataError.UnknownCurrency semantic code |
| MarketDataError | UnknownUnit | Retain distinct MarketDataError.UnknownUnit semantic code |
| MarketDataError | UnknownBenchmark | Retain distinct MarketDataError.UnknownBenchmark semantic code |
| MarketDataError | InvalidObservation | Retain distinct MarketDataError.InvalidObservation semantic code |
| MarketDataError | InvalidDecimal | Retain distinct MarketDataError.InvalidDecimal semantic code |
| MarketDataError | InvalidPrice | Retain distinct MarketDataError.InvalidPrice semantic code |
| MarketDataError | InvalidExchangeRate | Retain distinct MarketDataError.InvalidExchangeRate semantic code |
| MarketDataError | InvalidQuotationDirection | Retain distinct MarketDataError.InvalidQuotationDirection semantic code |
| MarketDataError | InvalidInterestRateConvention | Retain distinct MarketDataError.InvalidInterestRateConvention semantic code |
| MarketDataError | InvalidPriceBasis | Retain distinct MarketDataError.InvalidPriceBasis semantic code |
| MarketDataError | InvalidQuantity | Retain distinct MarketDataError.InvalidQuantity semantic code |
| MarketDataError | InvalidTimestamp | Retain distinct MarketDataError.InvalidTimestamp semantic code |
| MarketDataError | InvalidSequence | Retain distinct MarketDataError.InvalidSequence semantic code |
| MarketDataError | InvalidRevision | Retain distinct MarketDataError.InvalidRevision semantic code |
| MarketDataError | InvalidSnapshot | Retain distinct MarketDataError.InvalidSnapshot semantic code |
| MarketDataError | DuplicateObservation | Retain distinct MarketDataError.DuplicateObservation semantic code |
| MarketDataError | ConflictingObservation | Retain distinct MarketDataError.ConflictingObservation semantic code |
| MarketDataError | ConflictingSource | Retain distinct MarketDataError.ConflictingSource semantic code |
| MarketDataError | AmbiguousInstrument | Retain distinct MarketDataError.AmbiguousInstrument semantic code |
| MarketDataError | AmbiguousQuotation | Retain distinct MarketDataError.AmbiguousQuotation semantic code |
| MarketDataError | MissingObservation | Retain distinct MarketDataError.MissingObservation semantic code |
| MarketDataError | MissingReferenceData | Retain distinct MarketDataError.MissingReferenceData semantic code |
| MarketDataError | MissingProvenance | Retain distinct MarketDataError.MissingProvenance semantic code |
| MarketDataError | MissingVerificationEvidence | Retain distinct MarketDataError.MissingVerificationEvidence semantic code |
| MarketDataError | StaleObservation | Retain distinct MarketDataError.StaleObservation semantic code |
| MarketDataError | ExpiredQuotation | Retain distinct MarketDataError.ExpiredQuotation semantic code |
| MarketDataError | IncompleteSeries | Retain distinct MarketDataError.IncompleteSeries semantic code |
| MarketDataError | SequenceGap | Retain distinct MarketDataError.SequenceGap semantic code |
| MarketDataError | ProviderUnavailable | Retain distinct MarketDataError.ProviderUnavailable semantic code |
| MarketDataError | MarketUnavailable | Retain distinct MarketDataError.MarketUnavailable semantic code |
| MarketDataError | UnsupportedObservationType | Retain distinct MarketDataError.UnsupportedObservationType semantic code |
| MarketDataError | UnsupportedProviderSchema | Retain distinct MarketDataError.UnsupportedProviderSchema semantic code |
| MarketDataError | UnsupportedQuotationConvention | Retain distinct MarketDataError.UnsupportedQuotationConvention semantic code |
| MarketDataError | UnresolvedCurrencyPair | Retain distinct MarketDataError.UnresolvedCurrencyPair semantic code |
| MarketDataError | UnresolvedInstrument | Retain distinct MarketDataError.UnresolvedInstrument semantic code |
| MarketDataError | UnresolvedRatePath | Retain distinct MarketDataError.UnresolvedRatePath semantic code |
| MarketDataError | LicensingRestriction | Retain distinct MarketDataError.LicensingRestriction semantic code |
| MarketDataError | EntitlementRequired | Retain distinct MarketDataError.EntitlementRequired semantic code |
| MarketDataError | IntegrityFailure | Retain distinct MarketDataError.IntegrityFailure semantic code |
| MarketDataError | SignatureVerificationFailure | Retain distinct MarketDataError.SignatureVerificationFailure semantic code |
| MarketDataError | ResourceBudgetExceeded | Resource(BudgetExceeded) |
| MarketDataError | StorageFailure | Retain distinct MarketDataError.StorageFailure semantic code |
| MarketDataError | SnapshotUnavailable | Retain distinct MarketDataError.SnapshotUnavailable semantic code |
| MarketDataError | UpdateRejected | Retain distinct MarketDataError.UpdateRejected semantic code |
| MarketDataError | CompatibilityFailure | Retain distinct MarketDataError.CompatibilityFailure semantic code |
| StandardsError | UnknownStandard | Retain distinct StandardsError.UnknownStandard semantic code |
| StandardsError | UnknownAuthority | Retain distinct StandardsError.UnknownAuthority semantic code |
| StandardsError | UnknownFamily | Retain distinct StandardsError.UnknownFamily semantic code |
| StandardsError | UnknownEdition | Retain distinct StandardsError.UnknownEdition semantic code |
| StandardsError | UnknownRevision | Retain distinct StandardsError.UnknownRevision semantic code |
| StandardsError | UnknownPublication | Retain distinct StandardsError.UnknownPublication semantic code |
| StandardsError | UnknownRequirement | Retain distinct StandardsError.UnknownRequirement semantic code |
| StandardsError | UnknownClause | Retain distinct StandardsError.UnknownClause semantic code |
| StandardsError | UnknownAmendment | Retain distinct StandardsError.UnknownAmendment semantic code |
| StandardsError | UnknownInterpretation | Retain distinct StandardsError.UnknownInterpretation semantic code |
| StandardsError | UnknownProfile | Retain distinct StandardsError.UnknownProfile semantic code |
| StandardsError | UnknownAdoption | Retain distinct StandardsError.UnknownAdoption semantic code |
| StandardsError | UnknownCapability | Retain distinct StandardsError.UnknownCapability semantic code |
| StatisticsError | InvalidObservation | Retain distinct StatisticsError.InvalidObservation semantic code |
| StatisticsError | MissingObservation | Retain distinct StatisticsError.MissingObservation semantic code |
| StatisticsError | NonFiniteInput | Retain distinct StatisticsError.NonFiniteInput semantic code |
| StatisticsError | InsufficientObservations | Retain distinct StatisticsError.InsufficientObservations semantic code |
| StatisticsError | InvalidWeight | Retain distinct StatisticsError.InvalidWeight semantic code |
| StatisticsError | InvalidProbability | Retain distinct StatisticsError.InvalidProbability semantic code |
| StatisticsError | InvalidDistributionParameter | Retain distinct StatisticsError.InvalidDistributionParameter semantic code |
| StatisticsError | InvalidDistributionSupport | Retain distinct StatisticsError.InvalidDistributionSupport semantic code |
| StatisticsError | UndefinedStatistic | Retain distinct StatisticsError.UndefinedStatistic semantic code |
| StatisticsError | UndefinedMoment | Retain distinct StatisticsError.UndefinedMoment semantic code |
| StatisticsError | DivisionByZero | Retain distinct StatisticsError.DivisionByZero semantic code |
| StatisticsError | NumericOverflow | Retain distinct StatisticsError.NumericOverflow semantic code |
| StatisticsError | NumericUnderflow | Retain distinct StatisticsError.NumericUnderflow semantic code |
| StatisticsError | PrecisionRequirementNotMet | Retain distinct StatisticsError.PrecisionRequirementNotMet semantic code |
| StatisticsError | NumericalInstability | Retain distinct StatisticsError.NumericalInstability semantic code |
| StatisticsError | InvalidMatrixDimensions | Retain distinct StatisticsError.InvalidMatrixDimensions semantic code |
| StatisticsError | SingularMatrix | Retain distinct StatisticsError.SingularMatrix semantic code |
| StatisticsError | InvalidCovarianceMatrix | Retain distinct StatisticsError.InvalidCovarianceMatrix semantic code |
| StatisticsError | InvalidCorrelationMatrix | Retain distinct StatisticsError.InvalidCorrelationMatrix semantic code |
| StatisticsError | InvalidSamplingFrame | Retain distinct StatisticsError.InvalidSamplingFrame semantic code |
| StatisticsError | InvalidSampleSize | Retain distinct StatisticsError.InvalidSampleSize semantic code |
| StatisticsError | InvalidHypothesis | Retain distinct StatisticsError.InvalidHypothesis semantic code |
| StatisticsError | InvalidConfidenceLevel | Retain distinct StatisticsError.InvalidConfidenceLevel semantic code |
| StatisticsError | InvalidRegressionModel | Retain distinct StatisticsError.InvalidRegressionModel semantic code |
| StatisticsError | InvalidTimeSeries | Retain distinct StatisticsError.InvalidTimeSeries semantic code |
| StatisticsError | InvalidForecastHorizon | Retain distinct StatisticsError.InvalidForecastHorizon semantic code |
| StatisticsError | InvalidModelAssumption | Retain distinct StatisticsError.InvalidModelAssumption semantic code |
| StatisticsError | InvalidSimulationConfiguration | Retain distinct StatisticsError.InvalidSimulationConfiguration semantic code |
| StatisticsError | InvalidRandomStream | Retain distinct StatisticsError.InvalidRandomStream semantic code |
| StatisticsError | InvalidSurvivalObservation | Retain distinct StatisticsError.InvalidSurvivalObservation semantic code |
| StatisticsError | InvalidOptimisationConstraint | Retain distinct StatisticsError.InvalidOptimisationConstraint semantic code |
| StatisticsError | NonConvergence | Retain distinct StatisticsError.NonConvergence semantic code |
| StatisticsError | UnsupportedMethod | Retain distinct StatisticsError.UnsupportedMethod semantic code |
| StatisticsError | UnsupportedExecutionMode | Retain distinct StatisticsError.UnsupportedExecutionMode semantic code |
| StatisticsError | IncompatiblePartialStatistics | Retain distinct StatisticsError.IncompatiblePartialStatistics semantic code |
| StatisticsError | DuplicatePartition | Retain distinct StatisticsError.DuplicatePartition semantic code |
| StatisticsError | ApproximationRequirementNotMet | Retain distinct StatisticsError.ApproximationRequirementNotMet semantic code |
| StatisticsError | MissingReproducibilityEvidence | Retain distinct StatisticsError.MissingReproducibilityEvidence semantic code |
| StatisticsError | PrivacyRequirementNotMet | Retain distinct StatisticsError.PrivacyRequirementNotMet semantic code |
| StatisticsError | ResourceBudgetExceeded | Resource(BudgetExceeded) |
| StatisticsError | CalculationCancelled | Resource(Cancelled) |
| StatisticsError | CompatibilityFailure | Retain distinct StatisticsError.CompatibilityFailure semantic code |
| ValuationError | UnknownValuation | Retain distinct ValuationError.UnknownValuation semantic code |
| ValuationError | UnknownSubject | Retain distinct ValuationError.UnknownSubject semantic code |
| ValuationError | UnknownModel | Retain distinct ValuationError.UnknownModel semantic code |
| ValuationError | UnknownModelVersion | Retain distinct ValuationError.UnknownModelVersion semantic code |
| ValuationError | UnknownMeasurementBasis | Retain distinct ValuationError.UnknownMeasurementBasis semantic code |
| ValuationError | UnknownAssumptionSet | Retain distinct ValuationError.UnknownAssumptionSet semantic code |
| ValuationError | UnknownScenario | Retain distinct ValuationError.UnknownScenario semantic code |
| ValuationError | UnknownCurrency | Retain distinct ValuationError.UnknownCurrency semantic code |
| ValuationError | UnsupportedSubject | Retain distinct ValuationError.UnsupportedSubject semantic code |
| ValuationError | UnsupportedMeasurementBasis | Retain distinct ValuationError.UnsupportedMeasurementBasis semantic code |
| ValuationError | UnsupportedModel | Retain distinct ValuationError.UnsupportedModel semantic code |
| ValuationError | IncompatibleModel | Retain distinct ValuationError.IncompatibleModel semantic code |
| ValuationError | InvalidRequest | Retain distinct ValuationError.InvalidRequest semantic code |
| ValuationError | InvalidSubject | Retain distinct ValuationError.InvalidSubject semantic code |
| ValuationError | InvalidInput | Retain distinct ValuationError.InvalidInput semantic code |
| ValuationError | InvalidParameter | Retain distinct ValuationError.InvalidParameter semantic code |
| ValuationError | InvalidAssumption | Retain distinct ValuationError.InvalidAssumption semantic code |
| ValuationError | InvalidCashFlow | Retain distinct ValuationError.InvalidCashFlow semantic code |
| ValuationError | InvalidDiscountRate | Retain distinct ValuationError.InvalidDiscountRate semantic code |
| ValuationError | InvalidGrowthRate | Retain distinct ValuationError.InvalidGrowthRate semantic code |
| ValuationError | InvalidProbability | Retain distinct ValuationError.InvalidProbability semantic code |
| ValuationError | InvalidQuantity | Retain distinct ValuationError.InvalidQuantity semantic code |
| ValuationError | InvalidCurrency | Retain distinct ValuationError.InvalidCurrency semantic code |
| ValuationError | InvalidUnit | Retain distinct ValuationError.InvalidUnit semantic code |
| ValuationError | InvalidTimestamp | Retain distinct ValuationError.InvalidTimestamp semantic code |
| ValuationError | InvalidForecastHorizon | Retain distinct ValuationError.InvalidForecastHorizon semantic code |
| ValuationError | InvalidAdjustment | Retain distinct ValuationError.InvalidAdjustment semantic code |
| ValuationError | InvalidComparable | Retain distinct ValuationError.InvalidComparable semantic code |
| ValuationError | InvalidWeight | Retain distinct ValuationError.InvalidWeight semantic code |
| ValuationError | InvalidNumericalPolicy | Retain distinct ValuationError.InvalidNumericalPolicy semantic code |
| ValuationError | MissingInput | Retain distinct ValuationError.MissingInput semantic code |
| ValuationError | MissingMarketObservation | Retain distinct ValuationError.MissingMarketObservation semantic code |
| ValuationError | MissingContractualInformation | Retain distinct ValuationError.MissingContractualInformation semantic code |
| ValuationError | MissingFinancialInformation | Retain distinct ValuationError.MissingFinancialInformation semantic code |
| ValuationError | MissingAssumption | Retain distinct ValuationError.MissingAssumption semantic code |
| ValuationError | MissingEvidence | Retain distinct ValuationError.MissingEvidence semantic code |
| ValuationError | StaleMarketObservation | Retain distinct ValuationError.StaleMarketObservation semantic code |
| ValuationError | ConflictingInputs | Retain distinct ValuationError.ConflictingInputs semantic code |
| ValuationError | ConflictingAssumptions | Retain distinct ValuationError.ConflictingAssumptions semantic code |
| ValuationError | IncompatibleCashFlows | Retain distinct ValuationError.IncompatibleCashFlows semantic code |
| ValuationError | CurrencyMismatch | Retain distinct ValuationError.CurrencyMismatch semantic code |
| ValuationError | UnitMismatch | Retain distinct ValuationError.UnitMismatch semantic code |
| ValuationError | TemporalMismatch | Retain distinct ValuationError.TemporalMismatch semantic code |
| ValuationError | DivisionByZero | Retain distinct ValuationError.DivisionByZero semantic code |
| ValuationError | InvalidMathematicalDomain | Retain distinct ValuationError.InvalidMathematicalDomain semantic code |
| ValuationError | NumericalInstability | Retain distinct ValuationError.NumericalInstability semantic code |
| ValuationError | CalibrationFailure | Retain distinct ValuationError.CalibrationFailure semantic code |
| ValuationError | ConvergenceFailure | Retain distinct ValuationError.ConvergenceFailure semantic code |
| ValuationError | ApproximationToleranceExceeded | Retain distinct ValuationError.ApproximationToleranceExceeded semantic code |
| ValuationError | IndeterminateValuation | Retain distinct ValuationError.IndeterminateValuation semantic code |
| ValuationError | IncompleteValuation | Retain distinct ValuationError.IncompleteValuation semantic code |
| ValuationError | ResourceBudgetExceeded | Resource(BudgetExceeded) |
| ValuationError | ExecutionCancelled | Resource(Cancelled) |
| ValuationError | ModelNotApproved | Retain distinct ValuationError.ModelNotApproved semantic code |
| ValuationError | LicensingRestriction | Retain distinct ValuationError.LicensingRestriction semantic code |
| ValuationError | IntegrityFailure | Retain distinct ValuationError.IntegrityFailure semantic code |
| ValuationError | StorageFailure | Retain distinct ValuationError.StorageFailure semantic code |
| ValuationError | SnapshotUnavailable | Retain distinct ValuationError.SnapshotUnavailable semantic code |
| ValuationError | CompatibilityFailure | Retain distinct ValuationError.CompatibilityFailure semantic code |

Four families require further source qualification: CurrencyError and UnitError have grouped prose in B422, LocaleError has sixteen prose meanings, JurisdictionError has general obligations but no enumerated vocabulary in that extract. Do not fabricate exact variants. All remain open. Historical counts are not assumed to match extracted labels; verify any discrepancies against original evidence. Stable wire identifiers, payloads, visibility, compatibility and executable tests remain pending.


## B425 — Remaining specialist semantic coverage

Source-grounded proposed mappings; no enum or wire code admission. Standards source line 816, Jurisdiction line 213, Internationalisation line 839. Preserve namespace-qualified meaning unless a shared cause is explicit. Resource exhaustion in prose does not distinguish allocation failure from budget exhaustion; retain the actual typed cause.

| Authority | Source meaning | Proposed disposition |
|---|---|---|
| StandardsError | InvalidDesignation | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | InvalidAuthority | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | InvalidEdition | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | InvalidRequirement | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | InvalidDocumentStructure | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | InvalidReference | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | InvalidRelationship | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | InvalidAmendment | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | InvalidAdoption | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | InvalidProfile | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | InvalidApplicability | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | InvalidCapability | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | InvalidConformanceClaim | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | InvalidEffectivePeriod | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | DuplicateIdentity | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | NamespaceConflict | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | AmbiguousEdition | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | AmbiguousReference | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | UnresolvedReference | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | UnresolvedConflict | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | ConflictingRequirements | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | ConflictingAdoptions | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | UnsupportedRequirement | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | UnsupportedEdition | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | MissingApplicabilityContext | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | MissingVerificationEvidence | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | MissingReferenceData | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | StaleReferenceData | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | WithdrawnStandard | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | DraftStandard | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | LicensingRestriction | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | IntegrityFailure | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | SignatureVerificationFailure | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | UnsupportedSchema | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | RegistryUpdateRejected | Preserve distinct semantic meaning; payload and code pending |
| StandardsError | ResourceBudgetExceeded | Resource(BudgetExceeded) |
| StandardsError | CompatibilityFailure | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | UnknownJurisdiction | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | UnknownCountry | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | UnknownTerritory | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | UnknownAuthority | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | UnknownLegalSystem | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | UnknownRegime | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | UnknownTreaty | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | UnknownAdministrativeDivision | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | UnknownExternalCode | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | AmbiguousJurisdiction | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | AmbiguousCountryName | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | AmbiguousAuthority | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | AmbiguousTerritory | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | InvalidIdentifier | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | IdentityCollision | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | NamespaceConflict | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | InvalidDefinition | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | InvalidClassification | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | InvalidTerritorialScope | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | InvalidAuthorityScope | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | InvalidLegalSystemReference | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | InvalidRelationship | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | HierarchyCycle | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | InvalidTemporalPeriod | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | InvalidHistoricalReference | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | InvalidTreatyReference | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | InvalidRecognitionClaim | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | UnsupportedClassificationMapping | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | ConflictingJurisdictionClaims | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | InsufficientEvidence | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | MissingJurisdictionContext | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | UnsupportedSchema | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | UnsupportedExtension | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | DefinitionNotFound | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | SnapshotNotFound | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | UntrustedSource | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | IntegrityFailure | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | SignatureVerificationFailure | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | RegistryUpdateRejected | Preserve distinct semantic meaning; payload and code pending |
| JurisdictionError | ResourceBudgetExceeded | Resource(BudgetExceeded) |
| JurisdictionError | CompatibilityFailure | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | invalid language identifier | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | unsupported language | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | unsupported locale | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | invalid script | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | missing locale data | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | ambiguous number | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | ambiguous date | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | invalid grouping | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | unsupported numbering system | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | invalid message pattern | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | missing translation | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | incompatible dataset | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | malformed Unicode bytes | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | resource exhaustion | Resource(actual typed cause) |
| LocaleError | unsafe text representation | Preserve distinct semantic meaning; payload and code pending |
| LocaleError | unavailable historical version | Preserve distinct semantic meaning; payload and code pending |

### Grouped source coverage (not enumerated variants)

**CurrencyError — CURRENCY-DESIGN.md, line 896:** - Typed errors distinguish unknown/ambiguous/invalid identity, collisions, namespace conflict/authority, unknown/unsupported precision, invalid definition/period/lifecycle/denomination/redenomination, missing definition/snapshot, snapshot conflict, schema/manifest, integrity/signature, untrusted/incomplete source, rejected update, budget and compatibility. Missing, invalid, unsupported and temporary failures distinct.

**UnitError — UNITS-DESIGN.md, line 167:** - Original 41 errors cover identity, definition, dimension, kind, expression/prefix/exponent, conversion domain/context/factor/cycle/path, division by zero, exact representability, precision/rounding, uncertainty, packaging/cycles, snapshots, schemas/extensions, trust/integrity/signatures, updates, budgets and compatibility. Typed deterministic localizable errors; never silently zero.

Currency and Units grouped evidence must be preserved without inventing the original individual labels. Units reports 41 concepts but does not enumerate them here. Trust/signature/storage-related diagnostics describe supplied evidence or external failure; Common does not acquire those external responsibilities. Distinguish valid ambiguity and incomplete results from operational errors according to the controlling interface.


## B426 — Currency and Units operation-level error qualification

Evidence: retained CURRENCY-DESIGN.md, UNITS-DESIGN.md and REFERENCE-FOUNDATION-SIGNATURE-RECONCILIATION.md. The retained specialist designs summarize original error vocabularies rather than reproducing exhaustive enum declarations. The following is a proposed semantic mapping, not recovered original labels or approved Rust variants.

| Family | Representative operation | Error meanings to preserve | Negative acceptance obligation |
|---|---|---|---|
| CurrencyError | adapt_currency / resolve_currency | unknown, ambiguous, invalid identity; namespace authority; missing snapshot | Never substitute default currency; distinguish invalid query from absent definition. |
| CurrencyError | subdivision | unknown or unsupported precision; missing definition; snapshot conflict | No default two-place subdivision; exact rational subdivision remains distinct from decimal precision. |
| CurrencyError | convert | invalid definition or period; incompatible evidence; numerical failure | Reject mismatched currency pair or invalid quote; no unit-rate fallback. |
| CurrencyError | redenominate | invalid denomination or redenomination; lifecycle and period | Require applicable revision and exact ratio; preserve original denomination. |
| CurrencyError | quantize_currency | unsupported precision; numerical representability; compatibility | Explicit settlement policy; preserve residual and rounding evidence. |
| UnitError | resolve_unit | identity, definition, snapshot, schema and extension | Ambiguous symbol is not unknown identity; no default unit. |
| UnitError | multiply_dimensions | dimension, exponent, expression | Checked exponent arithmetic; distinguish overflow from incompatible semantic kind. |
| UnitError | convert_linear | factor, dimension, kind, exact representability | Zero factor refused; no implicit rounding or cross-kind conversion. |
| UnitError | convert_affine | domain, kind, factor, precision | Absolute and difference quantities distinguished; no offset on differences. |
| UnitError | convert_contextual | context, domain, path, uncertainty | Missing evidence differs from conflicting paths; no implicit density. |
| UnitError | allocate_quantity | division by zero, representability, rounding, uncertainty | Preserve quantity kind and exact sum; propagate numerical allocation failure without changing meaning. |

### Cross-cutting propagation and qualification

- Both families preserve typed ResourceError causes, including cancellation and budget exhaustion; neither converts resource refusal into unknown identity, missing evidence or invalid input. Numeric and allocation causes must remain distinguishable from specialist semantic failures. Exact enum layout, payloads, stable codes and conversion implementations remain pending.
- Currency registry update failures retain schema/manifest, integrity/signature, trust, incomplete source, rejected update and compatibility distinctions. Units registry failures retain schema/extension, trust/integrity/signature, rejected update and compatibility distinctions. No registry activation or trust authority is assigned to Common.
- For each representative operation, inject resource refusal before work and during traversal; no partial successful value or snapshot mutation. Test malformed input, absent reference, conflicting reference and applicable valid reference separately. Repeat with identical immutable snapshot and budget to qualify deterministic outcomes.
- Existing budgeted signatures are retained; unbudgeted subdivision and resolve_unit require B415/B416 cost qualification before exemption or amendment. No new dependency edge or file candidate is introduced.
- Eleven operation groups cover twelve representative declarations (adapt_currency and resolve_currency grouped). The original Currency label inventory and all 41 original Units error concepts still require exact source recovery; this batch does not claim exhaustive lexical coverage. No Rust execution or fresh repository inspection.

## B427 — Stable diagnostic identity and lossless conversion qualification

Proposed refinement of B136, B150 and B426; no original enum labels recovered. Codes below are candidate semantic keys, not allocated wire identifiers or Rust variants. FC-046–052 retain shared cause ownership; specialist owners retain contextual meaning. No new file or dependency edge.

| Candidate semantic key | Required typed context (internal, not public by default) | Conversion refusal / acceptance |
|---|---|---|
| reference.unknown | reference kind, namespace, snapshot identity | Never map ambiguity or malformed identity here |
| reference.ambiguous | reference kind, snapshot identity, bounded candidate evidence | Preserve ambiguity; never select first candidate |
| reference.invalid | validation cause, reference kind | Never map to absence |
| reference.snapshot_conflict | expected and observed revision identity | Preserve both revisions; no latest fallback |
| compatibility.unsupported | requested semantic edition, supported edition evidence | No silent downgrade |
| conversion.inexact | source/target representation, representability cause | Never imply rounding permission |
| conversion.incompatible | dimension or currency context, typed mismatch | Preserve specialist semantic kind; no unit-rate fallback |
| arithmetic.undefined | operation kind, typed mathematical cause | Distinguish division by zero from unresolved convergence |
| resource.budget_exceeded | original ResourceError and applicable budget dimension | Preserve cause through every wrapper; no retry |
| resource.cancelled | original cancellation cause | Never translate to exhaustion or successful partial output |
| resource.counter_overflow | original checked-counter cause | Never wrap counter or classify as invalid user input |
| representation.malformed | encoding edition, typed parse cause | No raw input in public diagnostic |

### Conversion contract

1. Within Common, retain the original typed cause and specialist operation context; an adapter may expose a shared classification but must not replace the original cause with it. No blanket From implementation until source and target inventories are verified.
2. A conversion advertised as lossless must preserve distinguishable variants and required payload fields on round trip. If the destination cannot represent the source, refuse conversion or retain the original typed error in an explicitly versioned envelope. Do not invent an existing envelope API.
3. Public redaction is intentionally lossy and must not be called a reversible conversion. Wire owns external representation; messages are localizable presentation only. Unknown external codes remain unknown, not success or a guessed known cause.
4. Stable identifiers require owner approval, uniqueness within the selected namespace, edition compatibility and a retired-code reservation rule. Do not derive identifiers from enum ordinal, debug text or translated message. No actual wire code assigned in this batch.
5. Payload collection must respect the existing WorkBudget; diagnostic construction cannot reset the budget or require unbounded candidate lists. Preserve the primary failure if secondary diagnostics cannot be collected. No new logging, persistence or trust authority.

### Qualification matrix (unexecuted)

| Case | Required result |
|---|---|
| Unknown vs ambiguous currency or unit | Distinct semantic identity survives internal conversion |
| Invalid identity vs missing snapshot | Distinct cause and recovery owner retained |
| Currency quantization vs incompatible unit kind | Specialist context survives shared conversion classification |
| Cancellation vs exhaustion vs counter overflow | Three distinct original resource causes retained |
| Unsupported edition vs malformed encoding | Compatibility and representation causes remain separate |
| Two source variants mapped to one destination | Reject lossless claim unless original distinction is retained |
| Unknown external code and newer edition | Explicit unsupported/unknown outcome, no guessed mapping |
| Sensitive reference or amount in internal payload | Public projection omits sensitive values; internal cause remains intact |
| Exhausted diagnostic budget | Primary failure retained, secondary detail may be unavailable |
| Renamed Rust variant or localized message | Approved stable code unchanged |

All twelve candidate keys require exact source payload recovery and owner ratification. Ten acceptance cases remain unexecuted. Existing 612 historical mappings and B426 operation groups remain intact; no additional historical label count claimed. No freeze or implementation gate closure.


## B428 — Overlapping error authority dispositions

Archive evidence: COMMON-DESIGN.md FC-001–023, FC-024–041, FC-046–052; B136 provider inventory; B421–427; SHARED-ERROR-RESOURCE-CONTRACT-DECISIONS.md; CALENDAR-DESIGN.md representative signatures. These are proposed compatibility dispositions, not verified Rust declarations. Retain all existing paths and signatures pending ratification.

| ID | Overlap and evidence | Proposed single cause owner and boundary disposition | Negative acceptance |
|---|---|---|---|
| EA-01 | ArithmeticError FC-046 vs NumericError FC-001–023 | Arithmetic owns mathematical causes; NumericError owns operation context and wraps arithmetic causes. Do not duplicate mathematical classification. | Zero denominator remains distinct from solver nonconvergence and resource refusal. |
| EA-02 | FC-046 BudgetExceeded vs FC-050 ResourceError | ResourceError owns exhaustion; historical arithmetic variant is compatibility-only candidate, not a second producer. Retain legacy mapping only after payload inventory. | Cancellation cannot become BudgetExceeded; old callers retain documented behavior. |
| EA-03 | FC-046 Unrepresentable vs FC-048 Unrepresentable | Conversion owns target representability; arithmetic owns undefined mathematical operations. A valid rational not expressible at a requested decimal scale is conversion failure, not undefined arithmetic. | 1/3 is valid rational; exact decimal conversion refuses without implicit rounding. |
| EA-04 | FC-048 InvalidSource vs FC-049 RepresentationError | Representation owns malformed encoding; conversion owns transformation of validated values. Wrap representation cause if conversion includes decoding. | Malformed decimal text differs from valid value outside target range. |
| EA-05 | FC-048 Inexact vs numeric quantization FC-016 | Conversion owns exactness refusal; explicit quantization returns residual evidence when policy permits. | Successful authorized rounding is not an error; exact-only conversion never silently rounds. |
| EA-06 | CalendarError FC-179–192 vs TemporalError FC-051 | Temporal owns primitive time validity and clock causes; Calendar owns edition-dependent date and business-day semantics. | Invalid primitive timestamp differs from missing calendar edition. |
| EA-07 | Calendar resolve_local vs temporal ambiguity | Preserve LocalResolution as declared result; valid fold/gap evidence must not automatically become an error. Exact outcome variants require recovery. | Ambiguous local time cannot silently choose an instant; valid ambiguity remains representable. |
| EA-08 | MoneyError FC-024–041 vs NumericError | Existing MoneyError remains public compatibility authority; numerical causes are nested or mapped through verified adapter, never replaced by guessed variants. Monetary currency mismatch remains monetary context. | Different currencies cannot be added; numerical overflow remains distinct from mismatch. |
| EA-09 | Specialist identity failures vs FC-052 ValidationError | Shared validation owns generic structural causes; specialist owns namespace, snapshot and domain interpretation. | Unknown currency differs from malformed identity and ambiguous unit symbol. |
| EA-10 | Specialist budget failures vs FC-050 | One ResourceError cause across wrappers; retain specialist operation context and original cancellation/exhaustion/overflow distinction. | No resource refusal becomes missing reference or successful partial output. |

### Admission and compatibility checks (unexecuted)

For each disposition recover actual provider and consumer enum definitions, payload types, public exports, exhaustive matches, conversion implementations and serialized forms. Record source commit and exact locations. Check old-to-new and new-to-old mapping separately; refuse any claimed lossless conversion that merges distinguishable payloads. Test legacy callers and unknown external codes; preserve existing MoneyError until migration approval. Check Cargo dependency direction: shared causes must not import specialist wrappers. Do not add blanket From conversions, new paths, wire identifiers or duplicate taxonomies. FC-046 legacy variant withdrawal requires explicit approval and consumer migration evidence. No source-level removal authorized.

Ten overlap dispositions are proposed; none closes a source qualification or freeze gate. Historical 612 mappings remain unchanged. Original Currency/Units labels and exact MoneyError variants remain open.


## B429 — Error interface contradiction register

Archive evidence: B428 EA-01–10; B150 shared error decisions; Rust public interface FC-144–156; module visibility B138. These are proposed resolutions of design tensions, not verified source contradictions. No new types, paths or edges admitted.

| ID | Design tension | Proposed resolution | Required source and acceptance evidence |
|---|---|---|---|
| IC-01 | FC-046 legacy BudgetExceeded versus FC-050 sole resource authority | Keep legacy variant until migration; new producers preserve typed resource cause. | Enumerate constructors and matches; compile legacy consumers; distinguish cancellation and exhaustion. |
| IC-02 | FC-046 Unrepresentable versus FC-048 target conversion | Preserve old variant at compatibility boundary; classify new exact conversion refusal at FC-048. | Recover payloads and conversions; exact rational 1/3 remains valid before conversion. |
| IC-03 | FC-052 generic ambiguity versus specialist resolution outcomes | Structural ambiguity is not automatically a failed specialist lookup; follow declared result type. | Recover resolve_currency, resolve_unit and resolve_local return types; test unknown, ambiguous and invalid separately. |
| IC-04 | FC-153 MoneyError compatibility versus shared numerical causes | Keep root MoneyError type identity; no replacement alias until exact identity and payload compatibility proven. | Compile existing root and legacy module imports; test exhaustive matches and checked arithmetic. |
| IC-05 | FC-120 selective exports versus public signatures exposing shared causes | Export only the canonical owning type through qualified facade; private implementation modules remain private. | External consumer compile test for every exposed error type; private path compile-fail test. |
| IC-06 | FC-145/149 legacy currency and FX adapters versus specialist error dependency direction | Qualify actual package graph before delegation; shared cause modules cannot import specialist wrappers. | Inspect manifests and feature-resolved graph; reject cycles; preserve legacy signatures until approved migration. |
| IC-07 | FC-147 date adapter versus CalendarError and TemporalError | Keep adapter contract until calendar outcome and primitive failure mapping are proven separately. | Recover actual return types; test invalid timestamp, missing edition, fold and gap. |
| IC-08 | B150 resource precedence versus B427 diagnostic budget exhaustion | Primary operation failure survives secondary diagnostic refusal; no fresh budget or unbounded payload. | Inject exhaustion during error construction; verify original cause and no partial success. |
| IC-09 | B427 stable codes versus legacy serialized error forms | Separate internal type identity from external code; retain historical representation until versioned migration approved. | Recover serialization and decoding implementations; test unknown codes and historical fixtures. |
| IC-10 | EA-04 conversion wrapping versus blanket From implementations | Admit only verified directed conversions; no blanket conversion that merges distinct causes or conflicts with coherence. | Inventory From/TryFrom and question-mark call sites; compile all supported features and round-trip typed payloads. |

### Admission protocol
For each IC row record provider path, pinned commit, declaration, consumer call sites, public export, feature configuration, conversion direction, payload preservation and executable test evidence. Missing evidence leaves the row open. Do not count these ten rows as closed G3 routes or new historical error mappings. No source recovery or Rust execution in this batch.


## B430 — Pinned source qualification of IC-01–10

Source evidence baseline: Vimbai main commit `19cc93c59c6255c462c6d475ecda1d590524d1c0`. The Repository Manager's complete inventory of `rust/crates/common/src/` at this commit contains 13 files: clock, currencies, dates, document_money, fx, hash, ids, iso_currencies, ledger, lib, money, normal and numbers (all .rs). All 13 and the Common Cargo manifest were retrieved at that commit. Selected consumers and manifests were retrieved; this is not a complete consumer inventory or a feature-resolved build. No source changes or Rust tests.

### Exact observed source contracts

| Source path relative to rust/crates/ | Blob SHA | Observed declaration / semantics |
|---|---|---|
| common/src/money.rs:23–47, 90–139, 370–399 | 26ce98e6c0dde373f2e631422e5a35ef0e399f94 | `pub struct MoneyError(pub String)`; derives Debug, Clone, PartialEq, Eq; Display and Error implemented. Not an enum. `pub enum PlainDecimalError { Invalid, DigitBudget }`; `measure_plain_decimal(text: &str, digit_budget: NonZeroUsize) -> Result<usize, PlainDecimalError>`. `Money::parse(&str) -> Result<Self, MoneyError>`; `Money::from_json(&Value) -> Result<Self, String>`; FromStr::Err is MoneyError. Money serde serializes a decimal string; deserializes strings or numbers; error mapping is serde custom text, not a stable error-code schema. |
| common/src/lib.rs:4–18 | 73ad8040a697df04af553b24bb660f5b624d1a4a | Public money module and `pub use money::{Money, MoneyError};`; root and module paths refer to the same existing type. PlainDecimalError is public in the money module, not root re-exported. |
| common/src/currencies.rs:21–70 | 13388348dddf5744e8a45cab3c223aea784210bc | `currency(&str) -> Result<&'static IsoCurrency, String>`; empty and unknown codes produce text refusals. `decimal_places(&str) -> i64` defaults unknown codes to 2; `written(&str,&Money)->String`; `converted(&str,&str,&Money,&Money)->Result<Money,String>` validates both identities and positive rate, returns same-currency amount unchanged or rounds to target minor units. |
| common/src/fx.rs:300–326 | dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18 | `RateTable::in_force(&self,from:&str,to:&str,day:&str)->Result<&Rate,String>`; malformed day and missing applicable rate use textual refusals; `latest` returns Option. Do not mistake a legacy row lookup for a signed market-data authority. |
| common/src/dates.rs:15–51,146–163 | c6a2e8b74659c24ef1981631cfe21b09d854d615 | `month_of(&str)->Option<String>`, `day_of(&str)->Option<i64>`, `days_between(&str,&str)->Option<i64>`, `instant_of(&str)->Option<f64>`. Day parser checks month 1–12 and day 1–31, not complete month-day validity; instant parser uses numeric float and defaulted component parsing. No typed local-time ambiguity result. |
| common/Cargo.toml | e18af7884027933ae32f74721af173324037c3f8 | Package vimbai_common; direct dependencies serde, serde_json, bigdecimal through workspace. No local feature section; workspace feature resolution and full consumer graph not compiled. |

The complete source-directory inventory does not contain the proposed canonical ArithmeticError, NumericError, ConversionError, RepresentationError, ResourceError, TemporalError, ValidationError or specialist assemblies as owning modules. This is evidence against treating proposed declarations as current Common implementations, not a repository-wide absence proof. In particular Money::over returns Self, zero for zero denominator and a 34-scale rounded result otherwise (money.rs:238–245), not a typed exact-division result; retain migration risk as a proposal and do not silently alter its existing behavior.

### Selected actual consumers and conversion boundaries

| Source and pinned blob | Observed consumer contract | Compatibility obligation |
|---|---|---|
| domains/security/src/resource_security/decimal_cost.rs:5–15; 4c82abded202eaeb48a4c0f4cf775943ab59469b | `require_operand(&str,NonZeroUsize)->Result<usize,StoreError>` matches both PlainDecimalError variants exhaustively and maps each to a distinct refused message. | Preserve exhaustive match and distinction; a new variant implies migration review. StoreError is external, not shared Common error authority. |
| platform/access-control/abac/src/exact.rs:138–152; 5b049ac5ba983003c6db036d4b33f4c577451226 | `parse_plain_decimal(self,&str)->Option<Money>` deliberately collapses measurement and parse failures through .ok(); integer JSON only; float JSON rejected in decimal path. | Existing projection is lossy, not reversible. A typed internal migration must not change the external decision contract or admit float inputs. |
| domains/security/tests/resource_exhaustion.rs:38–49; 2ec79278bb5f2be39882f3ff163bbf7fffbeef56 | Existing test source references exact Invalid and DigitBudget variants and exact scale; not executed here. | Preserve both behaviors without claiming tests pass on this inspection. |
| domains/banking/src/currency.rs:399–425; 9c3b784e961a967346b109a45e2ecfe3f73e5d53 | `rate_as_at(...)->Result<Money,StoreError>` builds scoped RateTable; in_force text error maps through refused; 705–706 Money::parse maps Display to StoreError::Invalid. | Preserve current scope and refusal behavior; text is not a stable diagnostic identity or lossless typed mapping. |
| domains/accounting/src/accruals.rs:288–295; 7ab40d83ff61a2f4c4705271742092f341391c69 | Reversal date validates day_of followed by date_of round trip and refuses a mismatch. | Do not replace with looser parser; exact calendar type migration requires negative case parity. |
| domains/accounting/src/periods.rs:39–62; 2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3 | period_of/last_day_of return Option<String>, last day accounts for leap years. | Maintain existing public Option boundary until approved typed result contract. |

Security Cargo.toml blob a86d8cb71ae35128d0452d4dc18363b3faf8df6e lines 10–15, ABAC Cargo.toml blob 24eac2dd1192c857e01f72afb9086dae96e82880 line 12, Banking Cargo.toml blob 80b62d7b5810f56250c17eddc4adfa89de032817 line 10 each reference vimbai_common via local path. These are selected manifest edges only, not a feature-resolved graph.

### IC row source qualification dispositions (all open)

- IC-01: No legacy FC-046 ArithmeticError producer located in Common source inventory. PlainDecimalError::DigitBudget is a separate observed existing refusal. No variant retirement authorized; preserve Security's exhaustive mapping and ABAC's explicit projection.
- IC-02: Existing Money::over zero guard and rounded division do not establish exact-conversion error taxonomy. Rational and representability proposal remains unimplemented; require explicit checked contract and compatibility analysis.
- IC-03: Existing currency lookup Result reference/String; date Option; no identified resolve_unit or resolve_local owner in current source. Cannot infer specialist ambiguity payloads. Keep unknown/malformed evidence and future typed resolution distinct.
- IC-04: MoneyError is a public tuple struct with public String payload, not enum; FromStr::Err and root re-export preserve identity. Existing text can include raw input. Redaction and richer diagnostic migration require separate compatibility and privacy approval; no guessed enum variants.
- IC-05: Public exports are observed as above; proposed selective facade and private paths not installed. Qualify root/module type equality and external compile-fail boundaries later; do not restrict the existing public module silently.
- IC-06: Legacy currencies and RateTable return String; Banking maps to StoreError; three manifest edges point toward Common. Unknown subdivision fallback and rounded conversion are observed legacy behavior, not accepted future authority. Full graph/feature proof pending.
- IC-07: Current date parsing is Option and instant is float-based; Accounting explicitly round-trips reversal dates. Proposed TemporalError/CalendarError and local fold/gap results do not exist in inspected Common src. Preserve checked consumer semantics; qualify stricter time contracts independently.
- IC-08: PlainDecimalError observes digit budget only; no evidence of Common WorkBudget or typed cancellation/exhaustion accounting implementation in current src. ABAC drops cause and Security preserves textual refusal distinction. Do not claim primary-error preservation or budget propagation verified.
- IC-09: Money serde encodes amounts, not an error wire-code format. MoneyError Display and legacy String mappings are observable textual behavior, not allocated diagnostic identities. Recover all actual external schemas and consumers before stable code migration.
- IC-10: Money FromStr is exact observed conversion boundary. The shown consumers use explicit map_err/.ok() rather than a proven lossless From; no exhaustive repository-wide conversion inventory or compiled coherence proof. Preserve original distinctions where possible; document lossy adaptors explicitly.

Next: inventory the remaining exact consumer call sites, including full manifest/feature graph and existing error serialization/external projections, and qualify negative acceptance cases as design evidence. Use repository-source facts rather than historical proposed enum inventories. Preserve all proposed gates and original archive evidence; no admission or freeze promotion.
