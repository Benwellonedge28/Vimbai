# Supporting artifact qualification — Batch 132

Design requirements only; no test, benchmark, vector file or Cargo change is implemented by this document. Fresh pinned Cargo.toml blob e18af7884027933ae32f74721af173324037c3f8 declares serde, serde_json and bigdecimal only; specialist test harness and benchmark dependencies remain unqualified.

All fixture values below are proposed acceptance cases, not executed results. Use independent oracle, explicit schema/edition, exact decimal strings, stable case IDs, expected typed outcome, reproducible seed where relevant and caller resource budget.


### FC-401 — `COMMON-DESIGN.md`

Acceptance case: all 487 IDs and paths match public register; preserve 300 OVL, 20 CO and 36 DA identifiers; distinguish design from implementation.

Artifact contract: Require independent review and reproducible evidence before admission.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-402 — `Cargo.toml`

Acceptance case: workspace inheritance; resolve dependencies with locked build; no reverse dependency on domains or Ledger Core; qualify feature combinations.

Artifact contract: Require independent review and reproducible evidence before admission.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-403 — `benches/accumulation.rs`

Acceptance case: sum signed exact values across partition permutations; compare with rational oracle.

Artifact contract: Measure latency distribution, throughput and peak memory over caller-selected increasing workloads; validate output against oracle outside timed section; record hardware, build, dataset and baseline; no invented threshold.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-404 — `benches/allocation.rs`

Acceptance case: allocate 2 quanta to three equal weights: stable IDs A,B,C receive 1,1,0; negative target mirrors sign.

Artifact contract: Measure latency distribution, throughput and peak memory over caller-selected increasing workloads; validate output against oracle outside timed section; record hardware, build, dataset and baseline; no invented threshold.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-405 — `benches/encoding.rs`

Acceptance case: duplicate JSON keys rejected before collapse; canonical bytes stable across map order; unknown edition fails.

Artifact contract: Measure latency distribution, throughput and peak memory over caller-selected increasing workloads; validate output against oracle outside timed section; record hardware, build, dataset and baseline; no invented threshold.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-406 — `benches/hashing.rs`

Acceptance case: streamed digest equals one-shot for empty and block-boundary inputs; record algorithm edition.

Artifact contract: Measure latency distribution, throughput and peak memory over caller-selected increasing workloads; validate output against oracle outside timed section; record hardware, build, dataset and baseline; no invented threshold.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-407 — `benches/identifiers.rs`

Acceptance case: distinct namespaces and revisions remain distinct; collision is explicit, not silently overwritten.

Artifact contract: Measure latency distribution, throughput and peak memory over caller-selected increasing workloads; validate output against oracle outside timed section; record hardware, build, dataset and baseline; no invented threshold.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-408 — `benches/monetary.rs`

Acceptance case: 9007199254740993.123456 survives exact lexical round trip; null differs from zero.

Artifact contract: Measure latency distribution, throughput and peak memory over caller-selected increasing workloads; validate output against oracle outside timed section; record hardware, build, dataset and baseline; no invented threshold.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-409 — `benches/numerical.rs`

Acceptance case: root brackets and residual bounds retained; exhausted iteration budget yields typed failure.

Artifact contract: Measure latency distribution, throughput and peak memory over caller-selected increasing workloads; validate output against oracle outside timed section; record hardware, build, dataset and baseline; no invented threshold.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-410 — `conformance/PORTABLE-CONFORMANCE.md`

Acceptance case: reject unknown vector schema; report every case ID and oracle edition; missing vectors fail qualification; document cross-target comparison and independent execution.

Artifact contract: Require independent review and reproducible evidence before admission.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-411 — `examples/exact_money.rs`

Acceptance case: 9007199254740993.123456 survives exact lexical round trip; null differs from zero; demonstrate typed errors and no float conversion.

Artifact contract: Require independent review and reproducible evidence before admission.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-412 — `specifications/CANONICAL-ENCODING.md`

Acceptance case: duplicate JSON keys rejected before collapse; canonical bytes stable across map order; unknown edition fails.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-413 — `specifications/EXACT-NUMERIC-SEMANTICS.md`

