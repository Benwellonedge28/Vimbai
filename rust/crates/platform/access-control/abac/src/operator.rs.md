# operator.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A number in a rule is compared exactly, so a limit of 1000000000000000.01 is that limit. Text that is a number still counts as one; `nan` and `inf` do not. The tests in `rust/crates/platform/access-control/abac/src/tests.rs` hold the comparisons.

**Contract:** TRUST5-078 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/abac/src/operator.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Keep comparison behavior and arity compatibility; qualify exact typed operands through approved schema with explicit invalid vs false.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

AbacOperandUnqualified cannot fall through to permit.

## Acceptance fixture TRUST5-078-A1

Replace numeric fact with equal display string: required predicate becomes unqualified.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/access-control/abac/src/operator.rs:46](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/access-control/abac/src/operator.rs#L46).

Observed source: Pinned operator parser explicitly returns None for unrecognized operator text.

Required boundary: Unsupported operator text is not a default comparison and must remain a typed invalid rule definition; compatibility aliases preserve exact known operator identity without creating an authority outcome.

**File-specific proposed acceptance (NotRun):** Toy parser accepts documented operator alias gt and returns None for a placeholder unsupported operator name. No protected decision or rule registration asserted.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/access-control/abac/src/operator.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/operator.rs). Start at the pinned review anchor **enum Operator**, line 12; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 74 source evidence: Pinned source rust/crates/platform/access-control/abac/src/operator.rs (blob bd009ea18715ac692dbc08e1d6885d4c10337cbd): Compiled ABAC operator and decision files include ordinary and exact evaluation interfaces; new contracts retain legacy behavior separately.

Required behavior: Prevent implicit Money or FX conversion and avoid equating missing input to false for required checks.

Revision 45 source observation at 2187ba166dcc (blob bd009ea18715ac692dbc08e1d6885d4c10337cbd): Compatibility mismatch becomes reported non-match.

Proposed protected behavior: Protected condition reading withheld or invalid type must not turn a required denial check into permit.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/access-control/abac/src/operator.rs
   ↓
