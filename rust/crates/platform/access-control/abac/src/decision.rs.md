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