Acceptance case: signed rational arithmetic; 1/3 + 2/3 = 1; division by zero is typed failure.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-414 — `specifications/MONETARY-SEMANTICS.md`

Acceptance case: 9007199254740993.123456 survives exact lexical round trip; null differs from zero.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-415 — `specifications/RESOURCE-AND-FAILURE-MODEL.md`

Acceptance case: caller budget exhausted returns typed failure; no partial success or hidden fixed cap.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-416 — `test_vectors/arithmetic/vectors.json`

Acceptance case: signed rational arithmetic; 1/3 + 2/3 = 1; division by zero is typed failure.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-417 — `test_vectors/compatibility/vectors.json`

Acceptance case: legacy 2.675 binary rounding differs from exact decimal ties-even 2.68; retain explicitly labelled legacy result.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-418 — `test_vectors/cryptographic/vectors.json`

Acceptance case: SHA-256 empty bytes = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; streaming equals one-shot.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-419 — `test_vectors/manifest.json`

Acceptance case: enumerate each vector path, schema edition, digest and oracle provenance; reject missing, duplicate or tampered entries.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-420 — `test_vectors/monetary/vectors.json`

Acceptance case: 9007199254740993.123456 survives exact lexical round trip; null differs from zero.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-421 — `test_vectors/temporal/vectors.json`

Acceptance case: 2000-02-29 valid; 2100-02-29 invalid; effective cutoff excludes later recorded revisions.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-422 — `tests/allocation/cases.rs`

Acceptance case: allocate 2 quanta to three equal weights: stable IDs A,B,C receive 1,1,0; negative target mirrors sign.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-423 — `tests/arithmetic/cases.rs`

Acceptance case: signed rational arithmetic; 1/3 + 2/3 = 1; division by zero is typed failure.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-424 — `tests/compatibility/cases.rs`

Acceptance case: legacy 2.675 binary rounding differs from exact decimal ties-even 2.68; retain explicitly labelled legacy result.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-425 — `tests/concurrency/cases.rs`

Acceptance case: parallel independent calls equal serial outputs; cancellation does not publish partial result.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-426 — `tests/conformance.rs`

Acceptance case: reject unknown vector schema; report every case ID and oracle edition; missing vectors fail qualification.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-427 — `tests/conformance/cases.rs`

Acceptance case: reject unknown vector schema; report every case ID and oracle edition; missing vectors fail qualification.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-428 — `tests/cross_component.rs`

Acceptance case: Money→Wire→Money exact round trip; no reverse dependency on Ledger Core; distinguish invalid and missing.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-429 — `tests/cryptography/cases.rs`

Acceptance case: SHA-256 empty bytes = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; streaming equals one-shot.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-430 — `tests/determinism/cases.rs`

Acceptance case: permuted equivalent inputs and supported target builds produce same canonical result or documented bounded equivalence.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-431 — `tests/encoding/cases.rs`

Acceptance case: duplicate JSON keys rejected before collapse; canonical bytes stable across map order; unknown edition fails.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-432 — `tests/identifiers/cases.rs`

Acceptance case: distinct namespaces and revisions remain distinct; collision is explicit, not silently overwritten.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-433 — `tests/monetary/cases.rs`

Acceptance case: 9007199254740993.123456 survives exact lexical round trip; null differs from zero.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-434 — `tests/precision/cases.rs`

Acceptance case: 2.675 exact ties-even at scale 2 = 2.68; enclosure straddling boundary cannot claim unique quantisation.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-435 — `tests/properties/cases.rs`

Acceptance case: signed conservation, inverse where defined, monotonicity and permutation invariance with recorded seeds.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-436 — `tests/resource_limits/cases.rs`

Acceptance case: caller budget exhausted returns typed failure; no partial success or hidden fixed cap.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-437 — `tests/secret.rs`

Acceptance case: missing secret differs from blank; no secret in diagnostics; legacy adapter migration requires Security ownership.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-438 — `tests/specialists.rs`

Acceptance case: exercise each specialist public entry with qualified snapshot and missing evidence; no cross-owner fallback.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-439 — `tests/temporal/cases.rs`

Acceptance case: 2000-02-29 valid; 2100-02-29 invalid; effective cutoff excludes later recorded revisions.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-440 — `specifications/currency/IDENTITY-AND-DENOMINATION.md`

