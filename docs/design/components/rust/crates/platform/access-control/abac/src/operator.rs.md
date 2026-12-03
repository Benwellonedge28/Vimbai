

# Typed policy operator evaluation

## 14.1 Document identity

**Work package** Typed policy operator evaluation · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/abac/src/operator.rs` · **Design path** `docs/design/components/rust/crates/platform/access-control/abac/src/operator.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `bd009ea18715ac692dbc08e1d6885d4c10337cbd` · **Review** complete

**Authority and responsible component** ABAC operator module owns predicate semantics. Common owns decimal, currency and identifier meaning.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own exact comparisons on schema-approved values and bounded collection evaluation.

## 14.3 Existing implementation

`as_number` converts numeric JSON and numeric strings to f64. `scalar_equals` supports numeric and boolean cross-type coercions. Text predicates replace unsupported inputs with empty strings. Nested attribute arrays are traversed recursively. `NotIn` uses overlap checks and `Between` sorts its two bounds via min/max.

## 14.4 Architectural design

Compile operator names to typed predicates and reject unsupported operand types at rule publication. Runtime evaluates validated typed values with explicit missing/invalid state and exact comparisons where values can affect authorisation.

## 14.5 Directory and file structure

Keep comparators in `operator.rs`, rule data typing in `rule.rs`, provenance and failure/error projection in `decision.rs`.

## 14.6 File-level specifications

Propose `compile(operator, field_schema, operand) -> Result<TypedPredicate, RuleError>` and `matches(predicate, attribute: AttributeState, budget) -> Result<bool, EvaluationError>`. Separate scalar and collection operands and explicitly support presence predicates over absent or nullable fields where configured.

## 14.7 Behavioural contracts

Same-type equality only, with compatibility conversion in the import seam. Exact decimals order under checked scale and currency policy. String matching is deterministic and uses the field's declared collation. Typed collections specify Any, All, Overlap or Disjoint by operator. Reject invalid element types according to the schema before evaluating. Return indeterminate on exhausted budget.

## 14.8 Data contracts

Preserve semantic distinctions among text, integer, boolean, exact decimal with unit, null and absent. Require ordered inclusive endpoints in the strict Between profile, with inverse legacy bounds translated before activation only when verified.

## 14.9 Financial invariants

Amounts affecting a financial threshold use exact decimals in a single authorized unit and scale. Unapproved conversions produce indeterminate policy evidence.

## 14.10 Error handling

Report unknown operator, invalid arity/bounds, type/unit mismatch, unavailable fact and resource exhaustion without copying sensitive values. Route-level denial rules live in the policy decision contract.

## 14.11 Integration

Attribute schema compiler establishes allowed operator and unit pairs. Wire and storage supply already validated operands. Keep standard pattern/collation library versions tied to policy revision when behavior matters.

## 14.12 Migration

Audit existing fuzzy numeric/text comparisons and explicitly translate safe cases. Mark approximate or mixed-unit thresholds for policy owner decision. Maintain compatibility test vectors.

## 14.13 Security and privacy

Malformed/nested collections cannot manufacture true comparisons through default empty text. Use trusted facts and safe bounded evaluation. Route refusal evidence carries stable reason without protected input data.

## 14.14 Resource management

Bound operand allocations, collection length and evaluation work under deployment parsing budgets. Validate type during compilation and charge each runtime candidate once. No fixed business limit.

## 14.15 Implementation sequence

Establish typed field schema → compile operators and preserve compatibility vectors → integrate evaluator → verify cross-platform numeric decisions.

## 14.16 Verification

Plan `invalid_type_cannot_match_empty_substring`, `exact_decimal_separates_adjacent_large_values`, `mixed_currency_threshold_is_indeterminate`, `invalid_array_does_not_pass_disjoint`, and fuzz predicate compilation.

## 14.17 Acceptance criteria

Accept exact stable decisions across SQL and runtime profiles with schema-valid inputs and typed errors for invalid pairs. D4 requires approved operator/type table and migration examples.

## 14.18 Outstanding decisions

Settle collation and optional field semantics with policy owners. Testing and freeze are pending.
