# Consolidation authority and precedence — batch 097

Status: proposed controlling reconciliation rules, not implementation certification. Baseline 2d52888d0b9532e0b9586e251aad44dc9bfca575.

## Resolution rules
1. Preserve original requirements unless an explicit, evidence-backed disposition supersedes them. Never infer that a missing feature is obsolete.
2. Common and Calculations design contracts govern their own ownership; no implementation inspection or upstream changes authorised. Missing capability is a dependency blocker, not permission to duplicate.
3. Ledger Core validates exact effects and commitments; Ledger Services retrieves and orchestrates evidence; adapters commit atomically. Accounting owns treatment and correction intent, not a second ledger or matching engine. Earlier broad accounting reconciliation language means financial interpretation only.
4. Accounting selects applicable measurement policy, not reusable valuation algorithms. Calculations admits only unique pure cross-domain compositions after equivalence review. Generic arithmetic delegates to Common.
5. Domain profiles are examples, never dispatch keys or separate engines. All authorised consumers use the same neutral interface.
6. Historical reporting pins effective and knowledge time, scope, policy, classification, evidence and ledger snapshot. Missing is not zero. Undefined is not zero. Partial is not complete.
7. Posted means verified durable receipt bound to intent; unknown outcomes remain unknown. Equivalent retry resolves original outcome before reevaluation. Corrections preserve original history.
8. Resource limits are explicit policies with pagination, cancellation and completeness, not arbitrary constants. Security and regulatory gates remain independent.
9. Existing API compatibility is required until callers and migration evidence are verified. Preserve correct behaviour; document and correct defects, not blindly reproduce them.
10. Proposed paths and signatures are not evidence of implemented contracts. No readiness claim until executable verification passes.

## Conflict disposition
- Early amendment says accounting owns reconciliation: narrow to accounting treatment of discrepancies; ledger matching and evidence belong to Ledger Services.
- Early amendment says use calculations engines: qualify by Common-first delegation and unique admission, not blanket dependency.
- Early profiles described as normative: normative only for shared interface and treatment requirements; illustrative industry examples cannot restrict consumers.
- Earlier source tests assert zero margin and gross tax revenue: retain historical fixtures, correct target semantics under applicable policy.
- Physical measure deletion: replace with effective retirement and immutable historical definitions.

## Acceptance gates
For each conflict record source path, exact clause, target clause, owner, feature disposition, test evidence and unresolved dependency. No silent removal. Unresolved conflict blocks implementation of affected capability only. This document does not replace original ACCOUNTING-DESIGN.md.
