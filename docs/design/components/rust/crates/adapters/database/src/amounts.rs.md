# amounts.rs — implementation contract

Status: D2 candidate; unclaimed local draft; not frozen.
Source: `rust/crates/adapters/database/src/amounts.rs`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `9941b1974277eb25c87a7d838a22e01cefcd8077`. Full source inspected. Proposed interfaces require consumer reconciliation.

Own the database boundary conversion to common::Money, not currency semantics or arithmetic. Existing amount and stored_amount convert JSON Number through f64, default failed conversion to zero; stored_amount also defaults missing/null to zero. wire uses to_fixed(6). Preserve decimal string interoperability; inspect common Money and MONEY.md before fixing representation.

Proposed parse_amount(raw: &RawDecimal, policy: &AmountFieldPolicy, budget: &DecimalBudget) -> Result<Money, AmountFault>; encode_amount(value: &Money, policy: &AmountFieldPolicy) -> Result<String, AmountFault>. RawDecimal retains original lexical digits; if JSON parsing has already lost precision reject numeric input in strict mode rather than reconstructing it. Validate sign, digits, exponent and scale using checked arithmetic and configured allocation budgets before parsing. Required missing/null is Missing; optional absence becomes zero only under explicit field policy; invalid never becomes zero. Persist canonical exact decimal plus currency/unit and policy revision where schema requires them. Quantization belongs to accounting policy, not adapter: require explicit scale, rounding rule and residual handling; do not silently round on wire. Legacy six-place projection is versioned and rejected if loss would occur without approved rounding. No fixed business digit ceiling; budget failures are explicit and retryable with authorized resources.

Migration: inventory numeric versus string fields, preserve original bytes and provenance; already rounded values cannot be reconstructed, flag for reconciliation. Never alter posted balances silently. Consumers: read.rs and domain services; common Money authority and wire contracts pending inspection. Errors Missing, Invalid, PrecisionLost, ScaleViolation, BudgetExceeded, CorruptStoredAmount. Sanitize field identifiers and never log amounts by default.

Acceptance criteria:
1. Integer 9007199254740993 survives exact lexical ingestion.
2. Long decimal string round trips unchanged in value.
3. Missing required amount fails.
4. Explicit optional absence alone defaults to zero.
5. Malformed stored value quarantines record.
6. Lost numeric precision cannot be represented as exact.
7. Scale above six is preserved by exact profile.
8. Rounding requires named policy and residual evidence.
9. Huge exponent fails before allocation exceeds budget.
10. SQLite/PostgreSQL/wire round trips preserve value and unit.

Freeze gate: resolve canonical types, nested instructions and actual consumers; verify acceptance criteria and approve exact digest before freeze.
