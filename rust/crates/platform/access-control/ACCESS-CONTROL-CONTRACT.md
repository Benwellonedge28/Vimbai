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

**Run on 2027-01-02.** The join this contract describes is the security evaluator's `evaluate_protected`, with `recheck_protected` as the barrier before an effect; no parent crate was added. `rust/crates/domains/security/tests/access_control_contract.rs` runs the cases below and IA74-06 and IA74-10 against it: a member with the role and allowing rules is permitted; changing only the Book borrows nothing; a missing attribute and a pending approval are told apart from each other and from a permit; an applicable deny wins over the grant while a deny about another resource does not apply; a person without the role is refused whatever the rules allow; and a role revoked after the decision is refused at the recheck. The fourth case (a permit with no owner decision has no power) is the evaluator's type: a `ProtectedDecision` carries no way to write.

| Case | Independent evidence expected |
|---|---|
| Member with scoped RBAC match and qualified ABAC allow | Security receives exactly one scoped input set; any effect is independently verified at its owner, never asserted from helper output. |
| Same subject and role with different Book, changing only Book | No borrowed permission; inspect both scope decisions and absence of effect for the substituted Book. |
| RBAC match plus missing required ABAC evidence or pending obligation | Distinct refusal/conditional diagnostics; no effects. Restored data or owner obligation proof must be evaluated anew on the same scope and revision. |
| An authorized permission check surfaced without a current Security owner decision | Advisory or unknown outcome only; no protected write or disclosure. |
| Role revoked between permission evaluation and required effect barrier | Current barrier prevents new dispatch; attempts already accepted use original owner outcome, not permission recalculation as a surrogate receipt. |

RBAC and ABAC maintainers must approve representations and legacy behavior; Security must verify the exact local integration; API and deployment owners must separately certify route coverage and qualified profiles. `SECURITY_CONTRACT.md` in this batch is proposed only and cannot supply that signature.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns the design for effective grants and scoped authorization inputs for protected actions.

# Does not own

This file does not own identity, tenancy lifecycle, cryptographic policy or owner mutation.

# Invariants

Observed pinned source `rust/crates/platform/access-control/abac/src/decision.rs:82` (`pub struct Decision {`): Attribute access library separately names a typed outcome record for evaluations.

Revision 74 source evidence: Pinned source rust/crates/platform/access-control/ACCESS-CONTROL-CONTRACT.md (blob 6abcaf835e0f90e99451f64010a1b00d60b00038): The pinned Access Control contract is separate from the master and compiled RBAC/ABAC crates.

Required behavior: Preserve legacy permission shapes without reinterpreting allowed plus unsatisfied obligation as executable authority.

Revision 45 source observation at 2187ba166dcc (blob 6abcaf835e0f90e99451f64010a1b00d60b00038): The access-control contract is separate from Security and Tenancy.

Proposed protected behavior: Grant decision binds Book, operation, revision, expiry and policy evidence; only final enforcement may release effects.

Current scope and qualified owner evidence are required before protected effects. History and independent authorities are not replaced by descriptive statuses.

Reconciliation rule: The contract distinguishes rule metadata, supplied decision and external business outcome; a recorded policy decision cannot prove a posting, publication or settlement.

# Integration

```text
current principal and authoritative scope
   ↓
Access Control evaluation
   ↓
Security and protected effect owner
```

# Scalability

No semantic limit is imposed on the legitimate number of scoped records or operations supported by this design. Bound working-set size, staged bytes and concurrent tasks by explicit policy; unfinished work has an incomplete state.

# Determinism

Bind version, exact inputs and stable operation identity before effects; resolve equivalent retries to the original qualified result.

# Resource safety

Use bounded, restartable work. Clean up temporary state without deleting committed evidence; do not emit sensitive bytes in logs.

# Errors

Separate refusal, conflict, incomplete evidence and unknown outcome. Preserve existing caller compatibility and do not infer commit from timeout.

# Serialization

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

Use the declared versioned owner formats. Keep stable IDs, exact typed values and immutable evidence references; a projection is not a replacement for originals.

# Testing

File-specific proposed acceptance (NotRun): Synthetic evaluation D is allowed but no independent ledger receipt exists; view displays supplied allow and posting unknown.

Proposed acceptance IDs TA04, TA08, TA09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Use the detailed acceptance and compatibility cases below. Observe owner state independently and include one realistic refusal. Proposed cases remain NotRun.

IA74-06 (NotRun): One user has an inherited grant and an explicit applicable scoped deny. Expected: Deny wins with scoped explanation. A separate policy or scope not applicable to this action must not be repurposed. IA74-10 (NotRun): Conditional rule returns compatibility allowed and an unsatisfied approval obligation. Expected: Keep existing response shape; qualified dispatch stays pending until satisfied current obligation and final Security decision.


---

[Original pinned companion retained verbatim above.]
---

## Revision 13: decision boundary on report derivatives

Authorization is assessed separately for source read, generated preview, approval, publication, export creation, package download and recipient delivery. Role names, an old download token, an approved report request or a Book/profile entitlement are not reusable proofs for all stages. Each decision is scoped to actor, audience, immutable edition and projection, Book perimeter, operation and current policy/entitlement epoch. Tenancy establishes authoritative scope; Access Control supplies applicable rights; Security supplies policy disposition; Documents and Reporting verify those results but do not grant rights themselves.

At asynchronous effect boundaries, compare the currently authorized epoch against the bound projection and recipient; if stale, pause and recompute or refuse without disclosing bytes or existence. A replacement download link cannot revive a revoked right. Apply recipient changes to a fresh scoped attempt, not an old approval. Keep separately authorized audit access to committed historic disclosures without reinstating the original access. See [Reporting](../../domains/reporting/REPORTING-DESIGN.md).


### Revision 74: Identity and permission qualification

Pinned source rust/crates/platform/access-control/ACCESS-CONTROL-CONTRACT.md (blob 6abcaf835e0f90e99451f64010a1b00d60b00038): The pinned Access Control contract is separate from the master and compiled RBAC/ABAC crates.

Proposed: Preserve legacy permission shapes without reinterpreting allowed plus unsatisfied obligation as executable authority.

Acceptance: IA74-06 (NotRun): One user has an inherited grant and an explicit applicable scoped deny. Expected: Deny wins with scoped explanation. A separate policy or scope not applicable to this action must not be repurposed. IA74-10 (NotRun): Conditional rule returns compatibility allowed and an unsatisfied approval obligation. Expected: Keep existing response shape; qualified dispatch stays pending until satisfied current obligation and final Security decision.
