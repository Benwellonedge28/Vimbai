# Domain Security contract: protected operations

**Proposed repository-side reconciliation at `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`. Owner review required.** Access Control Design §§2.1, 6 and 70 names this exact target and treats separately held local functionality as authoritative. This draft does not reconstruct or replace that inaccessible contract. If an approved local version exists, compare and integrate with the local owner before accepting any part of this draft; do not overwrite it. Security Design §§4, 7, 10–19, 20–25 and 35 supply the controlling intent. Logical fields below are not Rust symbols, wire fields or storage columns.

## Decision ownership and scope

The Domain Security evaluator owns protective composition and the resulting decision. Platform Identity attests current actor/session/factor assurance; Domain Identity attests scoped economic-party facts only. Tenancy attests current membership, and Books supplies current Book identity/lifecycle and scope. RBAC supplies the required permission baseline; ABAC supplies applicable rule outcomes and obligations. Workflow or the established approval authority attests completion of an obligation. Application orchestrates. Ledger Services coordinates financial operations; Ledger Core solely owns financial posting and its canonical effect; the approved persistence owner attests durability. No role result, risk score, MFA display status, audit event or compatibility simulation may authorize a protected operation independently.

Inputs: canonical operation and parameters, actor/session, tenant/Book and resource identity, applicable authority revision, trusted time/freshness, policy profile and revision, budget, independently attested facts, and any approval/step-up evidence. The caller must not fill missing required identity, amount, scope, or provenance with a default. Exact typed money and the original canonical operation are preserved across all approval and execution boundaries. No assumption that input receipt IDs were generated or verified by the owner.

## Evaluation and effect boundary

1. Resolve the declared route profile and exact operation, including authority for its mode. If admission, requisite facts, scope, policy revision, or canonicalization is uncertain, stop before dispatch. Gate protected replay and status access too; tracking a known attempt does not confer disclosure rights.
2. Bind current authority and operation to the evaluation. Require RBAC baseline and the applicable Book rules; consume bounded ABAC outcomes. A required model with incomplete evidence is indeterminate, not inapplicable. A denial takes precedence. A pending obligation yields no executable permission. Externally returned outcomes use a disclosure policy and do not expose private attributes or decision rules.
3. Accept step-up or approval only from the named issuing authority for the same actor, operation, tenant, Book, policy revision, and applicability window. Preserve separation of duties. A changed operation, expired proof, or revoked authority invalidates its proposed use. Legacy simulations, compatibility MFA, and historical KYC status cannot satisfy positive assurance. Current evidence from one path does not qualify other aliases or modes.
4. Pass the protective outcome to orchestration. Before the effect owner accepts the operation, required authority must still be current at the qualified owner/persistence barrier. If the deployment cannot attest this barrier for its mode, keep the protected effect unavailable. The policy evaluator does not post, delete, issue a financial receipt, or implement storage. A durable acknowledgement requires approved effect-owner and persistence evidence.
5. If execution was already accepted or its outcome is uncertain, cancellation, revocation or an unsuccessful response must not be reported as proof of no effect. Use the original attempt identity with its outcome owner; never resubmit on ambiguity. Apply current disclosure authorization to the result independently, keeping the actual owner outcome unchanged if disclosure is refused.

## Access evidence and compatibility

The evaluator's audit record may bind opaque scope, operation and policy revision references, evidence provenance, outcome class, and authorized owner handoff reference. Exclude credentials, raw factors, private attributes and payment/document contents; use authorized audit custody, not telemetry. Decisions for legacy first-match simulations are informational. Offline staging may record intent within its approved scope but may not claim a protected effect without qualified current authorization and outcome evidence; no new crypto, online access, or offline profile is activated by this contract.

## Acceptance gates (Not Run)

| Owner | Independent check | Blocking result |
|---|---|---|
| Security, RBAC and ABAC | Fully scoped approval binds one operation. Changing only its revision or amount must cause no owner dispatch, while the original qualified tuple can reach the owner. | Reused approval, defaulting or indeterminate execution. |
| Platform Identity and API | Same protected request with verified current factor versus a compatibility-only status. Inspect trusted assurance origin and owner dispatch. | A legacy or unknown assurance is accepted, or alias falls back. |
| Security, Services and persistence | Fence a revocation before the effect barrier, then separately deny disclosure after a confirmed effect; compare owner effect/receipt and audit. | First case changes owner state; second fabricates a failure receipt, reverses the effect or leaks the result. |
| API, Gateway and deployment | Compare exact inventoried protected methods and aliases across admitted ingress modes; confirm independent owner evidence for each. | Untraced method, topology, route ordering, backing semantics or mandatory feature. |

No source, build, deployment, factor, key-provider, replay, or transaction tests were run. Review shall identify exact approved local contract, crate ownership, allowed target/provider dependencies and actual persistence handoff before implementation sign-off.


## Batch 116 reconciliation: authority review before protected implementation

This document remains a repository-side proposal. The exact governing `SECURITY_CONTRACT.md` was not present at the pinned repository path. Acquire the governing copy, map clauses and confirm owner signoff before treating this draft as policy authority. A positive legacy evaluator result cannot admit a protected action. A commit guard is preparation, not evidence of effect; verify live bindings at the commit boundary and reconcile an ambiguous result through the original attempt. See the [cutover gates](../../../../review/BATCH-116-CUTOVER-GATES.md).

