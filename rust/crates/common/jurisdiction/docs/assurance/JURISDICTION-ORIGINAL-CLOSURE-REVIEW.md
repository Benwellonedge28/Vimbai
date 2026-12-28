# Batch 80 — Jurisdiction original closure review

Status: proposed dispositions; no closure or D4 promotion. Pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3.

## Evidence
- rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md, blob 0d6c56d878649ac717061b1866a3c49567cf1ccf: opening 12,500 characters and heading inventory reviewed, sections 1–62. Original independent package proposal remains subordinate to ADR-003/R1 and package approval.
- rust/crates/domains/taxation/src/rates.rs, blob e2312166f5f632813cfb632680fbef19cf6a16b9: source reviewed. default_rate returns 20 for unknown type; percent_for falls back to table. applicable selects first matching string and inclusive date window; flag_is_on defaults true for missing or malformed flag. split rounds tax to two decimals. These are consumer migration issues, not algorithms to move into Jurisdiction. Existing tests deliberately preserve defaults; replace only through approved migration and differential evidence.

## Existing finding dispositions
| ID | Proposed disposition | Acceptance and outstanding evidence |
|---|---|---|
| OVL-054 | Jurisdiction owns authority claims; Standards owns editions/adoption; Classification owns schemes. | Same territory may have multiple scoped authorities; no automatic standards adoption. Verify consumers and approve identity interfaces. |
| OVL-107 | Common owns semantic validation; platform reference data owns acquisition, distribution and durable activation. | Invalid update cannot replace active snapshot; offline historical lookup reproduces previous evidence. Verify platform interface. |
| OVL-154 | Taxation owns applicable tax rule and tax bases; Accounting owns recognition and reconciliation; reporting consumes results. Jurisdiction supplies authority references; Standards supplies adoption evidence. | Missing enacted rule is unresolved, not 20%; overlapping rules require explicit precedence or conflict. Inspect provision calculation and migrate consumers. |

## Proposed contracts and boundaries
Identity is namespace plus stable identifier, not display name, country code or coordinates. Revisions retain effective and recorded intervals, authority scope, source and digest. Distinguish territory, legal system, authority and claim; a graph may contain competing claims without asserting recognition. Validate hierarchy cycles only for relations declared acyclic. A resolution returns unique, ambiguous, unknown, unavailable or conflicting evidence; never invent a legal conclusion. Context may include residence, incorporation, supply, origin and destination as separately sourced assertions; do not collect precise location unnecessarily. Taxation selects rules; Security evaluates access; Accounting recognizes amounts; Ledger Core preserves committed evidence. Runtime/storage own activation and distribution; Common consumes immutable snapshots. No new package or FC admission.

## Acceptance vectors (not executed)
| Case | Expected |
|---|---|
| Two authorities claim same territory at same time | Both scoped claims retained, no arbitrary winner |
| Alias maps to two identities | Ambiguous, require namespace/context |
| Historical correction recorded after query knowledge time | Excluded from as-known result |
| Missing tax rule for a valid jurisdiction | Taxation reports unresolved; no default rate |
| Two overlapping tax rules, reversed input order | Same explicit precedence result or conflict |
| Invalid effective date or malformed active flag | Typed rejection, not implicit active |
| Offline snapshot lacks requested revision | Unavailable, no current-edition substitution |
| Cross-border purchase | Preserve distinct origin, destination, residence and authority references |
| Registry update changes boundary | Existing committed evidence unchanged |

## Remaining prerequisites
18 existing candidate FCs remain subject to individual binding; no new edges. Full original clause comparison, compliance/tenancy/security consumer source review, tax provision review, package approval, authoritative dataset coverage and executable verification remain open. See AUTHORITY-AND-VALIDITY.md and AUTHORITY-CLAIM-CONTRACT.md; this supplement does not replace them.
