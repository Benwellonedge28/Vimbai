# Revision 211 preservation evidence (draft)

Compared GitHub PR #113 at bb8995bea3503857de54f74d5d905d69419bbdb5 against main at ddae2b599eecf9032955ce2d6fa2698e358ccd1d and the four supplied ZIP parts.

- All four ZIPs passed CRC checks. Their union contained 941 unique paths; all 940 payloads matched SHA256SUMS. Duplicate paths, missing manifest entries and hash mismatches: none.
- The 945 canonical source-register statements match text in their seven original repository designs, including both Domain Identity masters. Source-text preservation does not adjudicate conflicts or demonstrate that later draft requirements are covered.
- A separate comparison confirmed that the package's 21 top-level design and assessment documents are not exact Git-blob matches. This does not prove feature absence. Preserve the archive and do not import it wholesale: archived snapshots, work-in-progress decisions and production authorities are distinct.
- The [expanded Domain Identity master](../rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md) is the proposed landing point for the appendix covering the 28 focused Identity decisions I206 through I211. The original [Domain Identity design](../rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md) remains untouched. Check the proposed tests independently; no implementation acceptance was executed.
- The archive and PR both describe B201-01 through B201-05; see [the prior disposition](BATCH-116-PRESERVATION-AUDIT.md). None is qualified for implementation closure by this attachment alone. Confirm no-detach and association scope against governing ADR-010, and confirm exactly which authority/adapter owns and verifies each mutation, receipt, and single-writer cutover before release.
- The owner confirmed no verified, approved standalone SECURITY_CONTRACT.md is available. The [consolidated candidate](../rust/crates/domains/security/SECURITY_CONTRACT.md) integrates the six supplied sources and remains provisional pending review and approval.
- Still open: clause-level semantic equivalence and signed owner dispositions across the full archive, exact routes/interfaces and provider qualification, and accountable review and approval of the Security consolidation. Keep draft; no code, active workflows, or runtime behavior changed.

## Exact Security source files

| Revision 211 file | SHA-256 from verified archive manifest |
|---|---|
| SECURITY.md | `abe55fdcdeb4e0cd2f90061efec7282b4fa000f6b93c0a76aac72ebfc7881879` |
| AUTHORITY-PORT-CONTRACTS.md | `ea77f215c155a638cfc7a06d94a2d9fcf6223e1296f0a0e8e4653a6b80761db3` |
| SECURITY-PUBLICATION-AND-EVIDENCE.md | `6114f5310ddba870e518acc71c4c853cd07ea7e9112fea031a12d6aedf2b7e08` |
| SECURITY-REMAINING-FAMILIES.md | `d1e0727cb677ba9a7d5f714e90c7c03d9f9be8650affb171d4d4fd560989008e` |
| IMPLEMENTATION-BLOCKER-REGISTER.md | `6406762384d32642913481b35bab2cfebc26a0623f36fe695581cddbd9080ed9` |
| MIGRATION-AND-ACCEPTANCE.md | `42e846b331fee3aab62034a265bef2a38d071f43c2a47012d22b3af038d2ade8` |


## Follow-up: original Domain Identity §§51–65 and Security boundary review

The expanded master now maps each of the 15 original sections 51 through 65 to its expanded counterpart and carries forward the original §58 acceptance outcomes as explicit NotRun fixtures. Five additional guardrail rows cover original §§1–7 and §§44–50; archive rows I206–I211 remain unchanged in substance. Both original Git designs remain byte-preserved as prefixes in the proposed merge. This is a preservation map with known compatibility gates, not exhaustive resolution of every archive proposal.

The Security review corrected an imprecise inherited phrase: Ledger Core defines and validates the effect and proof semantics, but does not write durable state. Qualified execution and persistence commit; Ledger Services verifies the resulting evidence; Security does not issue a financial receipt or treat Workflow progress as approval. This review does not substitute for owner approval.

## Four-part archive disposition

The four independent ZIPs contain 226, 239, 238 and 238 entries, respectively. All four passed ZIP validation; together they contain 940 SHA-256-verified payloads plus one checksum manifest, with no duplicate paths. Every payload is accounted for by role below. The archives remain the preservation reference. Do not copy private source material, historical audit rows or superseded vendor/package layouts into the public repository merely to obtain a file count.

