# Consumer independence implementation gates

Normative refinement of the master design, subject to authoritative upstream contracts. No consumer-specific dispatch, imports, allowlists or business rules keyed by caller identity. Authentication and authorization remain mandatory and independent of accounting treatment selection.

## Interface and execution
- Accept canonical Common economic facts by reference or declared value contract, with scope, stable recognition identity, evidence, effective time, policy revision and requested operation. Do not invent a second canonical fact model.
- Resolve treatment by economic substance and applicable approved policy. Unknown or ambiguous facts return unsupported or review required; no default treatment or fabricated value.
- Return typed decision, evidence, posting intent and outcome. A prepared decision is not a committed posting. Ledger Core validates, adapter commits atomically, Ledger Services verifies receipt and supplies authoritative queries.
- Keep transport, scheduling, storage, security enforcement and regulatory rule evaluation outside accounting semantics. Inject neutral ports at composition boundaries; no dependency on consumers.
- Preserve legacy signatures through compatibility adapters; do not propagate legacy JSON or Graph requirements into the neutral semantic engine. Retire only after caller and historical fixture verification.
- Extension registration is versioned and policy governed; no arbitrary code execution or bypass of invariants. Missing Common or Calculations capability is an explicit gap, not permission to duplicate.

## Acceptance gates (not executed)
1. A synthetic previously unknown authorized consumer uses the same contract without accounting source edits.
2. Identical facts, scope, policy and evidence from two authorized consumers produce equivalent accounting decisions; transport identity does not change treatment.
3. Unauthorized consumer is denied by trusted authorization; spoofed caller labels cannot change policy.
4. Equivalent retry returns original outcome; conflicting recognition identity fails; unknown commit outcome is resolved authoritatively.
5. Unknown fact schema or policy returns explicit unsupported/review outcome; no silent fallback.
6. New dimension and nested organization are accepted under validated policy without fixed book-kind dispatch.
7. Local and remote adapters preserve decision semantics and receipt binding; offline provisional state never implies global commitment.
8. Dependency graph contains no consumer imports in semantic engine; upstream Common and Calculations designs remain unchanged.
9. Legacy protected posting, recovery, idempotency and period closure callers pass regression fixtures before cutover.
10. Resource exhaustion returns explicit bounded outcome without truncating authoritative results silently.
