# Architectural decision reconciliation - Batch 41

Status: proposed design, not an accepted ADR amendment. Source reads from main, not a single pinned commit.

## Evidence
- docs/decisions/ADR-012-exchange-differences.md, blob 2968d12a9449cb97093eeed7ca5978f5629a232b.
- docs/decisions/ADR-013-autonomy.md, blob b7c404437cc071acad08653eefa8fa079c7116ea.
- rust/MONEY.md, blob 57b302258a7fdf01c67aec2169779c0aba64f9d8.

## Decision preservation and proposed changes
ADR-012 assigns rate selection and translation to Common FX, stored observations to Banking, and explicitly specifies official-rate posting and a five-percent warning. Preserve these as legacy policy revision until an approved successor exists. Do not silently move policy into Accounting. Proposed successor: Common owns pure conversion and signed differences; Accounting owns framework-specific measurement, rate selection and recognition; Banking owns its existing rate service until a Market Data migration is approved. Application supplies immutable observation and policy revisions. No domain-to-domain imports. Ledger Core validates and records balanced functional amounts and references; it does not fetch rates or select accounting methods.

A policy revision must name framework, jurisdiction, Book, effective interval, source precedence, permitted approximations, rounding boundary and warning threshold. Missing or ambiguous policy/rate returns typed refusal; never substitute today's rate. Historical replay uses recorded observation and policy IDs, not current settings. Official rate and five-percent warning remain compatibility behavior, not universal financial law. Distinguish functional-currency remeasurement from presentation translation; historical-cost and fair-value nonmonetary items require different treatment. Average rates are allowed only under applicable policy and suitability evidence. Translation residual is disclosed, never used to hide unbalanced source postings. Hyperinflation decisions retain named authority and evidence.

## Autonomy and money
ADR-013 requires reports over arbitrary windows, no manual run prerequisite, idempotent scheduled postings, missing-policy refusal and visible provisional status. Use explicit effective time and committed snapshot watermark; never silently claim completeness when pending work exists. Period locks restrict writes, not reads. Application orchestrates automatic work; ledger enforces idempotency and reversal rules. MONEY.md requires decimal strings, exact internal arithmetic, six fractional places at current journal boundary and refusal of nonzero excess digits. Currency minor-unit formatting is distinct from journal precision. Existing numeric ingress is compatibility-only and must not silently lose precision. Python Decimal/string and Flutter exact-decimal consumers require end-to-end parity tests.

## Acceptance gates
1. Existing legacy fixtures remain unchanged before successor activation.
2. Same observation and policy revision reproduce identical conversion and posting evidence after rate supersession.
3. Missing, conflicting, invalid and future-only observations refuse without writes.
4. Test settlement, remeasurement and translation separately, including gains/losses and fair-value items.
5. Verify arbitrary-window reporting on open/locked periods, pending postings and duplicate worker delivery.
6. Test six-place exact ingress, trailing zeros, excess precision refusal, large values and cross-client round trips.
7. Approve successor ADR and migration plan before changing existing ownership or defaults; preserve old read/replay behavior.

No implementation or tests executed. Full consumer inventory and original specialist design completeness remain outstanding.
