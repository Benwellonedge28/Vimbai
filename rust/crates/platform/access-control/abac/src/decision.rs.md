# decision.rs

**Contract:** TRUST5-077 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/abac/src/decision.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Evaluate bounded qualifying comparisons, preserving deny, required approvals, warnings and applicable defaults distinctly.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

AbacEvidenceIndeterminate blocks positive use.

## Acceptance fixture TRUST5-077-A1

Deny dominates allow; exhausted budget cannot create positive result.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/access-control/abac/src/decision.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/decision.rs). Start at the pinned review anchor **struct EvaluationContext**, line 19; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/access-control/abac/src/decision.rs:82` (`pub struct Decision {`): Attribute evaluation exposes a typed Decision record separately from an evaluation context.

Revision 74 source evidence: Pinned source rust/crates/platform/access-control/abac/src/decision.rs (blob b4cf3de9dabd6d048648fa1f31f4447a584745f2): The Decision has allowed, blocked, effects and obligations fields. Matched denies override, while warnings and required approvals remain separate obligations.

Required behavior: Require qualified consumers to inspect unresolved mandatory conditions, obligations and final Security decision instead of relying on allowed alone.

Revision 45 source observation at 2187ba166dcc (blob b4cf3de9dabd6d048648fa1f31f4447a584745f2): Legacy deny overrides and approvals are returned as obligations.

Proposed protected behavior: A required and unfulfilled approval must prevent protected effect, even with allow from other rules.

Revision 38 source observation at 2187ba166dcc (blob b4cf3de9dabd6d048648fa1f31f4447a584745f2): ABAC accepts context attributes including department.

Proposed protected behavior: Resolve scope/version from trusted evidence; assignment or manager title is not a grant.

Revision 21, source observation at 2187ba166dcc (Git blob b4cf3de9dabd6d048648fa1f31f4447a584745f2): evaluate_exact can return no result for a rule set beyond the explicit budget; rule precedence records deny before approval, warning and allow.

Proposed protected behavior: Freeze attribute provenance and ruleset revision. An absent or untrusted decisive attribute cannot silently authorize a protected operation. An incomplete rule set is Indeterminate. Security must enforce required obligations at commit, not interpret warnings or calculation completion as an owner action.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: Administrative decision history retains recorded input context reference, supplied outcome and separate obligations as distinct metadata; a prior decision is not current permission.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/access-control/abac/src/decision.rs
   ↓
protected caller, owner, or authorized reader
```

# Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

# Serialization

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

Versioned scoped IDs and effective/revision cuts. Preserve exact decimal strings with their currency or time unit, and explicit missing and withheld states where applicable.

Protected representation: Return normalized mechanism outcome and obligation set with policy and evidence digests; sensitive attribute payload stays with its owner.

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

# Testing

File-specific proposed acceptance (NotRun): Synthetic historical decision D1 shows allowed and later supplied outcome D2 denied; retain both records, and do not report current allow from D1.

Proposed acceptance IDs TA08, TA09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs WF02, WF11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs BT04, BT16, BT17 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.

IA74-06 (NotRun): One user has an inherited grant and an explicit applicable scoped deny. Expected: Deny wins with scoped explanation. A separate policy or scope not applicable to this action must not be repurposed. IA74-09 (NotRun): Evaluation includes supported false, absent, stale, wrong-type and non-authoritative attributes. Expected: Keep states distinct; unresolved mandatory conditions cannot result in executable permission. IA74-10 (NotRun): Conditional rule returns compatibility allowed and an unsatisfied approval obligation. Expected: Keep existing response shape; qualified dispatch stays pending until satisfied current obligation and final Security decision.


---

[Original pinned companion retained verbatim above.]

---

# F1625 · rust/crates/platform/access-control/abac/src/decision.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/decision.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/decision.rs.md)

Source Git blob: b4cf3de9dabd6d048648fa1f31f4447a584745f2. Companion SHA-256: cea9ab035c3d62aeb36658df979dfdce5a184a2bd31071b4929902f53f0395e4.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/Cargo.toml): vimbai_abac. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct EvaluationContext, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/decision.rs#L19)
- [fn new, L30](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/decision.rs#L30)
- [fn with_attribute, L40](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/decision.rs#L40)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


### Revision 74: Identity and permission qualification

Pinned source rust/crates/platform/access-control/abac/src/decision.rs (blob b4cf3de9dabd6d048648fa1f31f4447a584745f2): The Decision has allowed, blocked, effects and obligations fields. Matched denies override, while warnings and required approvals remain separate obligations.

Proposed: Require qualified consumers to inspect unresolved mandatory conditions, obligations and final Security decision instead of relying on allowed alone.

Acceptance: IA74-06 (NotRun): One user has an inherited grant and an explicit applicable scoped deny. Expected: Deny wins with scoped explanation. A separate policy or scope not applicable to this action must not be repurposed. IA74-09 (NotRun): Evaluation includes supported false, absent, stale, wrong-type and non-authoritative attributes. Expected: Keep states distinct; unresolved mandatory conditions cannot result in executable permission. IA74-10 (NotRun): Conditional rule returns compatibility allowed and an unsatisfied approval obligation. Expected: Keep existing response shape; qualified dispatch stays pending until satisfied current obligation and final Security decision.

---

## Reconciled contract: Policy restriction and approval decisions

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Policy restriction and approval decisions

### 14.1 Document identity

**Work package** Policy restriction and approval decisions · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/abac/src/decision.rs` · **Design path** `rust/crates/platform/access-control/abac/src/decision.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `06098d4518863bd3a7c4355e689cf5be2fcc477a` · **Review** complete

**Authority and responsible component** ABAC combines rule evidence. The composed service owns authorization and the approval workflow owns independent approval records.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own deterministic result aggregation and diagnostics. Policy restrictions may constrain an existing baseline permission and emit obligations.

### 14.3 Existing implementation

`evaluate` scans applicable rows, collects matching effects and reports a single deciding name and deduplicated obligation strings. `allowed` is true for warnings and approval requirements when Deny does not apply. Missing, mismatched and unknown inputs produce detailed non-match reasons. `RuleSet::for_resource` filters disabled rules before evaluation.

### 14.4 Architectural design

Maintain separate policy-result and final authorization types. Gather every relevant approval rule as verifiable evidence. Fail closed for unknown facts on protected actions. Keep the legacy JSON shape at the existing compatibility seam.

### 14.5 Directory and file structure

`decision.rs` evaluates compiled rules, `operator.rs` compares typed operands, `rule.rs` supplies the ordered index, and boundary composition resolves obligations at commit.

### 14.6 File-level specifications

Propose `evaluate(&PolicySnapshot, &VerifiedFacts, &EvaluationBudget) -> Result<Restriction, PolicyError>`. Outcomes contain stable effect, rule IDs/versions, required obligation IDs, warnings and protected reasons. Define safe public result projection separately.

### 14.7 Behavioural contracts

Evaluate matching scope/resource/action and validate provenance. Return Deny for a matching denial, indeterminate for required unverifiable evidence, PendingApproval while any matched obligation remains unresolved, and Pass otherwise. The composed authority still requires the baseline permission. Verify identical results under equivalent rule input order.

### 14.8 Data contracts

Use scope- and digest-bound rule/approval references. Bind obligations to policy revision and normalized command. Audit evidence retains stable rule identifiers and redactable structured reasons. Internal messages are untrusted text.

### 14.9 Financial invariants

Policy evidence may depend on exact amount or period. A satisfied obligation does not change posting requirements or permit a changed command.

### 14.10 Error handling

Distinguish invalid policy, stale policy, missing/invalid required attributes, denied request and pending approval. Prevent negative-case authorization by falling through to a legacy allow default.

### 14.11 Integration

API/tenant composition passes verified facts. Storage consumes completed obligations and revision checks in the same write transaction. Offline application must verify approver and policy freshness evidence locally.

### 14.12 Migration

Keep existing compatibility serialization until caller behavior is measured. Switch each route only after evidence confirms that warnings, approvals and no-match outcomes map as authorized under the new policy.

### 14.13 Security and privacy

Restrict full evaluations to an authorized scope view. Require independent eligible approver and no replay for approval consumption. Separate user-facing reason messages from protected troubleshooting evidence.

### 14.14 Resource management

Bound maximum evaluated work and reported evidence by deployment policy. Preserve critical denial or approval status if the optional explanation is truncated.

### 14.15 Implementation sequence

Validate typed rules/facts → create stable restriction result → connect approval consumption → migrate compatibility envelope → verify enforcement outcomes.

### 14.16 Verification

Plan `warn_does_not_grant_permission`, `all_matching_approval_obligations_are_kept`, `missing_required_fact_denies`, `active_deny_precedes_obligations` and `old_approval_cannot_authorize_new_digest`.

### 14.17 Acceptance criteria

Accept when the legacy envelope cannot authorize a protected mutation and all required rule evidence remains verifiable. D4 requires the workflow owner, approved precedence and route migration contract.

### 14.18 Outstanding decisions

Approve optional attribute semantics and obligation lifecycle. Security and resilience freeze require concurrent use and restart evidence. No tests executed.
