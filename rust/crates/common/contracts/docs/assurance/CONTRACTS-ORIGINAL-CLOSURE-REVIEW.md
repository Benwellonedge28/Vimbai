# Contracts — original design closure review (Batch 86)

Status: proposed architectural reconciliation, not formal closure or implementation. Fresh repository retrieval at commit a8b5ac33941a5a008718c45c6771f0d78de503d3, path rust/crates/common/contracts/CONTRACTS-DESIGN.md, blob 295e61934bf3f6b7f895f89fda4acac56a06d970. Reviewed opening 14,000 characters; original document cites older commit c629ebf952b49db2e21caa0c94833d78f0afaafc. Consumer findings below are historical reports, not freshly verified source. Full clause comparison remains pending.

## Ownership and original anchors
OVL-033 and XO-57 remain open. Common Contracts owns typed terms, immutable revision references, conditions and pure obligation evaluation. Domain Contracts owns negotiation, lifecycle transitions, authorised amendments, persistence and enforcement orchestration. Economic Events owns occurrence evidence; Accounting determines recognition; Ledger Core validates authorised entries and binds evidence under existing LC-019/021/034. No ledger amendment. Financial Instruments owns instrument-specific terms; Calendar owns schedules and conventions; Money owns exact arithmetic; Units owns dimensions; Financial Mathematics owns amortisation; Actuarial owns contingent-life models; Valuation owns measurement. Identity and Security establish party authority, not Common. Jurisdiction supplies authority metadata, not legal verdicts. No sibling Cargo edges approved under R1.

## Proposed evaluation contract
Inputs: immutable scoped contract/revision reference, typed parties and capacities, obligation and condition definitions, effective and knowledge cutoffs, evidence references, policy version and budget. Output: candidate obligations and residuals with provenance and satisfied/unsatisfied/unresolved condition results. No posting, payment, enforceability decision or persisted state mutation. Stable term identifiers survive amendments only when explicitly linked. Conflicting concurrent amendments remain unresolved until authorised external resolution. Distinguish explicit zero, absent, unknown and not applicable. Termination preserves accrued obligations; novation links predecessor and successor without overwriting history. External domain validates signatures, capacity, authorisation and actual settlement. Pure evaluation must be deterministic with immutable inputs; cancellation returns incomplete without claiming fulfilment.

## Historical consumer risks and migration
Original design reports construction calculations treating missing estimated costs as apparent completion; lease management artificial maturity distribution and principal/interest allocation; partnership and insurance record limits; insurance missing deductible/coverage defaults. Reinspect actual source before changing behaviour. Migrate through typed adapters, retain raw legacy evidence, compare results with authorised policy, quarantine ambiguous records; do not manufacture terms. Domain owners fix lifecycle and persistence, calculation owners fix numerical algorithms. Preserve old API until verified migration and explicit retirement approval.

## Proposed acceptance vectors (not executed)
1. Amendment A to B retains A bytes and historical replay.
2. Concurrent incompatible amendments return conflict independent of input order.
3. Unknown condition returns unresolved, not satisfied.
4. Partial delivery 30 of 100 compatible units leaves 70.
5. Delivery 110 of 100 reports discrepancy, not silent negative residual.
6. Incompatible dimensions reject residual calculation.
7. Termination retains accrued rights and obligations.
8. Novation preserves predecessor and successor evidence.
9. Missing estimated total cost never implies completion.
10. Contract without performance does not automatically generate a journal.
11. Stale protected revision refuses authorised commit through existing ledger/service boundary.
12. Missing offline revision or exhausted budget returns explicit unavailable/incomplete outcome.

## Admission gates
Full original clause mapping, fresh consumer source audit, per-file FC prerequisite binding, approved package allocation, independent conformance and migration evidence remain pending. No new FC or dependency edges; no original status changes; no code or tests executed. D4 unverified.
