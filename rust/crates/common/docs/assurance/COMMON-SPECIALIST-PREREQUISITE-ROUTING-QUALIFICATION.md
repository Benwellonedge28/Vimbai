# Batch 219 — Specialist prerequisite routing qualification

Archive-only reconciliation of Batch 218 against G3 and Batch 142. No new dependency edges, source inspection, implementation or gate closure. Candidate providers remain unadmitted. Accounting independent; Ledger Core and Common architecture unchanged.

## currency

Existing conformance triplet: FC-440, FC-441, FC-442. 7 G3 source-consumer routes located.

- FC-160 `src/currency/conversion/rates.rs`: numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs. Assessment: `INDIVIDUAL-NUMERICAL-PREREQUISITE-QUALIFICATION.md`. Schedule: 2 / 9 (baseline / hypothetical wave). Binding remains open.
- FC-161 `src/currency/conversion/redenomination.rs`: numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs. Assessment: `INDIVIDUAL-NUMERICAL-PREREQUISITE-QUALIFICATION.md`. Schedule: 2 / 9 (baseline / hypothetical wave). Binding remains open.
- FC-162 `src/currency/conversion/rounding.rs`: numeric/rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs. Assessment: `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`. Schedule: 1 / 9 (baseline / hypothetical wave). Binding remains open.
- FC-162 `src/currency/conversion/rounding.rs`: monetary/conversion → provider candidate: FC-124 src/monetary/conversion/mod.rs. Assessment: `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`. Schedule: 1 / 9 (baseline / hypothetical wave). Binding remains open.
- FC-164 `src/currency/denomination/subdivision.rs`: numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs. Assessment: `INDIVIDUAL-NUMERICAL-PREREQUISITE-QUALIFICATION.md`. Schedule: 2 / 9 (baseline / hypothetical wave). Binding remains open.
- FC-166 `src/currency/identity/registry.rs`: primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-IDENTITY-TEMPORAL-PREREQUISITE-QUALIFICATION.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.
- FC-166 `src/currency/identity/registry.rs`: temporal → provider candidate: FC-142 src/temporal/mod.rs. Assessment: `INDIVIDUAL-IDENTITY-TEMPORAL-PREREQUISITE-QUALIFICATION.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## financial_instruments

Existing conformance triplet: FC-443, FC-444, FC-445. 14 G3 source-consumer routes located.

- FC-280 `src/financial_instruments/classification/evidence.rs`: Classification → provider candidate: FC-220 src/classification/mod.rs. Assessment: `INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 2 / 10 (baseline / hypothetical wave). Binding remains open.
- FC-285 `src/financial_instruments/identity/registry.rs`: Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 5 (baseline / hypothetical wave). Binding remains open.
- FC-287 `src/financial_instruments/terms/cash_flows.rs`: Contracts → provider candidate: FC-274 src/contracts/mod.rs. Assessment: `INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 16 (baseline / hypothetical wave). Binding remains open.
- FC-287 `src/financial_instruments/terms/cash_flows.rs`: Calendar → provider candidate: FC-190 src/calendar/mod.rs. Assessment: `INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 16 (baseline / hypothetical wave). Binding remains open.
- FC-287 `src/financial_instruments/terms/cash_flows.rs`: Common Money → provider candidate: FC-125 src/monetary/mod.rs. Assessment: `INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 16 (baseline / hypothetical wave). Binding remains open.
- FC-288 `src/financial_instruments/terms/collective.rs`: Contracts → provider candidate: FC-274 src/contracts/mod.rs. Assessment: `INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 2 / 16 (baseline / hypothetical wave). Binding remains open.
- FC-289 `src/financial_instruments/terms/contingent.rs`: Contracts → provider candidate: FC-274 src/contracts/mod.rs. Assessment: `INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 16 (baseline / hypothetical wave). Binding remains open.
- FC-289 `src/financial_instruments/terms/contingent.rs`: Common Money → provider candidate: FC-125 src/monetary/mod.rs. Assessment: `INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 16 (baseline / hypothetical wave). Binding remains open.
- FC-290 `src/financial_instruments/terms/debt.rs`: Contracts → provider candidate: FC-274 src/contracts/mod.rs. Assessment: `INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 16 (baseline / hypothetical wave). Binding remains open.
- FC-290 `src/financial_instruments/terms/debt.rs`: Calendar → provider candidate: FC-190 src/calendar/mod.rs. Assessment: `INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 16 (baseline / hypothetical wave). Binding remains open.
- FC-290 `src/financial_instruments/terms/debt.rs`: Financial Mathematics → owner review: Exact interface or artifact binding required. Assessment: `INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 16 (baseline / hypothetical wave). Binding remains open.
- FC-291 `src/financial_instruments/terms/derivatives.rs`: Contracts → provider candidate: FC-274 src/contracts/mod.rs. Assessment: `INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 16 (baseline / hypothetical wave). Binding remains open.
- FC-291 `src/financial_instruments/terms/derivatives.rs`: Common numeric → provider candidate: FC-132 src/numeric/mod.rs. Assessment: `INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 16 (baseline / hypothetical wave). Binding remains open.
- FC-292 `src/financial_instruments/terms/equity.rs`: Contracts → provider candidate: FC-274 src/contracts/mod.rs. Assessment: `INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 2 / 16 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## units

