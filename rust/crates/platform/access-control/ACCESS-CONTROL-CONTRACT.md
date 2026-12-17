# Access Control family contract

**Proposed integration design · repository pin `ddae2b599eecf9032955ce2d6fa2698e358ccd1d` · Not signed off.** Implements the documentation target named by Access Control Design §8; §§5–7, 33, 40–41, 46–54, 57–65 and 69 constrain ownership. This text describes owner handoffs, not Rust interfaces or authorization to deploy.

## Scope and decision handoff

Platform Access Control is the existing RBAC and ABAC family. It may describe and resolve permission facts. Tenant membership, Book lifecycle, credentials/factors, workflow approvals, economic Identity facts and independent Audit each remain with their owner. Domain Security consumes qualified outputs and owns protective composition. Application orchestration is the only consumer-facing route to a protected effect unless the approved profile explicitly names another boundary that passes equivalent verification. Ledger Core remains sole financial posting authority. Do not add a parent crate, parallel policy store, conditional `authorization/` crate, or reverse dependency into Security; the current evaluator already demonstrates composition under Domain Security. Reconsider architecture only if an approved owner reconciliation establishes a genuine function without ownership.

1. The trusted caller resolves exact subject, authoritative tenant and Book, resource kind and identity, canonical action, operation context, profile and time. Scope contains no inferred tenant/Book membership or privilege inferred from an alias or human title.
2. Collect scoped RBAC results with authority revision, then required ABAC results from declared schemas and approved producers, retaining effect, applicability and obligations. Route registration must state exactly which evaluators are required. Closed or detached Books, stale snapshots, missing mandatory data and invalid permission names never acquire default authority.
3. Package these scoped permission facts for Domain Security under the evaluated tuple. Distinguish denied, conditional, indeterminate, not applicable and a permission-level match; do not invent a new wire enum. Denial and unknown required evidence cannot be overridden by another helper's allow. A model may be inapplicable only when the approved profile says so, not because a lookup failed.
4. Display and simulation may expose only policy-approved explanations. Administrative RBAC or ABAC changes require their own authorization; return success only after the proper owner acknowledges an approved change. Changes invalidate affected cached facts; expiry or revocation is checked at consumption. Roles, rule revisions and authority are never recomposed from stale client claims.

## Snapshots and migration

Facts bind issuer, evaluated time, revision, scope and canonical resource/action. Do not combine evidence from mixed revisions where the profile requires a consistent pair; reacquire the full required set rather than resurrect an older allow. Caller-owned compatibility facades retain old fields and diagnostics but cannot qualify new effects. Offline read/simulation and staging use only expressly admitted profile behavior. Historical allow remains historical after revocation. No source, persistence API, credential store or exact local Security interface is defined here.

## Acceptance (Not Run)

| Case | Independent evidence expected |
|---|---|
| Member with scoped RBAC match and qualified ABAC allow | Security receives exactly one scoped input set; any effect is independently verified at its owner, never asserted from helper output. |
| Same subject and role with different Book, changing only Book | No borrowed permission; inspect both scope decisions and absence of effect for the substituted Book. |
| RBAC match plus missing required ABAC evidence or pending obligation | Distinct refusal/conditional diagnostics; no effects. Restored data or owner obligation proof must be evaluated anew on the same scope and revision. |
| An authorized permission check surfaced without a current Security owner decision | Advisory or unknown outcome only; no protected write or disclosure. |
| Role revoked between permission evaluation and required effect barrier | Current barrier prevents new dispatch; attempts already accepted use original owner outcome, not permission recalculation as a surrogate receipt. |

RBAC and ABAC maintainers must approve representations and legacy behavior; Security must verify the exact local integration; API and deployment owners must separately certify route coverage and qualified profiles. `SECURITY_CONTRACT.md` in this batch is proposed only and cannot supply that signature.