| Archive lane | Count | Reconciliation disposition |
|---|---:|---|
| Current design/checkpoint Markdown at the root | 21 | Review by authority lane below. Preserve proposals and relevant residual risks; the archive is not automatically authoritative. |
| Root source/requirement CSV registers | 52 | Retain as trace evidence. The 945 canonical statement texts all match the corresponding preserved repository designs; positional/lexical keys do not prove that later draft decisions were adopted. |
| Revision change notes | 205 | Preserve as decision history, not instructions to apply all earlier revisions. Latest active dispositions and approved Git/ADR authority govern. |
| Historical snapshots | 643 | Preserve immutably in the supplied ZIP parts. Never let older snapshots override current designs or historical binaries/wire data. |
| Original and corroborating evidence files | 19 | Preserve independently from proposed designs and apply scope/redaction requirements before reuse. Source coverage does not prove tests or live behavior. |
| Checksum manifest | 1 | Verified exact payload membership and content; integrity is not approval. |

### Disposition of all 21 current root documents

| Archive documents | Repository destination and review result |
|---|---|
| SECURITY, AUTHORITY-PORT-CONTRACTS, SECURITY-PUBLICATION-AND-EVIDENCE, SECURITY-REMAINING-FAMILIES | [Consolidated Security contract](../rust/crates/domains/security/SECURITY_CONTRACT.md) and [protected route/provider register](BATCH-118-PROTECTED-ROUTE-QUALIFICATION.md). Draft; explicit role/entitlement composition, current authority, separate policy-vs-financial receipts and backend rollout gates. |
| IMPLEMENTATION-BLOCKER-REGISTER, IMPLEMENTATION-READINESS-ASSESSMENT, MIGRATION-AND-ACCEPTANCE, INTEGRATION-CONFORMANCE-MATRIX | [Preservation audit](BATCH-116-PRESERVATION-AUDIT.md) and [cutover gates](BATCH-116-CUTOVER-GATES.md). Preserve B201-01–05 and G01–15 as owner/disposition checks, not automatic closures. D4 and production activation remain unqualified. |
| DOMAIN-IDENTITY, IDENTITY-FEATURE-PRESERVATION, PLATFORM-IDENTITY | Preserve [original](../rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md), [expanded](../rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md) and [platform](../rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md) designs. The mapped Domain Identity additions are proposed; Platform Identity remains the credential/session authority. Interrupted disclosure, economic attestations and historic evidence cannot produce login assurance. No identity reference retirement before scoped compatibility. |
| BOOKS, TENANCY, BOOKS-EXTRACTION-AND-TENANCY | [Books design](../rust/crates/platform/books/BOOKS-DESIGN.md), [Tenancy design](../rust/crates/platform/tenancy/TENANCY-DESIGN.md), [ADR-010](../docs/decisions/ADR-010-tenancy.md). Preserve one writer, stable Book IDs, no attached-Book fallback and no ordinary detach/reassignment. Books lifecycle and Offline Sync replication cannot each become state writers. No writer cutover without isolated restore, original identity and current scope evidence. |
| ACCESS-CONTROL, OWNERSHIP-AND-CONTRACTS, OWNERSHIP-REFINEMENTS | [Access Control design](../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md) and Security contract. Existing roles/assignments/rule semantics remain with Access Control; immutable verified compilation is not a second mutable entitlement authority. Unclassified route, missing mandatory fact or stale policy cannot silently widen a grant. Consumer independence does not override protocol constants, bounds or accepted owner boundaries. |
| COMMON-BOUNDARY-RECONCILIATION, FINANCIAL-AUTHORITY-RECONCILIATION | [Common](../rust/crates/common/COMMON-DESIGN.md), [Ledger Core](../rust/crates/kernel/ledger-core/LEDGER-DESIGN.md), [Ledger Services](../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md), [Accounting](../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). Preserve exact Money and qualified conversions, financial invariants, durable effect verification and Accounting recognition as separate authorities. No code or foundational changes. |
| README, EVIDENCE-AND-ISSUES | [Repository adoption](BATCH-118-REPOSITORY-ADOPTION.md) and this report. Preserve the archive as reference; disclose unresolved requirements instead of selecting a draft as canonical. |

This is a document-by-document disposition of the four parts, not an exhaustive semantic approval of every proposal or a rewrite of the three neighboring ownership lanes. The original repository designs and their live implementation remain untouched by this overlay, except append-only text in existing master paths.