Existing conformance triplet: FC-446, FC-447, FC-448. 7 G3 source-consumer routes located.

- FC-168 `src/units/conversion/affine.rs`: numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs. Assessment: `INDIVIDUAL-NUMERICAL-PREREQUISITE-QUALIFICATION.md`. Schedule: 3 / 10 (baseline / hypothetical wave). Binding remains open.
- FC-169 `src/units/conversion/contextual.rs`: numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs. Assessment: `INDIVIDUAL-NUMERICAL-PREREQUISITE-QUALIFICATION.md`. Schedule: 2 / 9 (baseline / hypothetical wave). Binding remains open.
- FC-170 `src/units/conversion/linear.rs`: numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs. Assessment: `INDIVIDUAL-NUMERICAL-PREREQUISITE-QUALIFICATION.md`. Schedule: 3 / 10 (baseline / hypothetical wave). Binding remains open.
- FC-172 `src/units/dimensions/algebra.rs`: numeric/integer → provider candidate: FC-131 src/numeric/integer/mod.rs. Assessment: `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.
- FC-172 `src/units/dimensions/algebra.rs`: primitives → provider candidate: FC-136 src/primitives/mod.rs. Assessment: `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.
- FC-175 `src/units/identity/registry.rs`: primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-IDENTITY-TEMPORAL-PREREQUISITE-QUALIFICATION.md`. Schedule: 2 / 9 (baseline / hypothetical wave). Binding remains open.
- FC-177 `src/units/quantities/allocation.rs`: monetary/allocation or shared numeric allocation after qualification → owner review: Exact interface or artifact binding required. Assessment: `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`. Schedule: 2 / 9 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## commodities

Existing conformance triplet: FC-449, FC-450, FC-451. 7 G3 source-consumer routes located.

- FC-254 `src/commodities/delivery/reference.rs`: Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.
- FC-254 `src/commodities/delivery/reference.rs`: temporal → provider candidate: FC-142 src/temporal/mod.rs. Assessment: `INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.
- FC-256 `src/commodities/grades/specifications.rs`: Units → provider candidate: FC-176 src/units/mod.rs. Assessment: `INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`. Schedule: 2 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-260 `src/commodities/identity/registry.rs`: Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`. Schedule: 1 / 5 (baseline / hypothetical wave). Binding remains open.
- FC-264 `src/commodities/quality/evidence.rs`: Units → provider candidate: FC-176 src/units/mod.rs. Assessment: `INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`. Schedule: 3 / 14 (baseline / hypothetical wave). Binding remains open.
- FC-266 `src/commodities/quantity/basis.rs`: Units → provider candidate: FC-176 src/units/mod.rs. Assessment: `INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`. Schedule: 1 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-266 `src/commodities/quantity/basis.rs`: Common numeric → provider candidate: FC-132 src/numeric/mod.rs. Assessment: `INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`. Schedule: 1 / 13 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## jurisdiction

Existing conformance triplet: FC-452, FC-453, FC-454. 3 G3 source-consumer routes located.

- FC-199 `src/jurisdiction/identity/authority.rs`: Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-JURISDICTION-CLASSIFICATION-STANDARDS-PREREQUISITES.md`. Schedule: 1 / 5 (baseline / hypothetical wave). Binding remains open.
- FC-205 `src/jurisdiction/territory/relationships.rs`: Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-JURISDICTION-CLASSIFICATION-STANDARDS-PREREQUISITES.md`. Schedule: 2 / 9 (baseline / hypothetical wave). Binding remains open.
- FC-206 `src/jurisdiction/validity/bitemporal.rs`: Common temporal → provider candidate: FC-142 src/temporal/mod.rs. Assessment: `INDIVIDUAL-JURISDICTION-CLASSIFICATION-STANDARDS-PREREQUISITES.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## calendar