Acceptance case: unknown currency rejected; JPY minor scale 0 and USD scale 2 in qualified fixture; no default scale.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-441 — `test_vectors/currency/vectors.json`

Acceptance case: unknown currency rejected; JPY minor scale 0 and USD scale 2 in qualified fixture; no default scale.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-442 — `tests/currency/contracts.rs`

Acceptance case: unknown currency rejected; JPY minor scale 0 and USD scale 2 in qualified fixture; no default scale.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-443 — `specifications/financial_instruments/PAYOFF-SEMANTICS.md`

Acceptance case: call strike 100 expiry spot 130 payoff 30 before premium; missing observation is failure.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-444 — `test_vectors/financial_instruments/vectors.json`

Acceptance case: call strike 100 expiry spot 130 payoff 30 before premium; missing observation is failure.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-445 — `tests/financial_instruments/contracts.rs`

Acceptance case: call strike 100 expiry spot 130 payoff 30 before premium; missing observation is failure.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-446 — `specifications/units/DIMENSIONAL-ALGEBRA.md`

Acceptance case: 2 km = 2000 m; incompatible dimensions rejected; affine temperature conversion distinguished from differences.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-447 — `test_vectors/units/vectors.json`

Acceptance case: 2 km = 2000 m; incompatible dimensions rejected; affine temperature conversion distinguished from differences.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-448 — `tests/units/contracts.rs`

Acceptance case: 2 km = 2000 m; incompatible dimensions rejected; affine temperature conversion distinguished from differences.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-449 — `specifications/commodities/REFERENCE-SEMANTICS.md`

Acceptance case: 100 kg wet mass at 15% wet-basis moisture yields 85 kg dry and 15 kg water; missing basis rejected.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-450 — `test_vectors/commodities/vectors.json`

Acceptance case: 100 kg wet mass at 15% wet-basis moisture yields 85 kg dry and 15 kg water; missing basis rejected.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-451 — `tests/commodities/contracts.rs`

Acceptance case: 100 kg wet mass at 15% wet-basis moisture yields 85 kg dry and 15 kg water; missing basis rejected.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-452 — `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md`

Acceptance case: two competing authority claims retained; effective interval end excluded; late revision excluded by knowledge cutoff.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-453 — `test_vectors/jurisdiction/vectors.json`

Acceptance case: two competing authority claims retained; effective interval end excluded; late revision excluded by knowledge cutoff.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-454 — `tests/jurisdiction/contracts.rs`

Acceptance case: two competing authority claims retained; effective interval end excluded; late revision excluded by knowledge cutoff.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-455 — `specifications/calendar/TEMPORAL-CONVENTIONS.md`

Acceptance case: Gregorian leap rule: 2000 valid leap year, 2100 not; invalid day rejected.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-456 — `test_vectors/calendar/vectors.json`

Acceptance case: Gregorian leap rule: 2000 valid leap year, 2100 not; invalid day rejected.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-457 — `tests/calendar/contracts.rs`

Acceptance case: Gregorian leap rule: 2000 valid leap year, 2100 not; invalid day rejected.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-458 — `specifications/classification/SCHEME-SEMANTICS.md`

Acceptance case: code 001 distinct from 1; A→B→A rejected; directional mapping not equivalence.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-459 — `test_vectors/classification/vectors.json`

Acceptance case: code 001 distinct from 1; A→B→A rejected; directional mapping not equivalence.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-460 — `tests/classification/contracts.rs`

Acceptance case: code 001 distinct from 1; A→B→A rejected; directional mapping not equivalence.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-461 — `specifications/standards/EDITION-AND-ADOPTION.md`

Acceptance case: edition effective but not yet recorded excluded; missing adoption evidence not compliance pass.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-462 — `test_vectors/standards/vectors.json`

Acceptance case: edition effective but not yet recorded excluded; missing adoption evidence not compliance pass.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-463 — `tests/standards/contracts.rs`

Acceptance case: edition effective but not yet recorded excluded; missing adoption evidence not compliance pass.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-464 — `specifications/market_data/OBSERVATION-PROVENANCE.md`

Acceptance case: same effective time competing quotes yield ambiguity absent qualified policy; future recorded correction excluded.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-465 — `test_vectors/market_data/vectors.json`

