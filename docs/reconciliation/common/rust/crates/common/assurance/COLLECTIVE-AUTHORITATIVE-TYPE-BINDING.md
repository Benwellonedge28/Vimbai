# Batch 135 — Collective type binding inventory

Archive-based lexical extraction, not a Rust parser. Uppercase tokens include enum variants and associated names; every candidate requires semantic review. Existing Money and MoneyError exports are inherited evidence, not freshly fetched. No new IDs or edges admitted.

## Candidate type inventory

| Token | Proposed provider or disposition | References |
|---|---|---|
| `Accumulator` | Unbound: verify definition, owner and whether token is a type or variant | FC-070, FC-072 |
| `ActuarialError` | Unbound: verify definition, owner and whether token is a type or variant | FC-346, FC-348, FC-350, FC-352, FC-355, FC-358, FC-359, FC-362 |
| `ActuarialResult` | Unbound: verify definition, owner and whether token is a type or variant | FC-359 |
| `AdjustmentRule` | Unbound: verify definition, owner and whether token is a type or variant | FC-179 |
| `AdoptionClaim` | Unbound: verify definition, owner and whether token is a type or variant | FC-223 |
| `AffineRule` | Unbound: verify definition, owner and whether token is a type or variant | FC-168 |
| `AlgorithmId` | Unbound: verify definition, owner and whether token is a type or variant | FC-084 |
| `AllocationError` | Unbound: verify definition, owner and whether token is a type or variant | FC-035, FC-036, FC-037, FC-038 |
| `AllocationFailed` | Unbound: verify definition, owner and whether token is a type or variant | FC-050 |
| `AllocationPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-035, FC-036, FC-177 |
| `AllocationResult` | Unbound: verify definition, owner and whether token is a type or variant | FC-035, FC-036, FC-038 |
| `Ambiguous` | Unbound: verify definition, owner and whether token is a type or variant | FC-051 |
| `AmortisationSchedule` | Unbound: verify definition, owner and whether token is a type or variant | FC-318 |
| `AmountPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-039 |
| `AnnuityTerms` | Unbound: verify definition, owner and whether token is a type or variant | FC-346 |
| `ApplicabilityCandidates` | Unbound: verify definition, owner and whether token is a type or variant | FC-193 |
| `ApplicabilityContext` | Unbound: verify definition, owner and whether token is a type or variant | FC-193, FC-223, FC-230 |
| `ArithmeticError` | Unbound: verify definition, owner and whether token is a type or variant | FC-046, FC-069, FC-070, FC-071, FC-072 |
| `AssumptionChangeSet` | Unbound: verify definition, owner and whether token is a type or variant | FC-352 |
| `AssumptionEdition` | Unbound: verify definition, owner and whether token is a type or variant | FC-348, FC-352, FC-358 |
| `AssumptionEditionId` | Unbound: verify definition, owner and whether token is a type or variant | FC-348 |
| `AssumptionSnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-348 |
| `AssuranceEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-359 |
| `AssuranceRequirements` | Unbound: verify definition, owner and whether token is a type or variant | FC-359 |
| `AuthorityId` | Unbound: verify definition, owner and whether token is a type or variant | FC-199 |
| `AuthorityIdentity` | Unbound: verify definition, owner and whether token is a type or variant | FC-199 |
| `AuthorityInstrument` | Unbound: verify definition, owner and whether token is a type or variant | FC-195 |
| `BasisEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-266 |
| `BigInt` | FC-006 candidate; representation not yet approved | FC-001, FC-006, FC-007, FC-008, FC-093 |
| `Bound` | Unbound: verify definition, owner and whether token is a type or variant | FC-064 |
| `Bounded` | FC-018 candidate; reconcile with Enclosure | FC-310, FC-311, FC-314, FC-317, FC-324, FC-327, FC-330, FC-331, FC-341, FC-346, `src/numeric/differentiation/scalar.rs`, `src/numeric/optimisation/objective.rs` |
| `BoundedMatrix` | FC-018 + proposed matrix composition | `src/numeric/differentiation/hessian.rs`, `src/numeric/differentiation/jacobian.rs`, `src/numeric/linear_algebra/matrix.rs` |
| `BoundedVector` | FC-018 + proposed matrix/vector composition | `src/numeric/differentiation/gradient.rs` |
| `Bounds` | Unbound: verify definition, owner and whether token is a type or variant | FC-064, FC-101 |
| `BudgetExceeded` | Unbound: verify definition, owner and whether token is a type or variant | FC-046, FC-050 |
| `CalendarEdition` | Unbound: verify definition, owner and whether token is a type or variant | FC-179, FC-180, FC-183, FC-184, FC-279, FC-290, FC-318 |
| `CalendarError` | Unbound: verify definition, owner and whether token is a type or variant | FC-179, FC-180, FC-183, FC-184, FC-186, FC-188, FC-192 |
| `CalendarId` | Unbound: verify definition, owner and whether token is a type or variant | FC-180 |
| `CalendarSnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-180 |
| `Cancelled` | Unbound: verify definition, owner and whether token is a type or variant | FC-050 |
| `CapabilityId` | Unbound: verify definition, owner and whether token is a type or variant | FC-045 |
| `CapabilitySet` | Unbound: verify definition, owner and whether token is a type or variant | FC-045 |
| `CausalGraph` | Unbound: verify definition, owner and whether token is a type or variant | FC-303 |
| `CivilDate` | Unbound: verify definition, owner and whether token is a type or variant | FC-075, FC-179, FC-183, FC-184, FC-188, FC-243, FC-311 |
| `ClaimSelection` | Unbound: verify definition, owner and whether token is a type or variant | FC-206 |
| `ClassificationError` | Unbound: verify definition, owner and whether token is a type or variant | FC-209, FC-210, FC-213, FC-215, FC-216, FC-218, FC-221 |
| `ClassificationEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-280 |
| `Clock` | Unbound: verify definition, owner and whether token is a type or variant | FC-081, FC-144 |
| `CollectiveTerms` | Unbound: verify definition, owner and whether token is a type or variant | FC-288 |
| `CommodityDefinition` | Unbound: verify definition, owner and whether token is a type or variant | FC-260 |
| `CommodityError` | Unbound: verify definition, owner and whether token is a type or variant | FC-254, FC-256, FC-257, FC-260, FC-263, FC-264, FC-266 |
| `CommodityId` | Unbound: verify definition, owner and whether token is a type or variant | FC-257, FC-260 |
| `CommodityMapping` | Unbound: verify definition, owner and whether token is a type or variant | FC-257 |
| `CommoditySnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-254, FC-256, FC-257, FC-260, FC-263 |
| `Common` | Unbound: verify definition, owner and whether token is a type or variant | FC-156 |
| `ComparableInputs` | Unbound: verify definition, owner and whether token is a type or variant | FC-383 |
| `CompatibilityError` | Unbound: verify definition, owner and whether token is a type or variant | FC-042, FC-043, FC-045, FC-047, FC-059, FC-066, FC-084, FC-089 |
| `CompatibilityEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-239 |
| `ConceptId` | Unbound: verify definition, owner and whether token is a type or variant | FC-209, FC-210, FC-215, FC-216, FC-218 |
| `Condition` | Unbound: verify definition, owner and whether token is a type or variant | FC-276 |
| `ConditionEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-289 |
| `ConfidenceInterval` | Unbound: verify definition, owner and whether token is a type or variant | FC-344 |
| `Conflict` | Unbound: verify definition, owner and whether token is a type or variant | FC-052 |
| `ConsiderationTerm` | Unbound: verify definition, owner and whether token is a type or variant | FC-275 |
| `Constraint` | Unbound: verify definition, owner and whether token is a type or variant | `src/numeric/optimisation/constraints.rs` |
| `ContingentTerms` | Unbound: verify definition, owner and whether token is a type or variant | FC-289, FC-350 |
| `ContinuousDistribution` | Unbound: verify definition, owner and whether token is a type or variant | FC-330 |
| `ContractError` | Unbound: verify definition, owner and whether token is a type or variant | FC-268, FC-271, FC-273, FC-275, FC-276, FC-278, FC-279 |
| `ContractEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-271 |
| `ContractRevision` | Unbound: verify definition, owner and whether token is a type or variant | FC-268, FC-271, FC-273 |
| `ContractRevisionId` | Unbound: verify definition, owner and whether token is a type or variant | FC-273 |
| `ContractSnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-268, FC-273 |
| `ContractTerms` | Unbound: verify definition, owner and whether token is a type or variant | FC-275, FC-276, FC-278, FC-279 |
| `ContractualCashFlow` | Unbound: verify definition, owner and whether token is a type or variant | FC-287, FC-290 |
| `ConversionError` | Unbound: verify definition, owner and whether token is a type or variant | FC-048, FC-105, FC-106 |
| `ConversionEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-169 |
| `CostInputs` | Unbound: verify definition, owner and whether token is a type or variant | FC-381 |
| `CrosswalkSnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-218 |
| `CurrencyAmount` | Unbound: verify definition, owner and whether token is a type or variant | FC-025, FC-027, FC-028, FC-029, FC-160, FC-161, FC-162, FC-241 |
| `CurrencyError` | Unbound: verify definition, owner and whether token is a type or variant | FC-157, FC-160, FC-161, FC-162, FC-164, FC-166 |
| `CurrencyId` | Unbound: verify definition, owner and whether token is a type or variant | FC-025, FC-040, FC-157, FC-164, FC-166 |
| `CurrencyMismatch` | Unbound: verify definition, owner and whether token is a type or variant | FC-047 |
| `CurrencySnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-157, FC-164, FC-166 |
| `CurveObservations` | Unbound: verify definition, owner and whether token is a type or variant | FC-364 |
| `CurveQuery` | Unbound: verify definition, owner and whether token is a type or variant | FC-364 |
| `DateInterval` | Unbound: verify definition, owner and whether token is a type or variant | FC-186, FC-188, FC-324 |
| `DateParts` | Unbound: verify definition, owner and whether token is a type or variant | FC-183 |
| `DatedCashFlow` | Unbound: verify definition, owner and whether token is a type or variant | FC-310, FC-322 |
| `DayCountConvention` | Unbound: verify definition, owner and whether token is a type or variant | FC-186 |
| `DebtTerms` | Unbound: verify definition, owner and whether token is a type or variant | FC-290 |
| `Decimal` | FC-001 | FC-001, FC-002, FC-003, FC-004, FC-005, FC-016, FC-017, FC-018, FC-021, FC-023, FC-030, FC-033, FC-092, FC-099, FC-247, FC-249, FC-311, FC-314, FC-324, FC-327, FC-329, FC-330, FC-334, FC-341, `src/numeric/differentiation/gradient.rs`, `src/numeric/differentiation/hessian.rs`, `src/numeric/differentiation/jacobian.rs`, `src/numeric/differentiation/scalar.rs`, `src/numeric/linear_algebra/solve.rs`, `src/numeric/optimisation/constraints.rs`, `src/numeric/optimisation/objective.rs` |
| `Decomposition` | Unbound: verify definition, owner and whether token is a type or variant | `src/numeric/linear_algebra/decomposition.rs` |
| `DecompositionMethod` | Unbound: verify definition, owner and whether token is a type or variant | `src/numeric/linear_algebra/decomposition.rs` |
| `DeliveryReference` | Unbound: verify definition, owner and whether token is a type or variant | FC-254 |
| `DeliveryReferenceId` | Unbound: verify definition, owner and whether token is a type or variant | FC-254 |
| `DerivativeTerms` | Unbound: verify definition, owner and whether token is a type or variant | FC-291, FC-396 |
| `DesignMatrix` | Unbound: verify definition, owner and whether token is a type or variant | FC-334 |
| `Digest` | Unbound: verify definition, owner and whether token is a type or variant | FC-085, FC-086, FC-087, FC-088, FC-089 |
| `DigestAlgorithm` | Unbound: verify definition, owner and whether token is a type or variant | FC-084, FC-085 |
| `DigestStream` | Unbound: verify definition, owner and whether token is a type or variant | FC-088 |
| `Dimension` | Unbound: verify definition, owner and whether token is a type or variant | FC-172 |
| `DiscountCurve` | Unbound: verify definition, owner and whether token is a type or variant | FC-310, FC-311, FC-346 |
| `DiscreteDistribution` | Unbound: verify definition, owner and whether token is a type or variant | FC-331 |
| `Distribution` | Unbound: verify definition, owner and whether token is a type or variant | FC-343 |
| `DivisionEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-031 |
| `DivisionPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-031 |
| `Duration` | Unbound: verify definition, owner and whether token is a type or variant | FC-077 |
| `EconomicOccurrence` | Unbound: verify definition, owner and whether token is a type or variant | FC-295, FC-297, FC-301 |
| `EffectReference` | Unbound: verify definition, owner and whether token is a type or variant | FC-295 |
| `EligibilityEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-373 |
| `Enclosure` | FC-018 candidate | FC-018, FC-021, FC-023 |
| `EncodingEdition` | Unbound: verify definition, owner and whether token is a type or variant | FC-005, FC-055, FC-090, FC-092, FC-093, FC-094, FC-095, FC-366 |
| `EquityRights` | Unbound: verify definition, owner and whether token is a type or variant | FC-292 |
| `EquityTerms` | Unbound: verify definition, owner and whether token is a type or variant | FC-292 |
| `Estimate` | Unbound: verify definition, owner and whether token is a type or variant | FC-344 |
| `EventError` | Unbound: verify definition, owner and whether token is a type or variant | FC-295, FC-297, FC-299, FC-301, FC-303, FC-305, FC-308 |
| `EventKind` | Unbound: verify definition, owner and whether token is a type or variant | FC-305 |
| `EventKindId` | Unbound: verify definition, owner and whether token is a type or variant | FC-305 |
| `EventTaxonomy` | Unbound: verify definition, owner and whether token is a type or variant | FC-305 |
| `EvidenceAssessment` | Unbound: verify definition, owner and whether token is a type or variant | FC-271, FC-297 |
| `ExactQuota` | Unbound: verify definition, owner and whether token is a type or variant | FC-037 |
| `Exactness` | FC-012 | FC-012 |
| `Exhausted` | Unbound: verify definition, owner and whether token is a type or variant | FC-063 |
| `ExpectedCashFlows` | Unbound: verify definition, owner and whether token is a type or variant | FC-350 |
| `F` | Unbound: verify definition, owner and whether token is a type or variant | FC-022 |
| `FC` | Unbound: verify definition, owner and whether token is a type or variant | FC-109, FC-144 |
| `Feasibility` | Unbound: verify definition, owner and whether token is a type or variant | `src/numeric/optimisation/constraints.rs` |
| `FinancialMathContext` | Unbound: verify definition, owner and whether token is a type or variant | FC-310, FC-318 |
| `FinancialMathError` | Unbound: verify definition, owner and whether token is a type or variant | FC-310, FC-311, FC-314, FC-317, FC-318, FC-320, FC-322, FC-324 |
| `FinancialModel` | Unbound: verify definition, owner and whether token is a type or variant | FC-320 |
| `Finite` | Unbound: verify definition, owner and whether token is a type or variant | FC-019 |
| `ForecastHorizon` | Unbound: verify definition, owner and whether token is a type or variant | FC-336 |
| `ForecastModel` | Unbound: verify definition, owner and whether token is a type or variant | FC-336 |
| `ForecastResult` | Unbound: verify definition, owner and whether token is a type or variant | FC-336 |
| `FxQuote` | Unbound: verify definition, owner and whether token is a type or variant | FC-367 |
| `GradeId` | Unbound: verify definition, owner and whether token is a type or variant | FC-256 |
| `GradeSpecification` | Unbound: verify definition, owner and whether token is a type or variant | FC-256, FC-264 |
| `HierarchyEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-389 |
| `HierarchyPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-389 |
| `HierarchySnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-210 |
| `Identifier` | Unbound: verify definition, owner and whether token is a type or variant | FC-053, FC-055, FC-056, FC-057, FC-071, FC-107 |
| `IdentifierPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-056 |
| `IdentifierSource` | Unbound: verify definition, owner and whether token is a type or variant | FC-057 |
| `IncomeInputs` | Unbound: verify definition, owner and whether token is a type or variant | FC-382 |
| `IncompatibleEdition` | Unbound: verify definition, owner and whether token is a type or variant | FC-047 |
| `Inexact` | Unbound: verify definition, owner and whether token is a type or variant | FC-048 |
| `InputPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-387 |
| `Instant` | Unbound: verify definition, owner and whether token is a type or variant | FC-076, FC-079, FC-080, FC-081, FC-082, FC-083, FC-110 |
| `InstrumentDefinition` | Unbound: verify definition, owner and whether token is a type or variant | FC-280, FC-285 |
| `InstrumentError` | Unbound: verify definition, owner and whether token is a type or variant | FC-280, FC-283, FC-285, FC-287, FC-288, FC-289, FC-290, FC-291, FC-292 |
| `InstrumentId` | Unbound: verify definition, owner and whether token is a type or variant | FC-195, FC-285 |
| `InstrumentRevision` | Unbound: verify definition, owner and whether token is a type or variant | FC-283 |
| `InstrumentRevisionId` | Unbound: verify definition, owner and whether token is a type or variant | FC-283 |
| `InstrumentSnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-283, FC-285 |
| `InstrumentTerms` | Unbound: verify definition, owner and whether token is a type or variant | FC-287 |
| `Integer` | Unbound: verify definition, owner and whether token is a type or variant | FC-331 |
| `InterpolationPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-021, FC-311 |
| `Interval` | Unbound: verify definition, owner and whether token is a type or variant | FC-022, FC-065 |
| `IntervalMethod` | Unbound: verify definition, owner and whether token is a type or variant | FC-344 |
| `InvalidDate` | Unbound: verify definition, owner and whether token is a type or variant | FC-051 |
| `InvalidOffset` | Unbound: verify definition, owner and whether token is a type or variant | FC-051 |
| `InvalidSource` | Unbound: verify definition, owner and whether token is a type or variant | FC-048 |
| `InvariantEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-044 |
| `IssuerId` | Unbound: verify definition, owner and whether token is a type or variant | FC-227 |
| `IssuerReference` | Unbound: verify definition, owner and whether token is a type or variant | FC-227 |
| `Item` | Unbound: verify definition, owner and whether token is a type or variant | FC-069 |
| `Iterator` | Unbound: verify definition, owner and whether token is a type or variant | FC-069 |
| `JurisdictionError` | Unbound: verify definition, owner and whether token is a type or variant | FC-193, FC-195, FC-197, FC-199, FC-203, FC-205, FC-206 |
| `JurisdictionSnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-193, FC-195, FC-197, FC-199, FC-203, FC-205, FC-206 |
| `Keep` | Unbound: verify definition, owner and whether token is a type or variant | FC-156 |
| `KeyedAccumulator` | Unbound: verify definition, owner and whether token is a type or variant | FC-071 |
| `LabelEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-216 |
| `LifeTable` | Unbound: verify definition, owner and whether token is a type or variant | FC-355 |
| `LifeTablePolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-355 |
| `LinearRule` | Unbound: verify definition, owner and whether token is a type or variant | FC-170 |
| `LinearSolution` | Unbound: verify definition, owner and whether token is a type or variant | `src/numeric/linear_algebra/solve.rs` |
| `LoanTerms` | Unbound: verify definition, owner and whether token is a type or variant | FC-318 |
| `LocalDateTime` | Unbound: verify definition, owner and whether token is a type or variant | FC-192 |
| `LocalId` | Unbound: verify definition, owner and whether token is a type or variant | FC-053 |
| `LocalResolution` | Unbound: verify definition, owner and whether token is a type or variant | FC-192 |
| `LocaleEdition` | Unbound: verify definition, owner and whether token is a type or variant | FC-241, FC-243, FC-244, FC-247, FC-249, FC-250, FC-251 |
| `LocaleEditionId` | Unbound: verify definition, owner and whether token is a type or variant | FC-239, FC-244 |
| `LocaleError` | Unbound: verify definition, owner and whether token is a type or variant | FC-239, FC-241, FC-243, FC-244, FC-247, FC-249, FC-251 |
| `LocaleId` | Unbound: verify definition, owner and whether token is a type or variant | FC-216 |
| `LocaleSnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-239, FC-244 |
| `LossEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-033 |
| `Lossy` | Unbound: verify definition, owner and whether token is a type or variant | FC-105, FC-110 |
| `Malformed` | Unbound: verify definition, owner and whether token is a type or variant | FC-049, FC-052 |
| `MappingClaim` | Unbound: verify definition, owner and whether token is a type or variant | FC-218 |
| `MappingEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-197 |
| `MarketDataError` | Unbound: verify definition, owner and whether token is a type or variant | FC-364, FC-366, FC-367, FC-370, FC-372, FC-373, FC-376, FC-377, FC-380 |
| `MarketSnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-364, FC-366, FC-377 |
| `Matrix` | proposed linear_algebra/matrix.rs | `src/numeric/linear_algebra/decomposition.rs`, `src/numeric/linear_algebra/matrix.rs`, `src/numeric/linear_algebra/solve.rs` |
| `MatrixShape` | proposed linear_algebra/shape.rs | `src/numeric/linear_algebra/shape.rs` |
| `MeasurementRecord` | Unbound: verify definition, owner and whether token is a type or variant | FC-386 |
| `MeasurementResult` | Unbound: verify definition, owner and whether token is a type or variant | FC-381, FC-382, FC-383, FC-386, FC-391, FC-396, FC-398 |
| `MessageArguments` | Unbound: verify definition, owner and whether token is a type or variant | FC-251 |
| `MessageTemplate` | Unbound: verify definition, owner and whether token is a type or variant | FC-251 |
| `MethodDescriptor` | Unbound: verify definition, owner and whether token is a type or variant | FC-393 |
| `MethodEditionId` | Unbound: verify definition, owner and whether token is a type or variant | FC-393 |
| `MethodRegistry` | Unbound: verify definition, owner and whether token is a type or variant | FC-393 |
| `Missing` | Unbound: verify definition, owner and whether token is a type or variant | FC-052, FC-067 |
| `MomentEstimate` | Unbound: verify definition, owner and whether token is a type or variant | FC-329 |
| `MomentPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-329 |
| `Money` | existing src/money.rs; preserve root reexport | FC-024, FC-025, FC-026, FC-030, FC-031, FC-032, FC-034, FC-035, FC-036, FC-038, FC-039, FC-041, FC-069, FC-070, FC-071, FC-073, FC-074, FC-105, FC-106, FC-156, FC-162, FC-310, FC-317, FC-346, FC-398 |
| `MoneyError` | existing src/money.rs; preserve root reexport | FC-024, FC-027, FC-028, FC-029, FC-030, FC-031, FC-032, FC-033, FC-034, FC-039, FC-040, FC-041, FC-156 |
| `MovementDirection` | Unbound: verify definition, owner and whether token is a type or variant | FC-074 |
| `MultivariateFunction` | Unbound: verify definition, owner and whether token is a type or variant | `src/numeric/differentiation/gradient.rs`, `src/numeric/differentiation/hessian.rs` |
| `NamespaceClaim` | Unbound: verify definition, owner and whether token is a type or variant | FC-213 |
| `NamespaceId` | Unbound: verify definition, owner and whether token is a type or variant | FC-053, FC-054, FC-057, FC-107 |
| `NonCanonical` | Unbound: verify definition, owner and whether token is a type or variant | FC-049 |
| `NormalisedQuote` | Unbound: verify definition, owner and whether token is a type or variant | FC-376 |
| `Null` | Unbound: verify definition, owner and whether token is a type or variant | FC-067 |
| `NumericError` | numeric error contract; exact provider pending | FC-001, FC-002, FC-003, FC-004, FC-005, FC-006, FC-007, FC-008, FC-010, FC-011, FC-013, FC-014, FC-015, FC-016, FC-017, FC-018, FC-019, FC-020, FC-021, FC-022, FC-023, `src/numeric/differentiation/gradient.rs`, `src/numeric/differentiation/hessian.rs`, `src/numeric/differentiation/jacobian.rs`, `src/numeric/differentiation/scalar.rs`, `src/numeric/linear_algebra/decomposition.rs`, `src/numeric/linear_algebra/matrix.rs`, `src/numeric/linear_algebra/shape.rs`, `src/numeric/linear_algebra/solve.rs`, `src/numeric/optimisation/constraints.rs`, `src/numeric/optimisation/objective.rs`, `src/numeric/optimisation/termination.rs` |
| `NumericPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-099 |
| `Objective` | Unbound: verify definition, owner and whether token is a type or variant | `src/numeric/optimisation/objective.rs` |
| `Observation` | Unbound: verify definition, owner and whether token is a type or variant | FC-370, FC-373 |
| `ObservationId` | Unbound: verify definition, owner and whether token is a type or variant | FC-370 |
| `ObservationQuery` | Unbound: verify definition, owner and whether token is a type or variant | FC-377 |
| `ObservationSeries` | Unbound: verify definition, owner and whether token is a type or variant | FC-380 |
| `ObservationTimes` | Unbound: verify definition, owner and whether token is a type or variant | FC-372 |
| `OccurrenceEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-297 |
| `OccurrenceId` | Unbound: verify definition, owner and whether token is a type or variant | FC-301 |
| `OccurrenceTime` | Unbound: verify definition, owner and whether token is a type or variant | FC-308 |
| `Offset` | Unbound: verify definition, owner and whether token is a type or variant | FC-078 |
| `OptimisationState` | Unbound: verify definition, owner and whether token is a type or variant | `src/numeric/optimisation/termination.rs` |
| `OptionInputs` | Unbound: verify definition, owner and whether token is a type or variant | FC-396 |
| `Ord` | Unbound: verify definition, owner and whether token is a type or variant | FC-064, FC-065, FC-101 |
| `Ordering` | Unbound: verify definition, owner and whether token is a type or variant | FC-003, FC-029, FC-059, FC-066, FC-094 |
| `OutOfRange` | Unbound: verify definition, owner and whether token is a type or variant | FC-051, FC-052 |
| `ParameterPoint` | Unbound: verify definition, owner and whether token is a type or variant | FC-320 |
| `ParameterScenario` | Unbound: verify definition, owner and whether token is a type or variant | FC-400 |
| `ParticipationTerms` | Unbound: verify definition, owner and whether token is a type or variant | FC-288 |
| `PayoffContext` | Unbound: verify definition, owner and whether token is a type or variant | FC-287 |
| `PayoffOutcome` | Unbound: verify definition, owner and whether token is a type or variant | FC-289, FC-291 |
| `Percentage` | FC-010 | FC-010 |
| `Point` | Unbound: verify definition, owner and whether token is a type or variant | FC-021 |
| `PolicyEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-230 |
| `PortableDataset` | Unbound: verify definition, owner and whether token is a type or variant | FC-366 |
| `PrecisionContext` | FC-011 | FC-011, FC-023, FC-314, FC-320, FC-324, FC-327, FC-329, FC-330, FC-331, `src/numeric/differentiation/gradient.rs`, `src/numeric/differentiation/hessian.rs`, `src/numeric/differentiation/jacobian.rs`, `src/numeric/differentiation/scalar.rs`, `src/numeric/linear_algebra/decomposition.rs`, `src/numeric/linear_algebra/matrix.rs`, `src/numeric/linear_algebra/solve.rs`, `src/numeric/optimisation/constraints.rs`, `src/numeric/optimisation/objective.rs` |
| `Presence` | Unbound: verify definition, owner and whether token is a type or variant | FC-067, FC-096, FC-097, FC-100, FC-108 |
| `PresencePolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-100 |
| `Present` | Unbound: verify definition, owner and whether token is a type or variant | FC-067 |
| `PresentationPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-241, FC-247 |
| `Preserve` | Unbound: verify definition, owner and whether token is a type or variant | FC-144 |
| `PricingReference` | Unbound: verify definition, owner and whether token is a type or variant | FC-263 |
| `PricingReferenceId` | Unbound: verify definition, owner and whether token is a type or variant | FC-263 |
| `Probability` | Unbound: verify definition, owner and whether token is a type or variant | FC-330, FC-331, FC-341, FC-344 |
| `ProbabilityWeights` | Unbound: verify definition, owner and whether token is a type or variant | FC-339 |
| `ProjectionInterval` | Unbound: verify definition, owner and whether token is a type or variant | FC-358 |
| `Provision` | Unbound: verify definition, owner and whether token is a type or variant | FC-233 |
| `ProvisionRef` | Unbound: verify definition, owner and whether token is a type or variant | FC-230, FC-233, FC-237 |
| `QualifiedDecrements` | Unbound: verify definition, owner and whether token is a type or variant | FC-362 |
| `QualifiedLifeTable` | Unbound: verify definition, owner and whether token is a type or variant | FC-355, FC-358 |
| `QualifiedObservation` | Unbound: verify definition, owner and whether token is a type or variant | FC-291 |
| `QualifiedRate` | Unbound: verify definition, owner and whether token is a type or variant | FC-160, FC-314, FC-324, FC-367 |
| `QualifiedSeries` | Unbound: verify definition, owner and whether token is a type or variant | FC-336, FC-380 |
| `QualifiedTimes` | Unbound: verify definition, owner and whether token is a type or variant | FC-372 |
| `QualifiedValuationInputs` | Unbound: verify definition, owner and whether token is a type or variant | FC-387, FC-389 |
| `QualifiedValuationModel` | Unbound: verify definition, owner and whether token is a type or variant | FC-400 |
| `QualityAssessment` | Unbound: verify definition, owner and whether token is a type or variant | FC-264 |
| `QualityEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-264 |
| `QualityPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-373 |
| `QuantileConvention` | Unbound: verify definition, owner and whether token is a type or variant | FC-341 |
| `Quantity` | Unbound: verify definition, owner and whether token is a type or variant | FC-168, FC-169, FC-170, FC-177, FC-266 |
| `QuantityAllocation` | Unbound: verify definition, owner and whether token is a type or variant | FC-177 |
| `QuantizationPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-015, FC-016, FC-034, FC-317, FC-398 |
| `Quantized` | Unbound: verify definition, owner and whether token is a type or variant | FC-016, FC-034, FC-162, FC-317, FC-398 |
| `QuoteConvention` | Unbound: verify definition, owner and whether token is a type or variant | FC-376 |
| `RandomSource` | Unbound: verify definition, owner and whether token is a type or variant | FC-343 |
| `RateAuthorityPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-367 |
| `RateConvention` | Unbound: verify definition, owner and whether token is a type or variant | FC-314 |
| `Ratio` | FC-009 | FC-009, FC-010 |
| `Rational` | FC-008 | FC-008, FC-009, FC-013, FC-016, FC-017, FC-186, FC-339 |
| `RawQuote` | Unbound: verify definition, owner and whether token is a type or variant | FC-376 |
| `RecipientId` | Unbound: verify definition, owner and whether token is a type or variant | FC-035, FC-037 |
| `RecoverabilityInputs` | Unbound: verify definition, owner and whether token is a type or variant | FC-391 |
| `RedenominationRule` | Unbound: verify definition, owner and whether token is a type or variant | FC-161 |
| `ReferenceCutoff` | Unbound: verify definition, owner and whether token is a type or variant | FC-166, FC-180, FC-195, FC-205, FC-206, FC-215, FC-223, FC-226, FC-257, FC-372 |
| `RegressionPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-334 |
| `RegressionResult` | Unbound: verify definition, owner and whether token is a type or variant | FC-334 |
| `RepresentationError` | Unbound: verify definition, owner and whether token is a type or variant | FC-049, FC-090, FC-091, FC-092, FC-093, FC-094, FC-095 |
| `ResourceError` | Unbound: verify definition, owner and whether token is a type or variant | FC-050, FC-057, FC-087, FC-088, FC-102 |
| `ResourceFact` | Unbound: verify definition, owner and whether token is a type or variant | FC-299 |
| `RetirementEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-215 |
| `RightReference` | Unbound: verify definition, owner and whether token is a type or variant | FC-278 |
| `RootEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-022 |
| `RootSelectionPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-322 |
| `RootSet` | Unbound: verify definition, owner and whether token is a type or variant | FC-322 |
| `RoundingMode` | Unbound: verify definition, owner and whether token is a type or variant | FC-015 |
| `SampleResult` | Unbound: verify definition, owner and whether token is a type or variant | FC-343 |
| `SamplingPlan` | Unbound: verify definition, owner and whether token is a type or variant | FC-343 |
| `ScalarFunction` | FC-022 + proposed differentiation; shared trait owner pending | FC-022, `src/numeric/differentiation/scalar.rs` |
| `Scale` | FC-001 candidate | FC-001, FC-013, FC-014 |
| `ScalePolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-041 |
| `ScheduledObligation` | Unbound: verify definition, owner and whether token is a type or variant | FC-279 |
| `SchemeEdition` | Unbound: verify definition, owner and whether token is a type or variant | FC-209, FC-221, FC-280 |
| `SchemeEditionId` | Unbound: verify definition, owner and whether token is a type or variant | FC-218, FC-221 |
| `SchemeSnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-213, FC-215, FC-216, FC-221 |
| `SelectionEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-377 |
| `SelectionPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-377 |
| `SemanticEdition` | Unbound: verify definition, owner and whether token is a type or variant | FC-043 |
| `SensitivityResult` | Unbound: verify definition, owner and whether token is a type or variant | FC-320, FC-400 |
| `Sequence` | Unbound: verify definition, owner and whether token is a type or variant | FC-061, FC-062 |
| `SequenceError` | Unbound: verify definition, owner and whether token is a type or variant | FC-062, FC-063 |
| `SequencedAmount` | Unbound: verify definition, owner and whether token is a type or variant | FC-073 |
| `SettlementPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-162 |
| `SignedAmount` | Unbound: verify definition, owner and whether token is a type or variant | FC-026 |
| `SolverPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-022 |
| `StandardEdition` | Unbound: verify definition, owner and whether token is a type or variant | FC-226 |
| `StandardsError` | Unbound: verify definition, owner and whether token is a type or variant | FC-223, FC-226, FC-227, FC-230, FC-233, FC-235, FC-237 |
| `StandardsSnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-223, FC-227, FC-230, FC-233, FC-235, FC-237 |
| `StatisticsError` | Unbound: verify definition, owner and whether token is a type or variant | FC-327, FC-329, FC-330, FC-331, FC-334, FC-336, FC-339, FC-341, FC-343, FC-344 |
| `String` | Unbound: verify definition, owner and whether token is a type or variant | FC-005, FC-092, FC-093, FC-241, FC-243, FC-247, FC-251 |
| `StructuredValue` | Unbound: verify definition, owner and whether token is a type or variant | FC-096, FC-098, FC-108 |
| `Subdivision` | Unbound: verify definition, owner and whether token is a type or variant | FC-164 |
| `SupersessionClaim` | Unbound: verify definition, owner and whether token is a type or variant | FC-237 |
| `SuppliedClock` | Unbound: verify definition, owner and whether token is a type or variant | FC-082 |
| `SurvivalProjection` | Unbound: verify definition, owner and whether token is a type or variant | FC-346, FC-350, FC-358 |
| `SurvivalState` | Unbound: verify definition, owner and whether token is a type or variant | FC-362 |
| `SystemClock` | Unbound: verify definition, owner and whether token is a type or variant | FC-083 |
| `T` | Unbound: verify definition, owner and whether token is a type or variant | FC-064, FC-065, FC-067, FC-097, FC-100, FC-101 |
| `TemporalEdition` | Unbound: verify definition, owner and whether token is a type or variant | FC-080, FC-110 |
| `TemporalError` | Unbound: verify definition, owner and whether token is a type or variant | FC-051, FC-075, FC-076, FC-077, FC-078, FC-079, FC-080, FC-081, FC-083, FC-110 |
| `TemporalInterval` | Unbound: verify definition, owner and whether token is a type or variant | FC-079 |
| `TerminationDecision` | Unbound: verify definition, owner and whether token is a type or variant | `src/numeric/optimisation/termination.rs` |
| `TerminationPolicy` | Unbound: verify definition, owner and whether token is a type or variant | `src/numeric/optimisation/termination.rs` |
| `TerritorialRelationship` | Unbound: verify definition, owner and whether token is a type or variant | FC-205 |
| `TerritoryId` | Unbound: verify definition, owner and whether token is a type or variant | FC-205 |
| `TextDirection` | Unbound: verify definition, owner and whether token is a type or variant | FC-250 |
| `TextPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-103 |
| `Tolerance` | Unbound: verify definition, owner and whether token is a type or variant | FC-020 |
| `TranscendentalOp` | Unbound: verify definition, owner and whether token is a type or variant | FC-023 |
| `TypeDescriptor` | Unbound: verify definition, owner and whether token is a type or variant | FC-042 |
| `TypedValue` | Unbound: verify definition, owner and whether token is a type or variant | FC-066, FC-068 |
| `UnitDefinition` | Unbound: verify definition, owner and whether token is a type or variant | FC-175 |
| `UnitError` | Unbound: verify definition, owner and whether token is a type or variant | FC-168, FC-169, FC-170, FC-172, FC-175, FC-177 |
| `UnitId` | Unbound: verify definition, owner and whether token is a type or variant | FC-175 |
| `UnitSnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-175 |
| `Unrepresentable` | Unbound: verify definition, owner and whether token is a type or variant | FC-046, FC-048 |
| `UnsupportedCapability` | Unbound: verify definition, owner and whether token is a type or variant | FC-047 |
| `UnsupportedEncoding` | Unbound: verify definition, owner and whether token is a type or variant | FC-049 |
| `ValidationError` | Unbound: verify definition, owner and whether token is a type or variant | FC-044, FC-052, FC-053, FC-054, FC-055, FC-056, FC-058, FC-060, FC-064, FC-065, FC-068, FC-073, FC-074, FC-085, FC-086, FC-096, FC-097, FC-098, FC-099, FC-100, FC-101, FC-103, FC-107, FC-108 |
| `ValidityEvidence` | Unbound: verify definition, owner and whether token is a type or variant | FC-226 |
| `ValuationContext` | Unbound: verify definition, owner and whether token is a type or variant | FC-381, FC-382, FC-383, FC-391, FC-396, FC-400 |
| `ValuationError` | Unbound: verify definition, owner and whether token is a type or variant | FC-381, FC-382, FC-383, FC-386, FC-387, FC-389, FC-391, FC-393, FC-396, FC-398, FC-400 |
| `ValuationInputs` | Unbound: verify definition, owner and whether token is a type or variant | FC-387 |
| `ValuationSnapshot` | Unbound: verify definition, owner and whether token is a type or variant | FC-386 |
| `ValueSchema` | Unbound: verify definition, owner and whether token is a type or variant | FC-068, FC-098 |
| `VectorFunction` | Unbound: verify definition, owner and whether token is a type or variant | `src/numeric/differentiation/jacobian.rs` |
| `VersionId` | Unbound: verify definition, owner and whether token is a type or variant | FC-058, FC-059, FC-060 |
| `VersionPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-059, FC-060 |
| `WeightPolicy` | Unbound: verify definition, owner and whether token is a type or variant | FC-339 |
| `WeightedScenario` | Unbound: verify definition, owner and whether token is a type or variant | FC-327 |
| `WeightedShare` | Unbound: verify definition, owner and whether token is a type or variant | FC-036, FC-177 |
| `WorkBudget` | resource contract; exact provider pending | FC-001, FC-002, FC-003, FC-004, FC-005, FC-006, FC-008, FC-010, FC-013, FC-016, FC-017, FC-021, FC-022, FC-023, FC-027, FC-028, FC-030, FC-031, FC-032, FC-033, FC-034, FC-035, FC-036, FC-037, FC-038, FC-054, FC-055, FC-057, FC-058, FC-066, FC-068, FC-069, FC-070, FC-071, FC-072, FC-073, FC-080, FC-087, FC-088, FC-090, FC-091, FC-092, FC-093, FC-095, FC-098, FC-099, FC-102, FC-103, FC-106, FC-160, FC-161, FC-162, FC-168, FC-169, FC-170, FC-172, FC-177, FC-179, FC-186, FC-193, FC-203, FC-205, FC-206, FC-209, FC-210, FC-218, FC-223, FC-235, FC-237, FC-241, FC-243, FC-247, FC-249, FC-251, FC-264, FC-266, FC-268, FC-271, FC-273, FC-275, FC-276, FC-278, FC-279, FC-280, FC-283, FC-285, FC-287, FC-288, FC-289, FC-290, FC-291, FC-292, FC-295, FC-297, FC-299, FC-301, FC-303, FC-305, FC-308, FC-310, FC-311, FC-314, FC-317, FC-318, FC-320, FC-322, FC-324, FC-327, FC-329, FC-330, FC-331, FC-334, FC-336, FC-339, FC-341, FC-343, FC-344, FC-346, FC-348, FC-350, FC-352, FC-355, FC-358, FC-359, FC-362, FC-364, FC-366, FC-367, FC-370, FC-372, FC-373, FC-376, FC-377, FC-380, FC-381, FC-382, FC-383, FC-386, FC-387, FC-389, FC-391, FC-393, FC-396, FC-398, FC-400, `src/numeric/differentiation/gradient.rs`, `src/numeric/differentiation/hessian.rs`, `src/numeric/differentiation/jacobian.rs`, `src/numeric/differentiation/scalar.rs`, `src/numeric/linear_algebra/decomposition.rs`, `src/numeric/linear_algebra/matrix.rs`, `src/numeric/linear_algebra/shape.rs`, `src/numeric/linear_algebra/solve.rs`, `src/numeric/optimisation/constraints.rs`, `src/numeric/optimisation/objective.rs`, `src/numeric/optimisation/termination.rs` |
| `WorkCost` | Unbound: verify definition, owner and whether token is a type or variant | FC-102 |
| `ZeroDenominator` | Unbound: verify definition, owner and whether token is a type or variant | FC-046 |
| `ZoneEdition` | Unbound: verify definition, owner and whether token is a type or variant | FC-192 |

## Per-path binding review

| Contract/path | Extracted declaration | Binding disposition |
|---|---|---|
| FC-001 `src/numeric/decimal/representation.rs` | `Decimal::from_parts(coefficient: BigInt, scale: Scale, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-002 `src/numeric/decimal/parsing.rs` | `parse_decimal(text: &str, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-003 `src/numeric/decimal/comparison.rs` | `compare_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Ordering, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-004 `src/numeric/decimal/arithmetic.rs` | `add_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-005 `src/numeric/decimal/canonical.rs` | `canonical_decimal(value: &Decimal, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-006 `src/numeric/integer/checked.rs` | `checked_add(a: &BigInt, b: &BigInt, budget: &mut WorkBudget) -> Result<BigInt, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-007 `src/numeric/integer/conversion.rs` | `to_i64(value: &BigInt) -> Result<i64, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-008 `src/numeric/fractions/rational.rs` | `Rational::new(numerator: BigInt, denominator: BigInt, budget: &mut WorkBudget) -> Result<Rational, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-009 `src/numeric/fractions/ratio.rs` | `Ratio::new(value: Rational) -> Ratio` | Candidate tokens indexed; provider and compilation pending |
| FC-010 `src/numeric/fractions/percentage.rs` | `Percentage::from_ratio(value: &Ratio, budget: &mut WorkBudget) -> Result<Percentage, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-011 `src/numeric/precision/context.rs` | `PrecisionContext::validate(&self) -> Result<(), NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-012 `src/numeric/precision/exactness.rs` | `Exactness::is_exact(&self) -> bool` | Candidate tokens indexed; provider and compilation pending |
| FC-013 `src/numeric/precision/representability.rs` | `is_representable(value: &Rational, scale: Scale, budget: &mut WorkBudget) -> Result<bool, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-014 `src/numeric/precision/scale.rs` | `Scale::try_from_i64(value: i64) -> Result<Scale, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-015 `src/numeric/rounding/modes.rs` | `RoundingMode::validate_for(&self, policy: &QuantizationPolicy) -> Result<(), NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-016 `src/numeric/rounding/quantization.rs` | `quantize(value: &Rational, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Decimal>, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-017 `src/numeric/rounding/residual.rs` | `residual(original: &Rational, rounded: &Decimal, budget: &mut WorkBudget) -> Result<Rational, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-018 `src/numeric/approximation/error_bounds.rs` | `Enclosure::new(lower: Decimal, upper: Decimal) -> Result<Enclosure, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-019 `src/numeric/approximation/finite.rs` | `Finite::try_from_f64(value: f64) -> Result<Finite, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-020 `src/numeric/approximation/tolerance.rs` | `Tolerance::validate(&self) -> Result<(), NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-021 `src/numeric/approximation/interpolation.rs` | `interpolate(points: &[Point], x: &Decimal, policy: &InterpolationPolicy, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-022 `src/numeric/approximation/solvers.rs` | `solve_root<F: ScalarFunction>(f: &F, bracket: &Interval, policy: &SolverPolicy, budget: &mut WorkBudget) -> Result<RootEvidence, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-023 `src/numeric/approximation/transcendental.rs` | `evaluate_transcendental(op: TranscendentalOp, x: &Decimal, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>` | Candidate tokens indexed; provider and compilation pending |
| FC-024 `src/monetary/representation/amount.rs` | `Money::parse(text: &str) -> Result<Money, MoneyError>` | Candidate tokens indexed; provider and compilation pending |
| FC-025 `src/monetary/representation/currency_amount.rs` | `CurrencyAmount::new(amount: Money, currency: CurrencyId) -> CurrencyAmount` | Candidate tokens indexed; provider and compilation pending |
| FC-026 `src/monetary/representation/signed_amount.rs` | `SignedAmount::new(amount: Money) -> SignedAmount` | Candidate tokens indexed; provider and compilation pending |
| FC-027 `src/monetary/arithmetic/addition.rs` | `add_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<CurrencyAmount, MoneyError>` | Candidate tokens indexed; provider and compilation pending |
| FC-028 `src/monetary/arithmetic/subtraction.rs` | `subtract_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<CurrencyAmount, MoneyError>` | Candidate tokens indexed; provider and compilation pending |
| FC-029 `src/monetary/arithmetic/comparison.rs` | `compare_money(a: &CurrencyAmount, b: &CurrencyAmount) -> Result<Ordering, MoneyError>` | Candidate tokens indexed; provider and compilation pending |
| FC-030 `src/monetary/arithmetic/multiplication.rs` | `multiply_money(a: &Money, factor: &Decimal, budget: &mut WorkBudget) -> Result<Money, MoneyError>` | Candidate tokens indexed; provider and compilation pending |
| FC-031 `src/monetary/arithmetic/division.rs` | `divide_checked(a: &Money, b: &Money, policy: &DivisionPolicy, budget: &mut WorkBudget) -> Result<DivisionEvidence, MoneyError>` | Candidate tokens indexed; provider and compilation pending |
| FC-032 `src/monetary/conversion/exact.rs` | `parse_money_exact(text: &str, budget: &mut WorkBudget) -> Result<Money, MoneyError>` | Candidate tokens indexed; provider and compilation pending |
| FC-033 `src/monetary/conversion/loss_detection.rs` | `detect_loss(original: &Decimal, converted: &Decimal, budget: &mut WorkBudget) -> Result<LossEvidence, MoneyError>` | Candidate tokens indexed; provider and compilation pending |
| FC-034 `src/monetary/conversion/quantized.rs` | `quantize_money(value: &Money, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, MoneyError>` | Candidate tokens indexed; provider and compilation pending |
| FC-035 `src/monetary/allocation/proportional.rs` | `allocate_proportional(total: &Money, recipients: &[RecipientId], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-036 `src/monetary/allocation/weighted.rs` | `allocate_checked(total: &Money, shares: &[WeightedShare], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-037 `src/monetary/allocation/remainder.rs` | `rank_remainders(shares: &[ExactQuota], budget: &mut WorkBudget) -> Result<Vec<RecipientId>, AllocationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-038 `src/monetary/allocation/reconciliation.rs` | `reconcile_allocation(target: &Money, result: &AllocationResult, budget: &mut WorkBudget) -> Result<(), AllocationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-039 `src/monetary/validation/amount.rs` | `validate_amount(value: &Money, policy: &AmountPolicy) -> Result<(), MoneyError>` | Candidate tokens indexed; provider and compilation pending |
| FC-040 `src/monetary/validation/currency_compatibility.rs` | `require_same_currency(a: &CurrencyId, b: &CurrencyId) -> Result<(), MoneyError>` | Candidate tokens indexed; provider and compilation pending |
| FC-041 `src/monetary/validation/scale.rs` | `validate_scale(value: &Money, policy: &ScalePolicy) -> Result<(), MoneyError>` | Candidate tokens indexed; provider and compilation pending |
| FC-042 `src/foundation/types.rs` | `validate_type_identity(value: &TypeDescriptor, expected: &TypeDescriptor) -> Result<(), CompatibilityError>` | Candidate tokens indexed; provider and compilation pending |
| FC-043 `src/foundation/semantics.rs` | `validate_semantics(actual: &SemanticEdition, required: &SemanticEdition) -> Result<(), CompatibilityError>` | Candidate tokens indexed; provider and compilation pending |
| FC-044 `src/foundation/invariants.rs` | `check_invariant(value: &InvariantEvidence) -> Result<(), ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-045 `src/foundation/capabilities.rs` | `require_capability(set: &CapabilitySet, required: &CapabilityId) -> Result<(), CompatibilityError>` | Candidate tokens indexed; provider and compilation pending |
| FC-046 `src/errors/arithmetic.rs` | `ArithmeticError enum: ZeroDenominator, Unrepresentable, BudgetExceeded` | Candidate tokens indexed; provider and compilation pending |
| FC-047 `src/errors/compatibility.rs` | `CompatibilityError enum: IncompatibleEdition, CurrencyMismatch, UnsupportedCapability` | Candidate tokens indexed; provider and compilation pending |
| FC-048 `src/errors/conversion.rs` | `ConversionError enum: Inexact, InvalidSource, Unrepresentable` | Candidate tokens indexed; provider and compilation pending |
| FC-049 `src/errors/representation.rs` | `RepresentationError enum: Malformed, UnsupportedEncoding, NonCanonical` | Candidate tokens indexed; provider and compilation pending |
| FC-050 `src/errors/resource.rs` | `ResourceError enum: BudgetExceeded, AllocationFailed, Cancelled` | Candidate tokens indexed; provider and compilation pending |
| FC-051 `src/errors/temporal.rs` | `TemporalError enum: InvalidDate, InvalidOffset, OutOfRange, Ambiguous` | Candidate tokens indexed; provider and compilation pending |
| FC-052 `src/errors/validation.rs` | `ValidationError enum: Missing, Malformed, Conflict, OutOfRange` | Candidate tokens indexed; provider and compilation pending |
| FC-053 `src/primitives/identifiers/representation.rs` | `Identifier::from_parts(namespace: NamespaceId, local: LocalId) -> Result<Identifier, ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-054 `src/primitives/identifiers/namespace.rs` | `NamespaceId::parse(text: &str, budget: &mut WorkBudget) -> Result<NamespaceId, ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-055 `src/primitives/identifiers/parsing.rs` | `parse_identifier(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Identifier, ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-056 `src/primitives/identifiers/validation.rs` | `validate_identifier(id: &Identifier, policy: &IdentifierPolicy) -> Result<(), ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-057 `src/primitives/identifiers/generation.rs` | `generate_identifier(source: &mut impl IdentifierSource, namespace: &NamespaceId, budget: &mut WorkBudget) -> Result<Identifier, ResourceError>` | Candidate tokens indexed; provider and compilation pending |
| FC-058 `src/primitives/versions/representation.rs` | `VersionId::parse(text: &str, budget: &mut WorkBudget) -> Result<VersionId, ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-059 `src/primitives/versions/comparison.rs` | `compare_versions(a: &VersionId, b: &VersionId, policy: &VersionPolicy) -> Result<Ordering, CompatibilityError>` | Candidate tokens indexed; provider and compilation pending |
| FC-060 `src/primitives/versions/progression.rs` | `next_version(current: &VersionId, policy: &VersionPolicy) -> Result<VersionId, ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-061 `src/primitives/sequences/representation.rs` | `Sequence::new(value: u64) -> Sequence` | Candidate tokens indexed; provider and compilation pending |
| FC-062 `src/primitives/sequences/progression.rs` | `Sequence::next(self) -> Result<Sequence, SequenceError>` | Candidate tokens indexed; provider and compilation pending |
| FC-063 `src/primitives/sequences/exhaustion.rs` | `SequenceError enum: Exhausted` | Candidate tokens indexed; provider and compilation pending |
| FC-064 `src/primitives/ranges/bounds.rs` | `Bounds::new(lower: Bound<T>, upper: Bound<T>) -> Result<Bounds<T>, ValidationError> where T: Ord` | Candidate tokens indexed; provider and compilation pending |
| FC-065 `src/primitives/ranges/intervals.rs` | `Interval::new(start: T, end: T) -> Result<Interval<T>, ValidationError> where T: Ord` | Candidate tokens indexed; provider and compilation pending |
| FC-066 `src/primitives/values/comparison.rs` | `compare_values(a: &TypedValue, b: &TypedValue, budget: &mut WorkBudget) -> Result<Ordering, CompatibilityError>` | Candidate tokens indexed; provider and compilation pending |
| FC-067 `src/primitives/values/presence.rs` | `Presence<T> enum: Missing, Null, Present(T)` | Candidate tokens indexed; provider and compilation pending |
| FC-068 `src/primitives/values/typed_value.rs` | `TypedValue::validate(&self, schema: &ValueSchema, budget: &mut WorkBudget) -> Result<(), ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-069 `src/accumulation/sum.rs` | `sum_exact(values: impl Iterator<Item = Money>, budget: &mut WorkBudget) -> Result<Money, ArithmeticError>` | Candidate tokens indexed; provider and compilation pending |
| FC-070 `src/accumulation/incremental.rs` | `Accumulator::push(&mut self, value: &Money, budget: &mut WorkBudget) -> Result<(), ArithmeticError>` | Candidate tokens indexed; provider and compilation pending |
| FC-071 `src/accumulation/keyed.rs` | `KeyedAccumulator::push(&mut self, key: &Identifier, value: &Money, budget: &mut WorkBudget) -> Result<(), ArithmeticError>` | Candidate tokens indexed; provider and compilation pending |
| FC-072 `src/accumulation/merge.rs` | `merge_accumulators(a: &Accumulator, b: &Accumulator, budget: &mut WorkBudget) -> Result<Accumulator, ArithmeticError>` | Candidate tokens indexed; provider and compilation pending |
| FC-073 `src/accumulation/ordered.rs` | `accumulate_ordered(items: &[SequencedAmount], budget: &mut WorkBudget) -> Result<Money, ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-074 `src/accumulation/signed_movement.rs` | `signed_movement(amount: &Money, direction: MovementDirection) -> Result<Money, ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-075 `src/temporal/civil_date.rs` | `CivilDate::new(year: i64, month: u8, day: u8) -> Result<CivilDate, TemporalError>` | Candidate tokens indexed; provider and compilation pending |
| FC-076 `src/temporal/instant.rs` | `Instant::from_parts(seconds: i64, nanos: u32) -> Result<Instant, TemporalError>` | Candidate tokens indexed; provider and compilation pending |
| FC-077 `src/temporal/duration.rs` | `Duration::from_parts(seconds: i64, nanos: i32) -> Result<Duration, TemporalError>` | Candidate tokens indexed; provider and compilation pending |
| FC-078 `src/temporal/offset.rs` | `Offset::from_seconds(seconds: i32) -> Result<Offset, TemporalError>` | Candidate tokens indexed; provider and compilation pending |
| FC-079 `src/temporal/interval.rs` | `TemporalInterval::new(start: Instant, end: Instant) -> Result<TemporalInterval, TemporalError>` | Candidate tokens indexed; provider and compilation pending |
| FC-080 `src/temporal/parsing.rs` | `parse_instant(text: &str, edition: &TemporalEdition, budget: &mut WorkBudget) -> Result<Instant, TemporalError>` | Candidate tokens indexed; provider and compilation pending |
| FC-081 `src/temporal/clocks/contract.rs` | `trait Clock { fn now(&self) -> Result<Instant, TemporalError>; }` | Candidate tokens indexed; provider and compilation pending |
| FC-082 `src/temporal/clocks/supplied.rs` | `SuppliedClock::new(instant: Instant) -> SuppliedClock` | Candidate tokens indexed; provider and compilation pending |
| FC-083 `src/temporal/clocks/system.rs` | `SystemClock::now(&self) -> Result<Instant, TemporalError>` | Candidate tokens indexed; provider and compilation pending |
| FC-084 `src/cryptography/digest/algorithm.rs` | `DigestAlgorithm::resolve(id: &AlgorithmId) -> Result<DigestAlgorithm, CompatibilityError>` | Candidate tokens indexed; provider and compilation pending |
| FC-085 `src/cryptography/digest/representation.rs` | `Digest::new(algorithm: DigestAlgorithm, bytes: Vec<u8>) -> Result<Digest, ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-086 `src/cryptography/digest/validation.rs` | `validate_digest(value: &Digest) -> Result<(), ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-087 `src/cryptography/hashing/sha256.rs` | `sha256(bytes: &[u8], budget: &mut WorkBudget) -> Result<Digest, ResourceError>` | Candidate tokens indexed; provider and compilation pending |
| FC-088 `src/cryptography/hashing/streaming.rs` | `trait DigestStream { fn update(&mut self, bytes: &[u8], budget: &mut WorkBudget) -> Result<(), ResourceError>; fn finish(self) -> Result<Digest, ResourceError>; }` | Candidate tokens indexed; provider and compilation pending |
| FC-089 `src/cryptography/hashing/verification.rs` | `verify_digest(expected: &Digest, actual: &Digest) -> Result<bool, CompatibilityError>` | Candidate tokens indexed; provider and compilation pending |
| FC-090 `src/encoding/binary/base64.rs` | `decode_base64(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-091 `src/encoding/binary/hexadecimal.rs` | `decode_hex(text: &str, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-092 `src/encoding/canonical/decimal.rs` | `encode_decimal(value: &Decimal, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, RepresentationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-093 `src/encoding/canonical/integer.rs` | `encode_integer(value: &BigInt, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, RepresentationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-094 `src/encoding/canonical/ordering.rs` | `compare_canonical_keys(a: &str, b: &str, edition: &EncodingEdition) -> Result<Ordering, RepresentationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-095 `src/encoding/canonical/text.rs` | `encode_text(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-096 `src/encoding/structured/extraction.rs` | `extract_field<'a>(object: &'a StructuredValue, key: &str) -> Result<Presence<&'a StructuredValue>, ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-097 `src/encoding/structured/presence.rs` | `require_present<T>(value: Presence<T>) -> Result<T, ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-098 `src/encoding/structured/validation.rs` | `validate_structure(value: &StructuredValue, schema: &ValueSchema, budget: &mut WorkBudget) -> Result<(), ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-099 `src/validation/numeric.rs` | `validate_numeric(value: &Decimal, policy: &NumericPolicy, budget: &mut WorkBudget) -> Result<(), ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-100 `src/validation/presence.rs` | `validate_presence<T>(value: &Presence<T>, policy: &PresencePolicy) -> Result<(), ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-101 `src/validation/range.rs` | `validate_range<T: Ord>(value: &T, bounds: &Bounds<T>) -> Result<(), ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-102 `src/validation/resource_budget.rs` | `WorkBudget::charge(&mut self, cost: WorkCost) -> Result<(), ResourceError>` | Candidate tokens indexed; provider and compilation pending |
| FC-103 `src/validation/text.rs` | `validate_text(text: &str, policy: &TextPolicy, budget: &mut WorkBudget) -> Result<(), ValidationError>` | Candidate tokens indexed; provider and compilation pending |
| FC-104 `src/compatibility/deprecated_exports.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-105 `src/compatibility/legacy_decimal.rs` | `adapt_legacy_decimal(value: f64) -> Result<Lossy<Money>, ConversionError>; never recover claimed original precision.` | Candidate tokens indexed; provider and compilation pending |
| FC-106 `src/compatibility/legacy_decimal_text.rs` | `parse_legacy_decimal_text(text: &str, budget: &mut WorkBudget) -> Result<Money, ConversionError>; preserve lexical evidence separately.` | Candidate tokens indexed; provider and compilation pending |
| FC-107 `src/compatibility/legacy_identifier.rs` | `adapt_legacy_identifier(text: &str, namespace: &NamespaceId) -> Result<Identifier, ValidationError>; no uniqueness claim.` | Candidate tokens indexed; provider and compilation pending |
| FC-108 `src/compatibility/legacy_payload.rs` | `extract_legacy_payload(value: &StructuredValue, key: &str) -> Result<Presence<&StructuredValue>, ValidationError>; explicit input lifetime on return.` | Candidate tokens indexed; provider and compilation pending |
| FC-109 `src/compatibility/legacy_rounding.rs` | `legacy_round(value: f64, places: usize) -> f64; preserve only qualified presentation parity; authoritative rounding delegates to FC-016.` | Candidate tokens indexed; provider and compilation pending |
| FC-110 `src/compatibility/legacy_timestamp.rs` | `adapt_legacy_timestamp(value: f64, policy: &TemporalEdition) -> Result<Lossy<Instant>, TemporalError>; reject nonfinite and out-of-range.` | Candidate tokens indexed; provider and compilation pending |
| FC-111 `src/accumulation/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-112 `src/compatibility/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-113 `src/cryptography/digest/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-114 `src/cryptography/hashing/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-115 `src/cryptography/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-116 `src/encoding/binary/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-117 `src/encoding/canonical/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-118 `src/encoding/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-119 `src/encoding/structured/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-120 `src/errors/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-121 `src/foundation/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-122 `src/monetary/allocation/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-123 `src/monetary/arithmetic/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-124 `src/monetary/conversion/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-125 `src/monetary/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-126 `src/monetary/representation/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-127 `src/monetary/validation/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-128 `src/numeric/approximation/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-129 `src/numeric/decimal/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-130 `src/numeric/fractions/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-131 `src/numeric/integer/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-132 `src/numeric/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-133 `src/numeric/precision/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-134 `src/numeric/rounding/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-135 `src/primitives/identifiers/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-136 `src/primitives/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-137 `src/primitives/ranges/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-138 `src/primitives/sequences/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-139 `src/primitives/values/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-140 `src/primitives/versions/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-141 `src/temporal/clocks/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-142 `src/temporal/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-143 `src/validation/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-144 `src/clock.rs` | `Preserve existing clock exports pending migration; delegate to qualified Clock (FC-081); distinguish clock failure from epoch.` | Candidate tokens indexed; provider and compilation pending |
| FC-145 `src/currencies.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-146 `src/iso_currencies.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-147 `src/dates.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-148 `src/document_money.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-149 `src/fx.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-150 `src/hash.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-151 `src/ids.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-152 `src/ledger.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-153 `src/money.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-154 `src/normal.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-155 `src/numbers.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-156 `src/lib.rs` | `Keep forbid(unsafe_code), twelve legacy module paths and Money/MoneyError/service_id exports until consumer migration; no new business policy or secret lookup in Common.` | Candidate tokens indexed; provider and compilation pending |
| FC-157 `src/currency/compatibility/legacy.rs` | `pub fn adapt_currency(code: &str, snapshot: &CurrencySnapshot) -> Result<CurrencyId, CurrencyError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-158 `src/currency/compatibility/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-159 `src/currency/conversion/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-160 `src/currency/conversion/rates.rs` | `pub fn convert(amount: &CurrencyAmount, quote: &QualifiedRate, budget: &mut WorkBudget) -> Result<CurrencyAmount, CurrencyError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-161 `src/currency/conversion/redenomination.rs` | `pub fn redenominate(amount: &CurrencyAmount, rule: &RedenominationRule, budget: &mut WorkBudget) -> Result<CurrencyAmount, CurrencyError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-162 `src/currency/conversion/rounding.rs` | `pub fn quantize_currency(amount: &CurrencyAmount, policy: &SettlementPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, CurrencyError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-163 `src/currency/denomination/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-164 `src/currency/denomination/subdivision.rs` | `pub fn subdivision(id: &CurrencyId, snapshot: &CurrencySnapshot) -> Result<Subdivision, CurrencyError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-165 `src/currency/identity/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-166 `src/currency/identity/registry.rs` | `pub fn resolve_currency(code: &str, at: &ReferenceCutoff, snapshot: &CurrencySnapshot) -> Result<CurrencyId, CurrencyError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-167 `src/currency/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-168 `src/units/conversion/affine.rs` | `pub fn convert_affine(q: &Quantity, rule: &AffineRule, budget: &mut WorkBudget) -> Result<Quantity, UnitError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-169 `src/units/conversion/contextual.rs` | `pub fn convert_contextual(q: &Quantity, evidence: &ConversionEvidence, budget: &mut WorkBudget) -> Result<Quantity, UnitError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-170 `src/units/conversion/linear.rs` | `pub fn convert_linear(q: &Quantity, rule: &LinearRule, budget: &mut WorkBudget) -> Result<Quantity, UnitError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-171 `src/units/conversion/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-172 `src/units/dimensions/algebra.rs` | `pub fn multiply_dimensions(a: &Dimension, b: &Dimension, budget: &mut WorkBudget) -> Result<Dimension, UnitError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-173 `src/units/dimensions/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-174 `src/units/identity/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-175 `src/units/identity/registry.rs` | `pub fn resolve_unit(id: &UnitId, snapshot: &UnitSnapshot) -> Result<UnitDefinition, UnitError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-176 `src/units/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-177 `src/units/quantities/allocation.rs` | `pub fn allocate_quantity(q: &Quantity, weights: &[WeightedShare], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<QuantityAllocation, UnitError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-178 `src/units/quantities/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-179 `src/calendar/business/adjustment.rs` | `pub fn adjust_business_day(date: &CivilDate, rule: &AdjustmentRule, calendar: &CalendarEdition, budget: &mut WorkBudget) -> Result<CivilDate, CalendarError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-180 `src/calendar/business/editions.rs` | `pub fn select_calendar(id: &CalendarId, cutoff: &ReferenceCutoff, snapshot: &CalendarSnapshot) -> Result<CalendarEdition, CalendarError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-181 `src/calendar/business/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-182 `src/calendar/civil/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-183 `src/calendar/civil/validation.rs` | `pub fn validate_date(parts: &DateParts, edition: &CalendarEdition) -> Result<CivilDate, CalendarError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-184 `src/calendar/compatibility/legacy.rs` | `pub fn adapt_legacy_date(text: &str, edition: &CalendarEdition) -> Result<CivilDate, CalendarError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-185 `src/calendar/compatibility/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-186 `src/calendar/day_count/conventions.rs` | `pub fn year_fraction(interval: &DateInterval, convention: &DayCountConvention, budget: &mut WorkBudget) -> Result<Rational, CalendarError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-187 `src/calendar/day_count/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-188 `src/calendar/intervals/boundaries.rs` | `pub fn validate_interval(start: &CivilDate, end: &CivilDate) -> Result<DateInterval, CalendarError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-189 `src/calendar/intervals/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-190 `src/calendar/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-191 `src/calendar/temporal/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-192 `src/calendar/temporal/zones.rs` | `pub fn resolve_local(local: &LocalDateTime, zone: &ZoneEdition) -> Result<LocalResolution, CalendarError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-193 `src/jurisdiction/applicability/context.rs` | `pub fn applicability_candidates(context: &ApplicabilityContext, snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<ApplicabilityCandidates, JurisdictionError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-194 `src/jurisdiction/applicability/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-195 `src/jurisdiction/authority/instruments.rs` | `pub fn resolve_instrument(id: &InstrumentId, cutoff: &ReferenceCutoff, snapshot: &JurisdictionSnapshot) -> Result<AuthorityInstrument, JurisdictionError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-196 `src/jurisdiction/authority/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-197 `src/jurisdiction/compatibility/mapping.rs` | `pub fn map_legacy_jurisdiction(code: &str, snapshot: &JurisdictionSnapshot) -> Result<MappingEvidence, JurisdictionError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-198 `src/jurisdiction/compatibility/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-199 `src/jurisdiction/identity/authority.rs` | `pub fn resolve_authority(id: &AuthorityId, snapshot: &JurisdictionSnapshot) -> Result<AuthorityIdentity, JurisdictionError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-200 `src/jurisdiction/identity/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-201 `src/jurisdiction/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-202 `src/jurisdiction/registry/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-203 `src/jurisdiction/registry/validation.rs` | `pub fn validate_registry(snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<(), JurisdictionError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-204 `src/jurisdiction/territory/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-205 `src/jurisdiction/territory/relationships.rs` | `pub fn territorial_relationships(id: &TerritoryId, cutoff: &ReferenceCutoff, snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<Vec<TerritorialRelationship>, JurisdictionError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-206 `src/jurisdiction/validity/bitemporal.rs` | `pub fn select_claims(cutoff: &ReferenceCutoff, snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<ClaimSelection, JurisdictionError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-207 `src/jurisdiction/validity/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-208 `src/classification/codes/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-209 `src/classification/codes/validation.rs` | `pub fn validate_code(code: &str, scheme: &SchemeEdition, budget: &mut WorkBudget) -> Result<ConceptId, ClassificationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-210 `src/classification/concepts/hierarchy.rs` | `pub fn ancestors(id: &ConceptId, graph: &HierarchySnapshot, budget: &mut WorkBudget) -> Result<Vec<ConceptId>, ClassificationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-211 `src/classification/concepts/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-212 `src/classification/extensions/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-213 `src/classification/extensions/namespaces.rs` | `pub fn validate_namespace(ns: &NamespaceClaim, snapshot: &SchemeSnapshot) -> Result<(), ClassificationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-214 `src/classification/history/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-215 `src/classification/history/retirement.rs` | `pub fn retirement(id: &ConceptId, cutoff: &ReferenceCutoff, snapshot: &SchemeSnapshot) -> Result<RetirementEvidence, ClassificationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-216 `src/classification/labels/localisation.rs` | `pub fn label(id: &ConceptId, locale: &LocaleId, snapshot: &SchemeSnapshot) -> Result<LabelEvidence, ClassificationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-217 `src/classification/labels/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-218 `src/classification/mappings/crosswalk.rs` | `pub fn crosswalk(source: &ConceptId, target: &SchemeEditionId, snapshot: &CrosswalkSnapshot, budget: &mut WorkBudget) -> Result<Vec<MappingClaim>, ClassificationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-219 `src/classification/mappings/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-220 `src/classification/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-221 `src/classification/schemes/identity.rs` | `pub fn resolve_scheme(id: &SchemeEditionId, snapshot: &SchemeSnapshot) -> Result<SchemeEdition, ClassificationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-222 `src/classification/schemes/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-223 `src/standards/adoption/jurisdiction.rs` | `pub fn adoption(context: &ApplicabilityContext, cutoff: &ReferenceCutoff, snapshot: &StandardsSnapshot, budget: &mut WorkBudget) -> Result<Vec<AdoptionClaim>, StandardsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-224 `src/standards/adoption/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-225 `src/standards/editions/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-226 `src/standards/editions/validity.rs` | `pub fn validity(edition: &StandardEdition, cutoff: &ReferenceCutoff) -> Result<ValidityEvidence, StandardsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-227 `src/standards/identity/issuers.rs` | `pub fn resolve_issuer(id: &IssuerId, snapshot: &StandardsSnapshot) -> Result<IssuerReference, StandardsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-228 `src/standards/identity/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-229 `src/standards/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-230 `src/standards/policy/evidence.rs` | `pub fn policy_evidence(requirement: &ProvisionRef, context: &ApplicabilityContext, snapshot: &StandardsSnapshot) -> Result<PolicyEvidence, StandardsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-231 `src/standards/policy/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-232 `src/standards/provisions/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-233 `src/standards/provisions/references.rs` | `pub fn resolve_provision(reference: &ProvisionRef, snapshot: &StandardsSnapshot) -> Result<Provision, StandardsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-234 `src/standards/registry/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-235 `src/standards/registry/validation.rs` | `pub fn validate_registry(snapshot: &StandardsSnapshot, budget: &mut WorkBudget) -> Result<(), StandardsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-236 `src/standards/relationships/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-237 `src/standards/relationships/supersession.rs` | `pub fn supersession(reference: &ProvisionRef, snapshot: &StandardsSnapshot, budget: &mut WorkBudget) -> Result<Vec<SupersessionClaim>, StandardsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-238 `src/internationalisation/compatibility/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-239 `src/internationalisation/compatibility/versions.rs` | `pub fn locale_compatibility(from: &LocaleEditionId, to: &LocaleEditionId, snapshot: &LocaleSnapshot) -> Result<CompatibilityEvidence, LocaleError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-240 `src/internationalisation/currency/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-241 `src/internationalisation/currency/presentation.rs` | `pub fn format_currency(amount: &CurrencyAmount, policy: &PresentationPolicy, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<String, LocaleError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-242 `src/internationalisation/dates/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-243 `src/internationalisation/dates/presentation.rs` | `pub fn format_date(date: &CivilDate, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<String, LocaleError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-244 `src/internationalisation/locale/identity.rs` | `pub fn resolve_locale(id: &LocaleEditionId, snapshot: &LocaleSnapshot) -> Result<LocaleEdition, LocaleError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-245 `src/internationalisation/locale/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-246 `src/internationalisation/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-247 `src/internationalisation/numbers/formatting.rs` | `pub fn format_decimal(value: &Decimal, policy: &PresentationPolicy, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<String, LocaleError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-248 `src/internationalisation/numbers/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-249 `src/internationalisation/numbers/parsing.rs` | `pub fn parse_decimal_local(text: &str, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<Decimal, LocaleError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-250 `src/internationalisation/text/direction.rs` | `pub fn text_direction(locale: &LocaleEdition) -> TextDirection;` | Candidate tokens indexed; provider and compilation pending |
| FC-251 `src/internationalisation/text/messages.rs` | `pub fn render_message(template: &MessageTemplate, args: &MessageArguments, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<String, LocaleError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-252 `src/internationalisation/text/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-253 `src/commodities/delivery/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-254 `src/commodities/delivery/reference.rs` | `pub fn delivery_reference(id: &DeliveryReferenceId, snapshot: &CommoditySnapshot) -> Result<DeliveryReference, CommodityError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-255 `src/commodities/grades/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-256 `src/commodities/grades/specifications.rs` | `pub fn grade_spec(id: &GradeId, snapshot: &CommoditySnapshot) -> Result<GradeSpecification, CommodityError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-257 `src/commodities/history/mapping.rs` | `pub fn historical_mapping(id: &CommodityId, cutoff: &ReferenceCutoff, snapshot: &CommoditySnapshot) -> Result<Vec<CommodityMapping>, CommodityError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-258 `src/commodities/history/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-259 `src/commodities/identity/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-260 `src/commodities/identity/registry.rs` | `pub fn resolve_commodity(id: &CommodityId, snapshot: &CommoditySnapshot) -> Result<CommodityDefinition, CommodityError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-261 `src/commodities/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-262 `src/commodities/pricing/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-263 `src/commodities/pricing/reference.rs` | `pub fn pricing_reference(id: &PricingReferenceId, snapshot: &CommoditySnapshot) -> Result<PricingReference, CommodityError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-264 `src/commodities/quality/evidence.rs` | `pub fn validate_quality(evidence: &QualityEvidence, grade: &GradeSpecification, budget: &mut WorkBudget) -> Result<QualityAssessment, CommodityError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-265 `src/commodities/quality/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-266 `src/commodities/quantity/basis.rs` | `pub fn convert_basis(quantity: &Quantity, evidence: &BasisEvidence, budget: &mut WorkBudget) -> Result<Quantity, CommodityError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-267 `src/commodities/quantity/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-268 `src/contracts/amendments/lineage.rs` | `pub fn validate_lineage(revision: &ContractRevision, snapshot: &ContractSnapshot, budget: &mut WorkBudget) -> Result<(), ContractError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-269 `src/contracts/amendments/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-270 `src/contracts/evidence/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-271 `src/contracts/evidence/validation.rs` | `pub fn validate_evidence(evidence: &ContractEvidence, revision: &ContractRevision, budget: &mut WorkBudget) -> Result<EvidenceAssessment, ContractError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-272 `src/contracts/identity/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-273 `src/contracts/identity/revisions.rs` | `pub fn resolve_revision(id: &ContractRevisionId, snapshot: &ContractSnapshot, budget: &mut WorkBudget) -> Result<ContractRevision, ContractError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-274 `src/contracts/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-275 `src/contracts/terms/consideration.rs` | `pub fn consideration(terms: &ContractTerms, budget: &mut WorkBudget) -> Result<Vec<ConsiderationTerm>, ContractError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-276 `src/contracts/terms/contingencies.rs` | `pub fn contingencies(terms: &ContractTerms, budget: &mut WorkBudget) -> Result<Vec<Condition>, ContractError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-277 `src/contracts/terms/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-278 `src/contracts/terms/rights.rs` | `pub fn rights(terms: &ContractTerms, budget: &mut WorkBudget) -> Result<Vec<RightReference>, ContractError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-279 `src/contracts/terms/schedules.rs` | `pub fn schedule(terms: &ContractTerms, calendar: &CalendarEdition, budget: &mut WorkBudget) -> Result<Vec<ScheduledObligation>, ContractError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-280 `src/financial_instruments/classification/evidence.rs` | `pub fn classification_evidence(instrument: &InstrumentDefinition, scheme: &SchemeEdition, budget: &mut WorkBudget) -> Result<ClassificationEvidence, InstrumentError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-281 `src/financial_instruments/classification/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-282 `src/financial_instruments/history/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-283 `src/financial_instruments/history/revisions.rs` | `pub fn resolve_revision(id: &InstrumentRevisionId, snapshot: &InstrumentSnapshot, budget: &mut WorkBudget) -> Result<InstrumentRevision, InstrumentError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-284 `src/financial_instruments/identity/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-285 `src/financial_instruments/identity/registry.rs` | `pub fn resolve_instrument(id: &InstrumentId, snapshot: &InstrumentSnapshot, budget: &mut WorkBudget) -> Result<InstrumentDefinition, InstrumentError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-286 `src/financial_instruments/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-287 `src/financial_instruments/terms/cash_flows.rs` | `pub fn cash_flows(terms: &InstrumentTerms, context: &PayoffContext, budget: &mut WorkBudget) -> Result<Vec<ContractualCashFlow>, InstrumentError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-288 `src/financial_instruments/terms/collective.rs` | `pub fn collective_terms(terms: &CollectiveTerms, budget: &mut WorkBudget) -> Result<ParticipationTerms, InstrumentError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-289 `src/financial_instruments/terms/contingent.rs` | `pub fn contingent_payoff(terms: &ContingentTerms, evidence: &ConditionEvidence, budget: &mut WorkBudget) -> Result<PayoffOutcome, InstrumentError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-290 `src/financial_instruments/terms/debt.rs` | `pub fn debt_schedule(terms: &DebtTerms, calendar: &CalendarEdition, budget: &mut WorkBudget) -> Result<Vec<ContractualCashFlow>, InstrumentError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-291 `src/financial_instruments/terms/derivatives.rs` | `pub fn derivative_payoff(terms: &DerivativeTerms, observation: &QualifiedObservation, budget: &mut WorkBudget) -> Result<PayoffOutcome, InstrumentError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-292 `src/financial_instruments/terms/equity.rs` | `pub fn equity_rights(terms: &EquityTerms, budget: &mut WorkBudget) -> Result<EquityRights, InstrumentError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-293 `src/financial_instruments/terms/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-294 `src/economic_events/effects/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-295 `src/economic_events/effects/references.rs` | `pub fn validate_effect_refs(event: &EconomicOccurrence, refs: &[EffectReference], budget: &mut WorkBudget) -> Result<(), EventError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-296 `src/economic_events/evidence/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-297 `src/economic_events/evidence/provenance.rs` | `pub fn validate_provenance(event: &EconomicOccurrence, evidence: &OccurrenceEvidence, budget: &mut WorkBudget) -> Result<EvidenceAssessment, EventError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-298 `src/economic_events/facts/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-299 `src/economic_events/facts/resources.rs` | `pub fn validate_resources(facts: &[ResourceFact], budget: &mut WorkBudget) -> Result<(), EventError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-300 `src/economic_events/identity/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-301 `src/economic_events/identity/occurrence.rs` | `pub fn validate_occurrence(event: &EconomicOccurrence, budget: &mut WorkBudget) -> Result<OccurrenceId, EventError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-302 `src/economic_events/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-303 `src/economic_events/relationships/causality.rs` | `pub fn validate_causality(graph: &CausalGraph, budget: &mut WorkBudget) -> Result<(), EventError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-304 `src/economic_events/relationships/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-305 `src/economic_events/taxonomy/kinds.rs` | `pub fn resolve_kind(id: &EventKindId, snapshot: &EventTaxonomy, budget: &mut WorkBudget) -> Result<EventKind, EventError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-306 `src/economic_events/taxonomy/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-307 `src/economic_events/temporal/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-308 `src/economic_events/temporal/occurrence.rs` | `pub fn validate_occurrence_time(time: &OccurrenceTime, budget: &mut WorkBudget) -> Result<OccurrenceTime, EventError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-309 `src/financial_math/cash_flows/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-310 `src/financial_math/cash_flows/present_value.rs` | `pub fn present_value(flows: &[DatedCashFlow], curve: &DiscountCurve, context: &FinancialMathContext, budget: &mut WorkBudget) -> Result<Bounded<Money>, FinancialMathError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-311 `src/financial_math/curves/interpolation.rs` | `pub fn interpolate_discount(curve: &DiscountCurve, date: &CivilDate, policy: &InterpolationPolicy, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, FinancialMathError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-312 `src/financial_math/curves/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-313 `src/financial_math/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-314 `src/financial_math/rates/conventions.rs` | `pub fn convert_rate(rate: &QualifiedRate, target: &RateConvention, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, FinancialMathError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-315 `src/financial_math/rates/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-316 `src/financial_math/results/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-317 `src/financial_math/results/quantisation.rs` | `pub fn quantise_result(value: &Bounded<Money>, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, FinancialMathError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-318 `src/financial_math/schedules/amortisation.rs` | `pub fn amortise(terms: &LoanTerms, calendar: &CalendarEdition, context: &FinancialMathContext, budget: &mut WorkBudget) -> Result<AmortisationSchedule, FinancialMathError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-319 `src/financial_math/schedules/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-320 `src/financial_math/sensitivity/derivatives.rs` | `pub fn sensitivity(model: &FinancialModel, point: &ParameterPoint, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<SensitivityResult, FinancialMathError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-321 `src/financial_math/sensitivity/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-322 `src/financial_math/solvers/irr.rs` | `pub fn internal_rates_of_return(flows: &[DatedCashFlow], policy: &RootSelectionPolicy, budget: &mut WorkBudget) -> Result<RootSet, FinancialMathError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-323 `src/financial_math/solvers/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-324 `src/financial_math/time_value/discounting.rs` | `pub fn discount_factor(rate: &QualifiedRate, interval: &DateInterval, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, FinancialMathError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-325 `src/financial_math/time_value/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-326 `src/statistics/aggregation/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-327 `src/statistics/aggregation/scenarios.rs` | `pub fn aggregate_scenarios(scenarios: &[WeightedScenario], precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, StatisticsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-328 `src/statistics/descriptive/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-329 `src/statistics/descriptive/moments.rs` | `pub fn moments(sample: &[Decimal], policy: &MomentPolicy, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<MomentEstimate, StatisticsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-330 `src/statistics/distributions/continuous.rs` | `pub fn survival_probability(distribution: &ContinuousDistribution, value: &Decimal, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Probability>, StatisticsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-331 `src/statistics/distributions/discrete.rs` | `pub fn discrete_probability(distribution: &DiscreteDistribution, outcome: &Integer, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Probability>, StatisticsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-332 `src/statistics/distributions/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-333 `src/statistics/estimation/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-334 `src/statistics/estimation/regression.rs` | `pub fn regress(design: &DesignMatrix, response: &[Decimal], policy: &RegressionPolicy, budget: &mut WorkBudget) -> Result<RegressionResult, StatisticsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-335 `src/statistics/forecasting/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-336 `src/statistics/forecasting/time_series.rs` | `pub fn forecast(series: &QualifiedSeries, model: &ForecastModel, horizon: &ForecastHorizon, budget: &mut WorkBudget) -> Result<ForecastResult, StatisticsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-337 `src/statistics/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-338 `src/statistics/probability/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-339 `src/statistics/probability/weights.rs` | `pub fn validate_weights(weights: &[Rational], policy: &WeightPolicy, budget: &mut WorkBudget) -> Result<ProbabilityWeights, StatisticsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-340 `src/statistics/ranking/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-341 `src/statistics/ranking/quantiles.rs` | `pub fn quantile(sample: &[Decimal], probability: &Probability, convention: &QuantileConvention, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, StatisticsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-342 `src/statistics/sampling/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-343 `src/statistics/sampling/reproducibility.rs` | `pub fn sample_reproducibly(distribution: &Distribution, plan: &SamplingPlan, source: &mut impl RandomSource, budget: &mut WorkBudget) -> Result<SampleResult, StatisticsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-344 `src/statistics/uncertainty/intervals.rs` | `pub fn confidence_interval(estimate: &Estimate, method: &IntervalMethod, level: &Probability, budget: &mut WorkBudget) -> Result<ConfidenceInterval, StatisticsError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-345 `src/statistics/uncertainty/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-346 `src/actuarial/annuities/life_contingent.rs` | `pub fn life_annuity(terms: &AnnuityTerms, survival: &SurvivalProjection, curve: &DiscountCurve, budget: &mut WorkBudget) -> Result<Bounded<Money>, ActuarialError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-347 `src/actuarial/annuities/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-348 `src/actuarial/assumptions/editions.rs` | `pub fn resolve_assumptions(id: &AssumptionEditionId, snapshot: &AssumptionSnapshot, budget: &mut WorkBudget) -> Result<AssumptionEdition, ActuarialError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-349 `src/actuarial/assumptions/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-350 `src/actuarial/cash_flows/contingencies.rs` | `pub fn contingent_cash_flows(terms: &ContingentTerms, projection: &SurvivalProjection, budget: &mut WorkBudget) -> Result<ExpectedCashFlows, ActuarialError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-351 `src/actuarial/cash_flows/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-352 `src/actuarial/experience/assumption_changes.rs` | `pub fn compare_assumptions(old: &AssumptionEdition, new: &AssumptionEdition, budget: &mut WorkBudget) -> Result<AssumptionChangeSet, ActuarialError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-353 `src/actuarial/experience/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-354 `src/actuarial/life_tables/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-355 `src/actuarial/life_tables/validation.rs` | `pub fn validate_life_table(table: &LifeTable, policy: &LifeTablePolicy, budget: &mut WorkBudget) -> Result<QualifiedLifeTable, ActuarialError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-356 `src/actuarial/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-357 `src/actuarial/models/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-358 `src/actuarial/models/projection.rs` | `pub fn project_survival(table: &QualifiedLifeTable, assumptions: &AssumptionEdition, interval: &ProjectionInterval, budget: &mut WorkBudget) -> Result<SurvivalProjection, ActuarialError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-359 `src/actuarial/results/assurance.rs` | `pub fn assure_result(result: &ActuarialResult, requirements: &AssuranceRequirements, budget: &mut WorkBudget) -> Result<AssuranceEvidence, ActuarialError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-360 `src/actuarial/results/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-361 `src/actuarial/survival/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-362 `src/actuarial/survival/transitions.rs` | `pub fn transition(state: &SurvivalState, decrements: &QualifiedDecrements, budget: &mut WorkBudget) -> Result<SurvivalState, ActuarialError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-363 `src/market_data/curves/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-364 `src/market_data/curves/observations.rs` | `pub fn curve_observations(snapshot: &MarketSnapshot, query: &CurveQuery, budget: &mut WorkBudget) -> Result<CurveObservations, MarketDataError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-365 `src/market_data/datasets/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-366 `src/market_data/datasets/portability.rs` | `pub fn export_dataset(snapshot: &MarketSnapshot, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<PortableDataset, MarketDataError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-367 `src/market_data/exchange_rates/authority.rs` | `pub fn qualify_rate(quote: &FxQuote, policy: &RateAuthorityPolicy, budget: &mut WorkBudget) -> Result<QualifiedRate, MarketDataError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-368 `src/market_data/exchange_rates/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-369 `src/market_data/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-370 `src/market_data/observations/identity.rs` | `pub fn observation_identity(observation: &Observation, budget: &mut WorkBudget) -> Result<ObservationId, MarketDataError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-371 `src/market_data/observations/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-372 `src/market_data/observations/time.rs` | `pub fn validate_times(times: &ObservationTimes, cutoff: &ReferenceCutoff, budget: &mut WorkBudget) -> Result<QualifiedTimes, MarketDataError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-373 `src/market_data/quality/eligibility.rs` | `pub fn assess_eligibility(observation: &Observation, policy: &QualityPolicy, budget: &mut WorkBudget) -> Result<EligibilityEvidence, MarketDataError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-374 `src/market_data/quality/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-375 `src/market_data/quotes/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-376 `src/market_data/quotes/normalisation.rs` | `pub fn normalise_quote(quote: &RawQuote, convention: &QuoteConvention, budget: &mut WorkBudget) -> Result<NormalisedQuote, MarketDataError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-377 `src/market_data/selection/evidence.rs` | `pub fn select_observation(snapshot: &MarketSnapshot, query: &ObservationQuery, policy: &SelectionPolicy, budget: &mut WorkBudget) -> Result<SelectionEvidence, MarketDataError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-378 `src/market_data/selection/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-379 `src/market_data/series/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-380 `src/market_data/series/revisions.rs` | `pub fn validate_revisions(series: &ObservationSeries, budget: &mut WorkBudget) -> Result<QualifiedSeries, MarketDataError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-381 `src/valuation/approaches/cost.rs` | `pub fn cost_approach(inputs: &CostInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-382 `src/valuation/approaches/income.rs` | `pub fn income_approach(inputs: &IncomeInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-383 `src/valuation/approaches/market.rs` | `pub fn market_approach(inputs: &ComparableInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-384 `src/valuation/approaches/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-385 `src/valuation/history/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-386 `src/valuation/history/reproduction.rs` | `pub fn reproduce_measurement(record: &MeasurementRecord, snapshot: &ValuationSnapshot, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-387 `src/valuation/inputs/evidence.rs` | `pub fn qualify_inputs(inputs: &ValuationInputs, policy: &InputPolicy, budget: &mut WorkBudget) -> Result<QualifiedValuationInputs, ValuationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-388 `src/valuation/inputs/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-389 `src/valuation/measurement/hierarchy.rs` | `pub fn classify_hierarchy(inputs: &QualifiedValuationInputs, policy: &HierarchyPolicy, budget: &mut WorkBudget) -> Result<HierarchyEvidence, ValuationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-390 `src/valuation/measurement/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-391 `src/valuation/measurement/recoverable.rs` | `pub fn recoverable_amount(inputs: &RecoverabilityInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-392 `src/valuation/methods/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-393 `src/valuation/methods/registry.rs` | `pub fn resolve_method(id: &MethodEditionId, registry: &MethodRegistry, budget: &mut WorkBudget) -> Result<MethodDescriptor, ValuationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-394 `src/valuation/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-395 `src/valuation/pricing/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-396 `src/valuation/pricing/options.rs` | `pub fn price_option(terms: &DerivativeTerms, inputs: &OptionInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-397 `src/valuation/results/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-398 `src/valuation/results/quantisation.rs` | `pub fn quantise_measurement(result: &MeasurementResult, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, ValuationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-399 `src/valuation/uncertainty/mod.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-400 `src/valuation/uncertainty/sensitivity.rs` | `pub fn measure_sensitivity(model: &QualifiedValuationModel, scenario: &ParameterScenario, context: &ValuationContext, budget: &mut WorkBudget) -> Result<SensitivityResult, ValuationError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-401 `COMMON-DESIGN.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-402 `Cargo.toml` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-403 `benches/accumulation.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-404 `benches/allocation.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-405 `benches/encoding.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-406 `benches/hashing.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-407 `benches/identifiers.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-408 `benches/monetary.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-409 `benches/numerical.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-410 `conformance/PORTABLE-CONFORMANCE.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-411 `examples/exact_money.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-412 `specifications/CANONICAL-ENCODING.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-413 `specifications/EXACT-NUMERIC-SEMANTICS.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-414 `specifications/MONETARY-SEMANTICS.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-415 `specifications/RESOURCE-AND-FAILURE-MODEL.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-416 `test_vectors/arithmetic/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-417 `test_vectors/compatibility/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-418 `test_vectors/cryptographic/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-419 `test_vectors/manifest.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-420 `test_vectors/monetary/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-421 `test_vectors/temporal/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-422 `tests/allocation/cases.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-423 `tests/arithmetic/cases.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-424 `tests/compatibility/cases.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-425 `tests/concurrency/cases.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-426 `tests/conformance.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-427 `tests/conformance/cases.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-428 `tests/cross_component.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-429 `tests/cryptography/cases.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-430 `tests/determinism/cases.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-431 `tests/encoding/cases.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-432 `tests/identifiers/cases.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-433 `tests/monetary/cases.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-434 `tests/precision/cases.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-435 `tests/properties/cases.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-436 `tests/resource_limits/cases.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-437 `tests/secret.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-438 `tests/specialists.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-439 `tests/temporal/cases.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-440 `specifications/currency/IDENTITY-AND-DENOMINATION.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-441 `test_vectors/currency/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-442 `tests/currency/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-443 `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-444 `test_vectors/financial_instruments/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-445 `tests/financial_instruments/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-446 `specifications/units/DIMENSIONAL-ALGEBRA.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-447 `test_vectors/units/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-448 `tests/units/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-449 `specifications/commodities/REFERENCE-SEMANTICS.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-450 `test_vectors/commodities/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-451 `tests/commodities/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-452 `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-453 `test_vectors/jurisdiction/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-454 `tests/jurisdiction/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-455 `specifications/calendar/TEMPORAL-CONVENTIONS.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-456 `test_vectors/calendar/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-457 `tests/calendar/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-458 `specifications/classification/SCHEME-SEMANTICS.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-459 `test_vectors/classification/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-460 `tests/classification/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-461 `specifications/standards/EDITION-AND-ADOPTION.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-462 `test_vectors/standards/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-463 `tests/standards/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-464 `specifications/market_data/OBSERVATION-PROVENANCE.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-465 `test_vectors/market_data/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-466 `tests/market_data/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-467 `specifications/valuation/MEASUREMENT-MODELS.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-468 `test_vectors/valuation/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-469 `tests/valuation/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-470 `specifications/financial_math/FINANCIAL-MODELS.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-471 `test_vectors/financial_math/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-472 `tests/financial_math/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-473 `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-474 `test_vectors/actuarial/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-475 `tests/actuarial/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-476 `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-477 `test_vectors/economic_events/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-478 `tests/economic_events/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-479 `specifications/contracts/TERM-SEMANTICS.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-480 `test_vectors/contracts/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-481 `tests/contracts/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-482 `specifications/statistics/STATISTICAL-MODELS.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-483 `test_vectors/statistics/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-484 `tests/statistics/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-485 `specifications/internationalisation/PRESENTATION.md` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-486 `test_vectors/internationalisation/vectors.json` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| FC-487 `tests/internationalisation/contracts.rs` | No declaration extracted | Manual review: assembly, artifact or unparsed declaration; no binding inferred |
| Proposed `src/numeric/differentiation/gradient.rs` | `pub fn gradient(f: &dyn MultivariateFunction, x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<BoundedVector, NumericError>;` | Candidate tokens indexed; provider and compilation pending |
| Proposed `src/numeric/differentiation/hessian.rs` | `pub fn hessian(f: &dyn MultivariateFunction, x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<BoundedMatrix, NumericError>;` | Candidate tokens indexed; provider and compilation pending |
| Proposed `src/numeric/differentiation/jacobian.rs` | `pub fn jacobian(f: &dyn VectorFunction, x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<BoundedMatrix, NumericError>;` | Candidate tokens indexed; provider and compilation pending |
| Proposed `src/numeric/differentiation/scalar.rs` | `pub fn differentiate(f: &dyn ScalarFunction, x: &Decimal, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, NumericError>;` | Candidate tokens indexed; provider and compilation pending |
| Proposed `src/numeric/linear_algebra/decomposition.rs` | `pub fn decompose(a: &Matrix, method: &DecompositionMethod, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Decomposition, NumericError>;` | Candidate tokens indexed; provider and compilation pending |
| Proposed `src/numeric/linear_algebra/matrix.rs` | `pub fn multiply(a: &Matrix, b: &Matrix, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<BoundedMatrix, NumericError>;` | Candidate tokens indexed; provider and compilation pending |
| Proposed `src/numeric/linear_algebra/shape.rs` | `pub fn validate_shape(rows: usize, cols: usize, len: usize, budget: &mut WorkBudget) -> Result<MatrixShape, NumericError>;` | Candidate tokens indexed; provider and compilation pending |
| Proposed `src/numeric/linear_algebra/solve.rs` | `pub fn solve(a: &Matrix, b: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<LinearSolution, NumericError>;` | Candidate tokens indexed; provider and compilation pending |
| Proposed `src/numeric/optimisation/constraints.rs` | `pub fn assess_constraints(constraints: &[Constraint], x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Feasibility, NumericError>;` | Candidate tokens indexed; provider and compilation pending |
| Proposed `src/numeric/optimisation/objective.rs` | `pub fn evaluate_objective(f: &dyn Objective, x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, NumericError>;` | Candidate tokens indexed; provider and compilation pending |
| Proposed `src/numeric/optimisation/termination.rs` | `pub fn assess_termination(state: &OptimisationState, policy: &TerminationPolicy, budget: &mut WorkBudget) -> Result<TerminationDecision, NumericError>;` | Candidate tokens indexed; provider and compilation pending |

## Required decisions

Unify Enclosure and Bounded without discarding interval semantics; vector and matrix bounds must preserve shape and component or norm guarantees. Share ScalarFunction only after evaluating object safety, domain and derivative capability. Keep Money identity; CurrencyAmount must qualify currency rather than replace arithmetic. All constructors and decoding enforce identical invariants. Resolve resource and error ownership before compilation. Optimisation driver remains open. Lexical matches do not establish type equivalence or dependency admission.

Proposed `src/numeric/differentiation/mod.rs`: assembly only; reexport binding pending.

Proposed `src/numeric/linear_algebra/mod.rs`: assembly only; reexport binding pending.

Proposed `src/numeric/optimisation/mod.rs`: assembly only; reexport binding pending.


## Batch 148 — Numerical type binding decisions

Sixteen binding groups and sixteen specialist consumption boundaries documented in `assurance/NUMERICAL-TYPE-BINDING-DECISIONS.md`. Fresh root export evidence. Scale proposed at FC-014; Enclosure preferred; Quantity and Probability assembly ownership blockers explicitly retained. No new IDs, edges, implementation or gate closure.