Existing conformance triplet: FC-455, FC-456, FC-457. 3 G3 source-consumer routes located.

- FC-180 `src/calendar/business/editions.rs`: primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-IDENTITY-TEMPORAL-PREREQUISITE-QUALIFICATION.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.
- FC-180 `src/calendar/business/editions.rs`: temporal → provider candidate: FC-142 src/temporal/mod.rs. Assessment: `INDIVIDUAL-IDENTITY-TEMPORAL-PREREQUISITE-QUALIFICATION.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.
- FC-186 `src/calendar/day_count/conventions.rs`: numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs. Assessment: `INDIVIDUAL-NUMERICAL-PREREQUISITE-QUALIFICATION.md`. Schedule: 4 / 6 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## classification

Existing conformance triplet: FC-458, FC-459, FC-460. 2 G3 source-consumer routes located.

- FC-221 `src/classification/schemes/identity.rs`: Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-JURISDICTION-CLASSIFICATION-STANDARDS-PREREQUISITES.md`. Schedule: 1 / 5 (baseline / hypothetical wave). Binding remains open.
- FC-221 `src/classification/schemes/identity.rs`: versions → provider candidate: FC-140 src/primitives/versions/mod.rs. Assessment: `INDIVIDUAL-JURISDICTION-CLASSIFICATION-STANDARDS-PREREQUISITES.md`. Schedule: 1 / 5 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## standards

Existing conformance triplet: FC-461, FC-462, FC-463. 2 G3 source-consumer routes located.