Acceptance case: same effective time competing quotes yield ambiguity absent qualified policy; future recorded correction excluded.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-466 — `tests/market_data/contracts.rs`

Acceptance case: same effective time competing quotes yield ambiguity absent qualified policy; future recorded correction excluded.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-467 — `specifications/valuation/MEASUREMENT-MODELS.md`

Acceptance case: one year cash flow 110 at 10% yields 100; missing assumption fails; model edition retained.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-468 — `test_vectors/valuation/vectors.json`

Acceptance case: one year cash flow 110 at 10% yields 100; missing assumption fails; model edition retained.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-469 — `tests/valuation/contracts.rs`

Acceptance case: one year cash flow 110 at 10% yields 100; missing assumption fails; model edition retained.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-470 — `specifications/financial_math/FINANCIAL-MODELS.md`

Acceptance case: cash flows -100,230,-132 have IRRs 10% and 20%; do not silently select one.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-471 — `test_vectors/financial_math/vectors.json`

Acceptance case: cash flows -100,230,-132 have IRRs 10% and 20%; do not silently select one.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-472 — `tests/financial_math/contracts.rs`

Acceptance case: cash flows -100,230,-132 have IRRs 10% and 20%; do not silently select one.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-473 — `specifications/actuarial/LIFE-CONTINGENT-MODELS.md`

Acceptance case: survival 0.9 then 0.8 yields 0.72; competing decrements exceeding one rejected.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-474 — `test_vectors/actuarial/vectors.json`

Acceptance case: survival 0.9 then 0.8 yields 0.72; competing decrements exceeding one rejected.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-475 — `tests/actuarial/contracts.rs`

Acceptance case: survival 0.9 then 0.8 yields 0.72; competing decrements exceeding one rejected.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-476 — `specifications/economic_events/OCCURRENCE-SEMANTICS.md`

Acceptance case: same occurrence ID with conflicting payload yields conflict; observation and effective times distinct.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-477 — `test_vectors/economic_events/vectors.json`

Acceptance case: same occurrence ID with conflicting payload yields conflict; observation and effective times distinct.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-478 — `tests/economic_events/contracts.rs`

Acceptance case: same occurrence ID with conflicting payload yields conflict; observation and effective times distinct.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-479 — `specifications/contracts/TERM-SEMANTICS.md`

Acceptance case: amendment cycle rejected; original revision remains addressable; unresolved contingency not zero.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-480 — `test_vectors/contracts/vectors.json`

Acceptance case: amendment cycle rejected; original revision remains addressable; unresolved contingency not zero.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-481 — `tests/contracts/contracts.rs`

Acceptance case: amendment cycle rejected; original revision remains addressable; unresolved contingency not zero.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-482 — `specifications/statistics/STATISTICAL-MODELS.md`

Acceptance case: weights 1/4 and 3/4 sum to one; negative weight rejected; normal tail at -10 must not silently become exact zero.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-483 — `test_vectors/statistics/vectors.json`

Acceptance case: weights 1/4 and 3/4 sum to one; negative weight rejected; normal tail at -10 must not silently become exact zero.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-484 — `tests/statistics/contracts.rs`

Acceptance case: weights 1/4 and 3/4 sum to one; negative weight rejected; normal tail at -10 must not silently become exact zero.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-485 — `specifications/internationalisation/PRESENTATION.md`

Acceptance case: 1234.50 formats as 1.234,50 under qualified German fixture; parse returns exact value; ambiguous separator rejected.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-486 — `test_vectors/internationalisation/vectors.json`

Acceptance case: 1234.50 formats as 1.234,50 under qualified German fixture; parse returns exact value; ambiguous separator rejected.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.


### FC-487 — `tests/internationalisation/contracts.rs`

Acceptance case: 1234.50 formats as 1.234,50 under qualified German fixture; parse returns exact value; ambiguous separator rejected.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

## Batch 187 — Supporting artifact enrichment

See `common/rust/crates/common/assurance/SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` for FC-401–487, 87 contracts. Cumulative planned enrichment 487/487; actual execution and admission pending. Nested Rust test files require explicit harness registration and discovery evidence. No fresh repository retrieval or Rust execution.
