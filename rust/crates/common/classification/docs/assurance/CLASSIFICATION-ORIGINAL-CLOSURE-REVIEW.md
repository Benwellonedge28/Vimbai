# Batch 82 — Classification original closure review

Status: proposed dispositions, not approved closure. Pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Fresh original design retrieval: rust/crates/common/classification/CLASSIFICATION-DESIGN.md, blob b56c73111d55faf0e16dea4d5e64b85ee1e7723e. Reviewed opening sections through objectives; consumer claims below are historical design evidence, not fresh source inspection. Original proposes independent package; collective packaging restriction controls until approved.

| Existing finding | Proposed disposition | Acceptance obligation |
|---|---|---|
| OVL-054 | Classification owns schemes, Standards editions, Jurisdiction authority | No duplicate registries or inferred legal applicability |
| OVL-081 | Accounting owns account semantics; Ledger Services resolves purpose | Unknown account type rejected, never default credit |
| OVL-107 | Platform distributes; Classification validates semantic content | Failed update preserves active snapshot |
| OVL-193 | Book configuration cannot override ledger invariants | Rename chart labels without changing committed identity |
| OVL-197 | Accounting purpose catalogue, Ledger Services resolution, Database uniqueness | Duplicate purpose rejected; legacy fallback only for roleless accounts |

## Semantic closure proposals

- Scheme, edition and concept identity distinct; preserve lexical codes including leading zeros. Labels are not identities. Same code in different editions requires explicit mapping.
- Hierarchy supports multiple parents; reject cycles in declared acyclic relations; associative links are not hierarchical. Bound traversal by caller resource budget, return explicit incomplete status.
- Crosswalks distinguish exact, broader, narrower, partial, unmapped and ambiguous; many-to-many mappings do not authorize automatic equivalence or monetary allocation. Weights require separate explicit evidence and exact arithmetic.
- Immutable edition snapshots retain effective and recorded times, provenance, namespace and digest. Unknown, retired, unavailable and ambiguous are distinct. Local extensions cannot impersonate authoritative schemes.
- Accounting retains chart, normal balance, recognition and purpose semantics; Commodities retains grade identity; Financial Instruments retains instrument terms; Analytics retains metric interpretation. Classification never posts or changes ledger records.
- Original design reports fixed Analytics categories and string account types; fresh source confirmation and consumer migration remain pending. Do not infer that all fixed invariant vocabularies should become configurable.

## Qualification vectors (not executed)

| Input | Expected |
|---|---|
| Code 001 | Preserve leading zeros |
| Same code across editions | Distinct references unless proven equivalent |
| A broader B, B broader A | Reject in acyclic hierarchy |
| Two valid parents | Accept |
| One-to-many crosswalk | Return candidates and evidence, no automatic posting |
| Retired code in historical report | Resolve bound historical edition |
| Missing offline edition | Unavailable, no latest-edition substitution |
| Renamed account label | Unchanged committed account identity |
| Unrecognized account type | Consumer refuses, no default credit |
| Exhausted traversal budget | Explicit incomplete/error, no silent truncation |

## Remaining gates

Full original clause comparison, source verification of chart, benchmarking and Ledger Services, individual FC prerequisite binding, package approval, migration and independent executable conformance. No new FC or Cargo edges admitted. D4 unverified.