- FC-226 `src/standards/editions/validity.rs`: Common temporal → provider candidate: FC-142 src/temporal/mod.rs. Assessment: `INDIVIDUAL-JURISDICTION-CLASSIFICATION-STANDARDS-PREREQUISITES.md`. Schedule: 2 / 8 (baseline / hypothetical wave). Binding remains open.
- FC-227 `src/standards/identity/issuers.rs`: Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-JURISDICTION-CLASSIFICATION-STANDARDS-PREREQUISITES.md`. Schedule: 1 / 5 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## market_data

Existing conformance triplet: FC-464, FC-465, FC-466. 10 G3 source-consumer routes located.

- FC-366 `src/market_data/datasets/portability.rs`: Common encoding → provider candidate: FC-118 src/encoding/mod.rs. Assessment: `INDIVIDUAL-MARKET-DATA-PREREQUISITES.md`. Schedule: 3 / 21 (baseline / hypothetical wave). Binding remains open.
- FC-366 `src/market_data/datasets/portability.rs`: digests → provider candidate: FC-113 src/cryptography/digest/mod.rs. Assessment: `INDIVIDUAL-MARKET-DATA-PREREQUISITES.md`. Schedule: 3 / 21 (baseline / hypothetical wave). Binding remains open.
- FC-367 `src/market_data/exchange_rates/authority.rs`: Currency → provider candidate: FC-167 src/currency/mod.rs. Assessment: `INDIVIDUAL-MARKET-DATA-PREREQUISITES.md`. Schedule: 2 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-370 `src/market_data/observations/identity.rs`: Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-MARKET-DATA-PREREQUISITES.md`. Schedule: 1 / 19 (baseline / hypothetical wave). Binding remains open.
- FC-370 `src/market_data/observations/identity.rs`: Financial Instruments → provider candidate: FC-286 src/financial_instruments/mod.rs. Assessment: `INDIVIDUAL-MARKET-DATA-PREREQUISITES.md`. Schedule: 1 / 19 (baseline / hypothetical wave). Binding remains open.
- FC-372 `src/market_data/observations/time.rs`: Common temporal → provider candidate: FC-142 src/temporal/mod.rs. Assessment: `INDIVIDUAL-MARKET-DATA-PREREQUISITES.md`. Schedule: 1 / 12 (baseline / hypothetical wave). Binding remains open.
- FC-372 `src/market_data/observations/time.rs`: Calendar → provider candidate: FC-190 src/calendar/mod.rs. Assessment: `INDIVIDUAL-MARKET-DATA-PREREQUISITES.md`. Schedule: 1 / 12 (baseline / hypothetical wave). Binding remains open.
- FC-376 `src/market_data/quotes/normalisation.rs`: Currency → provider candidate: FC-167 src/currency/mod.rs. Assessment: `INDIVIDUAL-MARKET-DATA-PREREQUISITES.md`. Schedule: 1 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-376 `src/market_data/quotes/normalisation.rs`: Units → provider candidate: FC-176 src/units/mod.rs. Assessment: `INDIVIDUAL-MARKET-DATA-PREREQUISITES.md`. Schedule: 1 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-376 `src/market_data/quotes/normalisation.rs`: Common numeric → provider candidate: FC-132 src/numeric/mod.rs. Assessment: `INDIVIDUAL-MARKET-DATA-PREREQUISITES.md`. Schedule: 1 / 13 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## valuation

Existing conformance triplet: FC-467, FC-468, FC-469. 21 G3 source-consumer routes located.

