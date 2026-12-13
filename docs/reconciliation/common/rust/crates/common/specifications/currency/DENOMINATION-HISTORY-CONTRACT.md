# Denomination History Contract

Status: proposed supplemental contract, Batch 48. No implementation qualification.

## Evidence
Pinned repository commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`; `rust/crates/common/currency/CURRENCY-DESIGN.md` blob `5182f7e3b4c568b4928582775f023bce7c8ae712`. Opening section inspected only; full comparison pending.

## Ownership
Money owns arithmetic; FX owns translation; currency owns denomination metadata.

## Interface
Input: CurrencyId, effective date, reference edition, exact amount.
Output: Resolved denomination and explicit redenomination relation.
All reference editions must be explicit and immutable for replay. Use existing candidate modules and shared canonical identifiers; no new Rust file candidates are authorised by this supplement.

## Failure semantics
Overlapping validity or missing edition returns ambiguity or unavailable; never infer currency from locale. Resource exhaustion returns a typed failure without partial authoritative mutation. Offline execution uses pinned local evidence or returns unavailable. No network fallback inside pure computation.

## Acceptance and migration
Test reused codes, withdrawn currencies, nondecimal subdivisions and exact redenomination; preserve original amount and currency. Compare legacy consumers before replacing interfaces. Require cross-platform canonical replay, negative tests and independent review. Retain old interfaces until compatibility evidence and migration approval exist.

## Traceability
Supplement to the existing OVL/CO/DA/FC registers and the currency reconciliation working document. Individual finding closure is not asserted; exact per-finding mapping remains a review gate.


## Batch 53 — Foundational integrity

FI-05 and FI-06 require dated immutable reference revisions, explicit unknown precision failure and separation of settlement, display and journal scales.


## Batch 66 — Temporal and historical qualification

TC-03 requires immutable denomination identity, effective validity and knowledge availability; code reuse cannot imply equivalence. Redenomination requires explicit ratio and evidence.
