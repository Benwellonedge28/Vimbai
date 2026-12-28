# Batch 81 — Standards original closure review

Proposed dispositions only. Pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3.

## Evidence
- common/standards/STANDARDS-DESIGN.md blob 15f8923e25d4163a8f2c3c89e8f33e550484bbed: opening 14,000 characters and heading inventory (65 numbered sections) reviewed. Independent package proposal remains subject to collective package approval.
- domains/accounting/src/standards.rs blob e9d3c383d375815a9db61c4bd7807cfec0b557d6: selected source excerpts confirm embedded JSON catalogue parsed through OnceLock, empty-list fallback, delete/create configuration and policy replacement, and deletion of prior organisation compliance checks before storing new ones. Transaction boundaries not established by excerpts. Original design reports default pass semantics; full check body still requires review.
- domains/accounting/src/measures.rs blob dc3b7145293f51943be5b280100db4183e46ec63: opening source confirms six source kinds, three measurement units, 5000-row default installation scan and silent zero fallback on malformed document/tax amounts. These are Accounting/Units migration concerns, not Standards algorithms.

## Existing finding review scopes
Retain CO-09 / DA-19 and existing links in STANDARDS-ADOPTION-CONTRACT.md. Proposed dispositions do not supersede original finding text.
| ID | Proposed contribution | Evidence required |
|---|---|---|
| OVL-074 | Edition-aware standards references and adoption metadata; Accounting owns interpretation. | Verify actual framework consumers and requirement coverage. |
| OVL-149 | Versioned requirement references and explicit capability evidence, not catalogue presence. | Map applicable provisions to owning implementations and independent tests. |
| OVL-154 | Standards supplies adoption evidence; Taxation owns enacted rules and Accounting tax recognition. | Verify tax policy selection and historical adoption evidence. |
| OVL-187 | Standards references measurement requirements; Valuation and Financial Math own model computation, Accounting owns selection. | Verify model version, inputs, policy and reproducibility. |

## Contract refinement
Separate issuer, standard, edition, amendment, provision, adoption and implementation capability identities. Store immutable revisions with effective and recorded intervals, source digest and distribution rights. Adoption is scoped by authority, entity class and period; publication is not adoption. Partial supersession preserves unaffected provisions. Return unknown, unavailable, ambiguous or conflicting evidence explicitly. A capability claim must bind provision revision, implementation revision, supported scope and verification evidence; catalogue presence is never compliance. Compliance owns assessment records, Audit owns independent assurance, Accounting owns policy and recognition. No reverse domain imports, no duplicate ledger or accounting engine. Licensed normative text is distributed only with rights; metadata and permitted references may be retained separately. No new FCs or edges admitted.

## Acceptance vectors (not executed)
| Case | Expected |
|---|---|
| Unknown standard vs known edition with no applicable provisions | Distinct typed outcomes |
| Published edition not yet adopted | No automatic applicability |
| Partial amendment | Unaffected provisions remain resolvable |
| Retroactive adoption recorded after knowledge cutoff | Excluded from as-known view; restated view explicitly labelled |
| Conflicting adoption claims | Conflict or explicit policy resolution, never input-order selection |
| Requirement with no test evidence | Unverified, never pass by absence |
| Repeat compliance assessment | Previous evidence preserved by owning domain |
| Offline missing edition | Unavailable, no latest substitution |
| Restricted normative text | No unauthorised redistribution |
| Registry update | Historical report references remain reproducible |

## Remaining prerequisites
18 candidate FCs require individual binding. Full clause comparison, catalogue asset audit, full compliance evaluation body review, consumer inventory, package approval, rights verification and executable qualification remain open. See EDITION-AND-ADOPTION.md and STANDARDS-ADOPTION-CONTRACT.md. No source modification or D4 promotion.