- FC-381 `src/valuation/approaches/cost.rs`: Common Money → provider candidate: FC-125 src/monetary/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 2 / 25 (baseline / hypothetical wave). Binding remains open.
- FC-381 `src/valuation/approaches/cost.rs`: Units → provider candidate: FC-176 src/units/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 2 / 25 (baseline / hypothetical wave). Binding remains open.
- FC-382 `src/valuation/approaches/income.rs`: Financial Mathematics → owner review: Exact interface or artifact binding required. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 2 / 25 (baseline / hypothetical wave). Binding remains open.
- FC-383 `src/valuation/approaches/market.rs`: Market Data → provider candidate: FC-369 src/market_data/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 2 / 25 (baseline / hypothetical wave). Binding remains open.
- FC-386 `src/valuation/history/reproduction.rs`: Common encoding → provider candidate: FC-118 src/encoding/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 2 / 25 (baseline / hypothetical wave). Binding remains open.
- FC-387 `src/valuation/inputs/evidence.rs`: Market Data → provider candidate: FC-369 src/market_data/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 1 / 24 (baseline / hypothetical wave). Binding remains open.
- FC-387 `src/valuation/inputs/evidence.rs`: Currency → provider candidate: FC-167 src/currency/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 1 / 24 (baseline / hypothetical wave). Binding remains open.
- FC-387 `src/valuation/inputs/evidence.rs`: Units → provider candidate: FC-176 src/units/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 1 / 24 (baseline / hypothetical wave). Binding remains open.
- FC-387 `src/valuation/inputs/evidence.rs`: Calendar → provider candidate: FC-190 src/calendar/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 1 / 24 (baseline / hypothetical wave). Binding remains open.
- FC-389 `src/valuation/measurement/hierarchy.rs`: Standards → provider candidate: FC-229 src/standards/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 2 / 25 (baseline / hypothetical wave). Binding remains open.
- FC-391 `src/valuation/measurement/recoverable.rs`: Standards → provider candidate: FC-229 src/standards/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 3 / 26 (baseline / hypothetical wave). Binding remains open.
- FC-393 `src/valuation/methods/registry.rs`: Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 1 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-393 `src/valuation/methods/registry.rs`: versions → provider candidate: FC-140 src/primitives/versions/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 1 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-393 `src/valuation/methods/registry.rs`: Standards → provider candidate: FC-229 src/standards/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 1 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-396 `src/valuation/pricing/options.rs`: Financial Instruments → provider candidate: FC-286 src/financial_instruments/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 2 / 25 (baseline / hypothetical wave). Binding remains open.
- FC-396 `src/valuation/pricing/options.rs`: Financial Mathematics → owner review: Exact interface or artifact binding required. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 2 / 25 (baseline / hypothetical wave). Binding remains open.
- FC-396 `src/valuation/pricing/options.rs`: Statistics → provider candidate: FC-337 src/statistics/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 2 / 25 (baseline / hypothetical wave). Binding remains open.
- FC-398 `src/valuation/results/quantisation.rs`: Common monetary → provider candidate: FC-125 src/monetary/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 1 / 10 (baseline / hypothetical wave). Binding remains open.
- FC-398 `src/valuation/results/quantisation.rs`: rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 1 / 10 (baseline / hypothetical wave). Binding remains open.
- FC-400 `src/valuation/uncertainty/sensitivity.rs`: Financial Mathematics → owner review: Exact interface or artifact binding required. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 2 / 15 (baseline / hypothetical wave). Binding remains open.
- FC-400 `src/valuation/uncertainty/sensitivity.rs`: Statistics → provider candidate: FC-337 src/statistics/mod.rs. Assessment: `INDIVIDUAL-VALUATION-PREREQUISITES.md`. Schedule: 2 / 15 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## financial_math

Existing conformance triplet: FC-470, FC-471, FC-472. 12 G3 source-consumer routes located.