protected caller, owner, or authorized reader
```

## Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

## Serialization

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

## Testing

Proposed acceptance IDs TA08, TA10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.

IA74-09 (NotRun): Evaluation includes supported false, absent, stale, wrong-type and non-authoritative attributes. Expected: Keep states distinct; unresolved mandatory conditions cannot result in executable permission. IA74-11 (NotRun): Two equal-looking amounts use different currencies and no qualified conversion context. Expected: Return incomparable/indeterminate, not an implicit allow via conversion. Exact same-currency boundary can be evaluated.


---




---

## F1628 · rust/crates/platform/access-control/abac/src/operator.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/operator.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/operator.rs.md)

Source Git blob: bd009ea18715ac692dbc08e1d6885d4c10337cbd. Companion SHA-256: c03a1d3bbacf02d7936e24c9fc0cd866a0e06c8fe0dc25d0bfac8a95a3d2d2a7.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/Cargo.toml): vimbai_abac. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [enum Operator, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/operator.rs#L12)
- [fn parse, L30](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/operator.rs#L30)
- [fn value, L50](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/operator.rs#L50)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


#### Revision 74: Identity and permission qualification

Pinned source rust/crates/platform/access-control/abac/src/operator.rs (blob bd009ea18715ac692dbc08e1d6885d4c10337cbd): Compiled ABAC operator and decision files include ordinary and exact evaluation interfaces; new contracts retain legacy behavior separately.

Proposed: Prevent implicit Money or FX conversion and avoid equating missing input to false for required checks.

Acceptance: IA74-09 (NotRun): Evaluation includes supported false, absent, stale, wrong-type and non-authoritative attributes. Expected: Keep states distinct; unresolved mandatory conditions cannot result in executable permission. IA74-11 (NotRun): Two equal-looking amounts use different currencies and no qualified conversion context. Expected: Return incomparable/indeterminate, not an implicit allow via conversion. Exact same-currency boundary can be evaluated.

---

## Reconciled contract: Typed policy operator evaluation

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Typed policy operator evaluation

### 14.1 Document identity

**Work package** Typed policy operator evaluation · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/abac/src/operator.rs` · **Design path** `rust/crates/platform/access-control/abac/src/operator.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `bd009ea18715ac692dbc08e1d6885d4c10337cbd` · **Review** complete

**Authority and responsible component** ABAC operator module owns predicate semantics. Common owns decimal, currency and identifier meaning.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own exact comparisons on schema-approved values and bounded collection evaluation.

### 14.3 Existing implementation

`as_number` converts numeric JSON and numeric strings to f64. `scalar_equals` supports numeric and boolean cross-type coercions. Text predicates replace unsupported inputs with empty strings. Nested attribute arrays are traversed recursively. `NotIn` uses overlap checks and `Between` sorts its two bounds via min/max.

### 14.4 Architectural design

Compile operator names to typed predicates and reject unsupported operand types at rule publication. Runtime evaluates validated typed values with explicit missing/invalid state and exact comparisons where values can affect authorisation.

### 14.5 Directory and file structure

Keep comparators in `operator.rs`, rule data typing in `rule.rs`, provenance and failure/error projection in `decision.rs`.

### 14.6 File-level specifications

Propose `compile(operator, field_schema, operand) -> Result<TypedPredicate, RuleError>` and `matches(predicate, attribute: AttributeState, budget) -> Result<bool, EvaluationError>`. Separate scalar and collection operands and explicitly support presence predicates over absent or nullable fields where configured.

### 14.7 Behavioural contracts

Same-type equality only, with compatibility conversion in the import seam. Exact decimals order under checked scale and currency policy. String matching is deterministic and uses the field's declared collation. Typed collections specify Any, All, Overlap or Disjoint by operator. Reject invalid element types according to the schema before evaluating. Return indeterminate on exhausted budget.

### 14.8 Data contracts

Preserve semantic distinctions among text, integer, boolean, exact decimal with unit, null and absent. Require ordered inclusive endpoints in the strict Between profile, with inverse legacy bounds translated before activation only when verified.

### 14.9 Financial invariants

Amounts affecting a financial threshold use exact decimals in a single authorized unit and scale. Unapproved conversions produce indeterminate policy evidence.

### 14.10 Error handling

Report unknown operator, invalid arity/bounds, type/unit mismatch, unavailable fact and resource exhaustion without copying sensitive values. Route-level denial rules live in the policy decision contract.

### 14.11 Integration

Attribute schema compiler establishes allowed operator and unit pairs. Wire and storage supply already validated operands. Keep standard pattern/collation library versions tied to policy revision when behavior matters.

### 14.12 Migration

Audit existing fuzzy numeric/text comparisons and explicitly translate safe cases. Mark approximate or mixed-unit thresholds for policy owner decision. Maintain compatibility test vectors.

### 14.13 Security and privacy

Malformed/nested collections cannot manufacture true comparisons through default empty text. Use trusted facts and safe bounded evaluation. Route refusal evidence carries stable reason without protected input data.

### 14.14 Resource management

Bound operand allocations, collection length and evaluation work under deployment parsing budgets. Validate type during compilation and charge each runtime candidate once. No fixed business limit.

### 14.15 Implementation sequence

Establish typed field schema → compile operators and preserve compatibility vectors → integrate evaluator → verify cross-platform numeric decisions.

### 14.16 Verification

Plan `invalid_type_cannot_match_empty_substring`, `exact_decimal_separates_adjacent_large_values`, `mixed_currency_threshold_is_indeterminate`, `invalid_array_does_not_pass_disjoint`, and fuzz predicate compilation.

### 14.17 Acceptance criteria

Accept exact stable decisions across SQL and runtime profiles with schema-valid inputs and typed errors for invalid pairs. D4 requires approved operator/type table and migration examples.

### 14.18 Outstanding decisions

Settle collation and optional field semantics with policy owners. Testing and freeze are pending.
