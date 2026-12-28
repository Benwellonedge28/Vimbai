# Batch 77 — Currency original-design closure review

Status: proposed design dispositions, not approved closure. Pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Original CURRENCY-DESIGN.md retrieved (63,400 characters; blob 5182f7e3b4c568b4928582775f023bce7c8ae712); reviewed opening and heading inventory, not every normative clause. Fresh iso_currencies.rs blob c16034b4a11abc8c199742f77ce7c98422919e23: static three-field definitions, JSON catalogue, test checks count >150 and sorted order, not authoritative completeness. Existing ZWL test does not establish current legal status. No external catalogue comparison performed.

## Original section reconciliation (provisional)
| Original sections | Destination and required decision |
|---|---|
| 1–6 | Preserve existing root Common; proposed vimbai_currency package conflicts with pending package allocation; do not register yet. |
| 7–9 | Namespaced stable identities, historical and custom units; do not equate code with identity. |
| 10–14 | Exact arithmetic, explicit cash/settlement quantization, six-place wire boundary, immutable redenomination history. |
| 15–20 | Jurisdiction references and immutable registry snapshots; platform owns acquisition/distribution; offline resolution pins revision. |
| 21–24 | Security verifies provenance; runtime supplies budgets; Internationalisation owns display; Wire owns JSON. |
| 25–27 | Ledger validates declared effects; Banking approves rates; Book configuration belongs to application. |
| 28–35 | Typed errors, compatibility migration, tests, benchmarks, documentation and independent gates; no readiness promotion. |

## Existing finding dispositions
| Finding | Subject | Proposed ownership | Acceptance obligation |
|---|---|---|---|
| OVL-052 | FX translation | Currency converts supplied rates; Accounting selects translation policy; Banking approves rates. | Historical versus closing rate selection remains external; reject missing evidence. |
| OVL-057 | Presentation | Internationalisation formats; Currency supplies denomination metadata. | Changing locale preserves exact amount and identity. |
| OVL-066 | Fixed FX | Market Data supplies dated observations; no fabricated fallback. | Missing historical observation returns typed absence. |
| OVL-107 | Reference data | Currency validates immutable definitions; platform distributes snapshots. | Invalid signature or ambiguous revision cannot activate. |
| OVL-122 | Exact ingress | Money parses exact decimals; Wire and Database preserve representation. | 9007199254740993 and malformed input never become rounded or zero. |
| OVL-129 | Wire contracts | Typed currency values independent of JSON; adapter preserves legacy shape. | Native and HTTP equivalent typed results. |
| OVL-200 | Rate authority | Retain ADR-012 Banking approval and Accounting recognition. | Revised observations cannot silently alter historical recognition. |

## Concrete interface and migration obligations
- `IsoCurrency` static lifetime cannot represent arbitrary downloaded revisions. Keep legacy lookup as compatibility adapter; new lookup takes explicit snapshot and effective date and returns a typed identity or ambiguity/absence error.
- `catalogue()` JSON shape is a compatibility boundary, not the canonical registry. Preserve count and field names for existing callers until migration; add typed enumeration with explicit resource budget.
- `decimal_places` must not silently assume two places in authoritative paths. Distinguish unknown currency, unspecified minor units and actual zero minor units. Keep cash rounding separate from accounting precision.
- Test source completeness by comparing exact identity/revision sets against authenticated edition evidence; count and sortedness are insufficient. Reject duplicate active aliases within namespace/time scope; retain withdrawn entries for replay.
- Same-code conversion is not proof of same identity across revisions. Require explicit redenomination ratio and provenance; do not infer a rate. No mutation of committed history.

## Closure gates
Full original body comparison, exact FC prerequisite binding, consumer inventory, approved packaging and executable tests remain pending. Seven finding dispositions are proposed; no original status changed and no dependency edge admitted. No source changes or tests executed.