- FC-310 `src/financial_math/cash_flows/present_value.rs`: Calendar → provider candidate: FC-190 src/calendar/mod.rs. Assessment: `INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`. Schedule: 3 / 14 (baseline / hypothetical wave). Binding remains open.
- FC-310 `src/financial_math/cash_flows/present_value.rs`: Common Money → provider candidate: FC-125 src/monetary/mod.rs. Assessment: `INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`. Schedule: 3 / 14 (baseline / hypothetical wave). Binding remains open.
- FC-311 `src/financial_math/curves/interpolation.rs`: Common numeric interpolation → provider candidate: FC-021 src/numeric/approximation/interpolation.rs. Assessment: `INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`. Schedule: 2 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-314 `src/financial_math/rates/conventions.rs`: Calendar → provider candidate: FC-190 src/calendar/mod.rs. Assessment: `INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`. Schedule: 1 / 12 (baseline / hypothetical wave). Binding remains open.
- FC-314 `src/financial_math/rates/conventions.rs`: Common numeric → provider candidate: FC-132 src/numeric/mod.rs. Assessment: `INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`. Schedule: 1 / 12 (baseline / hypothetical wave). Binding remains open.
- FC-317 `src/financial_math/results/quantisation.rs`: Common rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs. Assessment: `INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`. Schedule: 1 / 9 (baseline / hypothetical wave). Binding remains open.
- FC-317 `src/financial_math/results/quantisation.rs`: monetary conversion → provider candidate: FC-124 src/monetary/conversion/mod.rs. Assessment: `INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`. Schedule: 1 / 9 (baseline / hypothetical wave). Binding remains open.
- FC-318 `src/financial_math/schedules/amortisation.rs`: Calendar → provider candidate: FC-190 src/calendar/mod.rs. Assessment: `INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`. Schedule: 2 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-318 `src/financial_math/schedules/amortisation.rs`: Common Money → provider candidate: FC-125 src/monetary/mod.rs. Assessment: `INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`. Schedule: 2 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-320 `src/financial_math/sensitivity/derivatives.rs`: Common numerical approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs. Assessment: `INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.
- FC-322 `src/financial_math/solvers/irr.rs`: Common solvers → provider candidate: FC-022 src/numeric/approximation/solvers.rs. Assessment: `INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`. Schedule: 4 / 15 (baseline / hypothetical wave). Binding remains open.
- FC-324 `src/financial_math/time_value/discounting.rs`: Common transcendental algorithms → provider candidate: FC-023 src/numeric/approximation/transcendental.rs. Assessment: `INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`. Schedule: 2 / 13 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## actuarial

Existing conformance triplet: FC-473, FC-474, FC-475. 8 G3 source-consumer routes located.

- FC-346 `src/actuarial/annuities/life_contingent.rs`: Financial Mathematics → owner review: Exact interface or artifact binding required. Assessment: `INDIVIDUAL-ACTUARIAL-PREREQUISITES.md`. Schedule: 4 / 15 (baseline / hypothetical wave). Binding remains open.
- FC-348 `src/actuarial/assumptions/editions.rs`: Common versions → provider candidate: FC-140 src/primitives/versions/mod.rs. Assessment: `INDIVIDUAL-ACTUARIAL-PREREQUISITES.md`. Schedule: 1 / 12 (baseline / hypothetical wave). Binding remains open.
- FC-348 `src/actuarial/assumptions/editions.rs`: Calendar → provider candidate: FC-190 src/calendar/mod.rs. Assessment: `INDIVIDUAL-ACTUARIAL-PREREQUISITES.md`. Schedule: 1 / 12 (baseline / hypothetical wave). Binding remains open.
- FC-350 `src/actuarial/cash_flows/contingencies.rs`: Contracts → provider candidate: FC-274 src/contracts/mod.rs. Assessment: `INDIVIDUAL-ACTUARIAL-PREREQUISITES.md`. Schedule: 4 / 16 (baseline / hypothetical wave). Binding remains open.
- FC-350 `src/actuarial/cash_flows/contingencies.rs`: Common Money → provider candidate: FC-125 src/monetary/mod.rs. Assessment: `INDIVIDUAL-ACTUARIAL-PREREQUISITES.md`. Schedule: 4 / 16 (baseline / hypothetical wave). Binding remains open.
- FC-352 `src/actuarial/experience/assumption_changes.rs`: Statistics → provider candidate: FC-337 src/statistics/mod.rs. Assessment: `INDIVIDUAL-ACTUARIAL-PREREQUISITES.md`. Schedule: 2 / 15 (baseline / hypothetical wave). Binding remains open.
- FC-355 `src/actuarial/life_tables/validation.rs`: Statistics weights → owner review: Exact interface or artifact binding required. Assessment: `INDIVIDUAL-ACTUARIAL-PREREQUISITES.md`. Schedule: 2 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-362 `src/actuarial/survival/transitions.rs`: Calendar → provider candidate: FC-190 src/calendar/mod.rs. Assessment: `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`. Schedule: 3 / 14 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## economic_events

Existing conformance triplet: FC-476, FC-477, FC-478. 5 G3 source-consumer routes located.

- FC-297 `src/economic_events/evidence/provenance.rs`: Common cryptography → provider candidate: FC-115 src/cryptography/mod.rs. Assessment: `INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 9 (baseline / hypothetical wave). Binding remains open.
- FC-299 `src/economic_events/facts/resources.rs`: Units → provider candidate: FC-176 src/units/mod.rs. Assessment: `INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 2 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-301 `src/economic_events/identity/occurrence.rs`: Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 5 (baseline / hypothetical wave). Binding remains open.
- FC-305 `src/economic_events/taxonomy/kinds.rs`: Classification → provider candidate: FC-220 src/classification/mod.rs. Assessment: `INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 10 (baseline / hypothetical wave). Binding remains open.
- FC-308 `src/economic_events/temporal/occurrence.rs`: Common temporal → provider candidate: FC-142 src/temporal/mod.rs. Assessment: `INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## contracts

Existing conformance triplet: FC-479, FC-480, FC-481. 6 G3 source-consumer routes located.

- FC-271 `src/contracts/evidence/validation.rs`: Common cryptography → provider candidate: FC-115 src/cryptography/mod.rs. Assessment: `INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 2 / 9 (baseline / hypothetical wave). Binding remains open.
- FC-273 `src/contracts/identity/revisions.rs`: Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 5 (baseline / hypothetical wave). Binding remains open.
- FC-273 `src/contracts/identity/revisions.rs`: versions → provider candidate: FC-140 src/primitives/versions/mod.rs. Assessment: `INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 5 (baseline / hypothetical wave). Binding remains open.
- FC-275 `src/contracts/terms/consideration.rs`: Common Money → provider candidate: FC-125 src/monetary/mod.rs. Assessment: `INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-275 `src/contracts/terms/consideration.rs`: Units → provider candidate: FC-176 src/units/mod.rs. Assessment: `INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 1 / 13 (baseline / hypothetical wave). Binding remains open.
- FC-279 `src/contracts/terms/schedules.rs`: Calendar → provider candidate: FC-190 src/calendar/mod.rs. Assessment: `INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`. Schedule: 2 / 12 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## statistics

Existing conformance triplet: FC-482, FC-483, FC-484. 14 G3 source-consumer routes located.

- FC-327 `src/statistics/aggregation/scenarios.rs`: Common accumulation → provider candidate: FC-111 src/accumulation/mod.rs. Assessment: `INDIVIDUAL-STATISTICAL-PREREQUISITES.md`. Schedule: 2 / 8 (baseline / hypothetical wave). Binding remains open.
- FC-329 `src/statistics/descriptive/moments.rs`: Common rational → provider candidate: FC-008 src/numeric/fractions/rational.rs. Assessment: `INDIVIDUAL-STATISTICAL-PREREQUISITES.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.
- FC-329 `src/statistics/descriptive/moments.rs`: accumulation → provider candidate: FC-111 src/accumulation/mod.rs. Assessment: `INDIVIDUAL-STATISTICAL-PREREQUISITES.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.
- FC-330 `src/statistics/distributions/continuous.rs`: Common approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs. Assessment: `INDIVIDUAL-STATISTICAL-PREREQUISITES.md`. Schedule: 2 / 8 (baseline / hypothetical wave). Binding remains open.
- FC-331 `src/statistics/distributions/discrete.rs`: Common rational → provider candidate: FC-008 src/numeric/fractions/rational.rs. Assessment: `INDIVIDUAL-STATISTICAL-PREREQUISITES.md`. Schedule: 2 / 4 (baseline / hypothetical wave). Binding remains open.
- FC-334 `src/statistics/estimation/regression.rs`: Common solvers → provider candidate: FC-022 src/numeric/approximation/solvers.rs. Assessment: `INDIVIDUAL-STATISTICAL-PREREQUISITES.md`. Schedule: 2 / 9 (baseline / hypothetical wave). Binding remains open.
- FC-336 `src/statistics/forecasting/time_series.rs`: Calendar → provider candidate: FC-190 src/calendar/mod.rs. Assessment: `INDIVIDUAL-STATISTICAL-PREREQUISITES.md`. Schedule: 3 / 12 (baseline / hypothetical wave). Binding remains open.
- FC-339 `src/statistics/probability/weights.rs`: Common rational arithmetic → provider candidate: FC-008 src/numeric/fractions/rational.rs. Assessment: `INDIVIDUAL-STATISTICAL-PREREQUISITES.md`. Schedule: 1 / 3 (baseline / hypothetical wave). Binding remains open.
- FC-341 `src/statistics/ranking/quantiles.rs`: Common comparison → owner review: Exact interface or artifact binding required. Assessment: `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`. Schedule: 1 / 4 (baseline / hypothetical wave). Binding remains open.
- FC-341 `src/statistics/ranking/quantiles.rs`: interpolation → provider candidate: FC-021 src/numeric/approximation/interpolation.rs. Assessment: `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`. Schedule: 1 / 4 (baseline / hypothetical wave). Binding remains open.
- FC-343 `src/statistics/sampling/reproducibility.rs`: Common integers → provider candidate: FC-131 src/numeric/integer/mod.rs. Assessment: `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`. Schedule: 1 / 4 (baseline / hypothetical wave). Binding remains open.
- FC-343 `src/statistics/sampling/reproducibility.rs`: distributions → owner review: Exact interface or artifact binding required. Assessment: `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`. Schedule: 1 / 4 (baseline / hypothetical wave). Binding remains open.
- FC-344 `src/statistics/uncertainty/intervals.rs`: distributions → owner review: Exact interface or artifact binding required. Assessment: `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.
- FC-344 `src/statistics/uncertainty/intervals.rs`: Common approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs. Assessment: `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`. Schedule: 1 / 8 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## internationalisation

