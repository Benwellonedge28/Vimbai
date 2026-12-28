# Batch 214 — Common numerical implementation prerequisite qualification
Frozen architecture; Accounting independent. Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. No Rust execution or source edits.

## Fresh source evidence and entry requirements
| Provider / blob | Observation | Existing qualification route | Required regression evidence |
|---|---|---|---|
| money.rs / b16044469561c837cd6dde8ab67bf3f6600dca05 | 87,436 JSON f64 fallback zero | G2 lossless wire | large decimal lexeme, invalid input, missing vs zero; no silent substitution |
| same | 103 conversion fallback NaN | G2 and shared error contracts | out-of-range conversion explicitly fails on strict path; legacy compatibility separately tested |
| same | 268 residual loop, 307 bounded residual loop | signed allocation regression specification | signed two-quantum three-way allocation, all-zero weights, conservation, bounded termination |
| same | 210 exponent loop, 291 scale loop | G6 resource assurance | caller budgets, checked preflight, cancellation and no partial result |
| numbers.rs / 527a3822d8574b88cd0b90a815371336839bcd29 | 10–14 nonfinite check and parse fallback | numerical type binding and legacy compatibility | finite/nonfinite cases, tie rounding, explicit strict versus legacy path |
| normal.rs / 659c69aa78b9b26481d995fbf38203db360ca914 | 19–93 erf, CDF, PDF, d1/d2 and option pricing public f64 interfaces | G1 numerical ownership and G4 specialist qualification | domain validation, limiting cases, monotonic CDF, reference error envelope; no claim of exactness |

## Execution order (proposed, not executed)
1. Record approved commit, locked toolchain and resolved features; run existing Common tests without changing baseline.
2. Bind strict errors and caller resource contexts to existing contracts before changing arithmetic.
3. Qualify exact Money ingestion and allocation; preserve Money(BigDecimal) and existing compatibility adapters until migration approved.
4. Qualify approximate numerical routines separately with reference vectors, documented tolerances and invalid-domain handling. Do not silently treat approximate output as exact Money.
5. Run existing G1/G2/G4/G6 acceptance requirements and record logs, resource measurements and reviewer. Keep all gates open until evidence is accepted.

No new file contracts, dependency admissions or numerical types. No Accounting-specific design. Source inspection was lexical and selected; test requirements are proposed, not results. Existing evidence documents below remain authoritative and unchanged.

- `common/rust/crates/common/assurance/G1-NUMERICAL-PACKAGE-QUALIFICATION.md` SHA-256 `1a3a141e9b2983b5bdd1f6837edf5260048dad9c44c07dbb19b2102cbfb7d6d4`
- `common/rust/crates/common/assurance/G2-EXACT-MONEY-WIRE-QUALIFICATION.md` SHA-256 `d4eb7bd1af205397218f9d087d997f8ee2e49dc9b249a5e46722eff8914a3df9`
- `common/rust/crates/common/assurance/G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md` SHA-256 `054d80af86ce47340b650b01dcf5e1f1fe5364710a41d7b4cf1606deee98cbbd`
- `common/rust/crates/common/assurance/G6-OPERATIONAL-RESOURCE-ASSURANCE.md` SHA-256 `abf055ea8fa787e69ac6389c5b8e38f08c8697c1b56ccddcc6a0ca0c49cee030`
- `common/rust/crates/common/assurance/MONEY-SOURCE-CORRECTIVE-CONTRACTS.md` SHA-256 `2a96f88ab4fee1929516e7d11f859452a06ece1dc00a68d0d43a0153bf725c95`
- `common/rust/crates/common/assurance/NUMERICAL-TYPE-BINDING-DECISIONS.md` SHA-256 `2533d05b388b68c88c1eb7d6ca34fabf1faabe32dafa848444b1997b77858a04`
- `common/rust/crates/common/assurance/SHARED-ERROR-RESOURCE-CONTRACT-DECISIONS.md` SHA-256 `b77bc9e3213e870c7e90022160b9058b6d6d6148f0a0b0424058ee2c650eb4a1`
- `common/rust/crates/common/assurance/SIGNED-ALLOCATION-REGRESSION-SPECIFICATION.md` SHA-256 `06dbb5f63d0d3053e3a1b780d5ae9483a5f17b76ac40648463b265bab2e89d34`