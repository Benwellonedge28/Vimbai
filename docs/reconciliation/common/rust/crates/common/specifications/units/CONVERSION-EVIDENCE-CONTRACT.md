# Conversion Evidence Contract

Status: proposed supplemental contract, Batch 48. No implementation qualification.

## Evidence
Pinned repository commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`; `rust/crates/common/units/UNITS-DESIGN.md` blob `9d90742eb0d3b764136a062c43311490ec6462e2`. Opening section inspected only; full comparison pending.

## Ownership
Units owns dimensional algebra; commodities owns grades; money owns monetary arithmetic.

## Interface
Input: Quantity, source and target unit IDs, conversion edition, precision policy.
Output: Converted quantity with exactness and conversion evidence.
All reference editions must be explicit and immutable for replay. Use existing candidate modules and shared canonical identifiers; no new Rust file candidates are authorised by this supplement.

## Failure semantics
Reject incompatible dimensions; contextual conversion requires explicit context; no silent rounding. Resource exhaustion returns a typed failure without partial authoritative mutation. Offline execution uses pinned local evidence or returns unavailable. No network fallback inside pure computation.

## Acceptance and migration
Test affine temperature, rational scale, incompatible dimensions, density-dependent conversion and inverse error bounds. Compare legacy consumers before replacing interfaces. Require cross-platform canonical replay, negative tests and independent review. Retain old interfaces until compatibility evidence and migration approval exist.

## Traceability
Supplement to the existing OVL/CO/DA/FC registers and the units reconciliation working document. Individual finding closure is not asserted; exact per-finding mapping remains a review gate.