Existing conformance triplet: FC-485, FC-486, FC-487. 5 G3 source-consumer routes located.

- FC-241 `src/internationalisation/currency/presentation.rs`: currency registry → provider candidate: FC-166 src/currency/identity/registry.rs. Assessment: `INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`. Schedule: 3 / 9 (baseline / hypothetical wave). Binding remains open.
- FC-243 `src/internationalisation/dates/presentation.rs`: calendar civil validation → provider candidate: FC-183 src/calendar/civil/validation.rs. Assessment: `INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`. Schedule: 2 / 6 (baseline / hypothetical wave). Binding remains open.
- FC-244 `src/internationalisation/locale/identity.rs`: Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs. Assessment: `INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`. Schedule: 1 / 5 (baseline / hypothetical wave). Binding remains open.
- FC-247 `src/internationalisation/numbers/formatting.rs`: Common numeric rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs. Assessment: `INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`. Schedule: 2 / 6 (baseline / hypothetical wave). Binding remains open.
- FC-249 `src/internationalisation/numbers/parsing.rs`: Common decimal parsing → provider candidate: FC-002 src/numeric/decimal/parsing.rs. Assessment: `INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`. Schedule: 2 / 6 (baseline / hypothetical wave). Binding remains open.

Admission: verify exact provider symbols and features at pinned source, distinguish provisional and candidate dependencies, establish typed failure and precision semantics, compile provider and consumer, and execute the existing conformance triplet. Missing routes require review, not inferred edges.

## Summary
16 specialist triplets; 126 existing G3 route rows mapped. Zero new edges admitted. All gates open. FC-419 and FC-438 remain sole fixture manifest and test registration authorities.

- G3-COLLECTIVE-INTERFACE-BINDING-REGISTER.md: SHA-256 `8368922af2e9b3cd48ca4652d151e8261eb9393d0bfea9768de721dacc615c58`
- COLLECTIVE-IMPLEMENTATION-SEQUENCING.md: SHA-256 `494c7bcbe321044f250fc11a924ad56bbc8d9e0224903b4f2786c4bf0b07454e`
- COMMON-COLLECTIVE-SPECIALIST-IMPLEMENTATION-ENTRY.md: SHA-256 `4f356f7f00b770fecc35e885e33d15426c9f41307c1f35cdf8f3c1eda0e69db3`