# Authority Claim Contract

Status: proposed supplemental contract, Batch 48. No implementation qualification.

## Evidence
Pinned repository commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`; `rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md` blob `0d6c56d878649ac717061b1866a3c49567cf1ccf`. Opening section inspected only; full comparison pending.

## Ownership
Tax and compliance decide applicable rules; jurisdiction supplies references.

## Interface
Input: JurisdictionId, authority claim, effective date, source edition.
Output: Set of sourced claims with validity and conflict status.
All reference editions must be explicit and immutable for replay. Use existing candidate modules and shared canonical identifiers; no new Rust file candidates are authorised by this supplement.

## Failure semantics
Conflicting claims remain explicit; no automatic legal applicability decision. Resource exhaustion returns a typed failure without partial authoritative mutation. Offline execution uses pinned local evidence or returns unavailable. No network fallback inside pure computation.

## Acceptance and migration
Test overlapping territories, historical boundary changes, competing claims and unavailable offline editions. Compare legacy consumers before replacing interfaces. Require cross-platform canonical replay, negative tests and independent review. Retain old interfaces until compatibility evidence and migration approval exist.

## Traceability
Supplement to the existing OVL/CO/DA/FC registers and the jurisdiction reconciliation working document. Individual finding closure is not asserted; exact per-finding mapping remains a review gate.


## Batch 66 — Temporal and historical qualification

TC-04 requires authority validity and knowledge cutoff independently; unresolved conflicting claims return ambiguity.
