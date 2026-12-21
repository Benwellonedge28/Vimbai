# Ownership

This file owns eleven acceptance scenarios for Common exact, temporal and encoding boundaries.

# Does not own

This file does not own new implementations, business acceptance, storage publication or cryptographic design.

# Invariants

Use fixed typed inputs with exact expected values, unit and qualification state. Only compatibility fixtures may use documented legacy defaults.

# Integration

```text
Versioned value fixtures and explicit context
   ↓
Common primitive acceptance harness
   ↓
Exact outcomes, typed error and compatibility evidence
```

# Scalability

No semantic limit is imposed on fixture magnitude; include high-precision amounts and configured budget exhaustion separately.

# Determinism

Pin time, ordering, schema and rounding context before comparing observed and expected behavior.

# Resource safety

Use synthetic fixtures and bounded resources; run only functional known-answer tests for standard digest integration.

# Errors

Keep Pass, Failed, Blocked and NotRun separate. Failed exact conversion cannot pass via lossy fallback.

# Serialization

Capture scheme, exact encoded values, declared contexts and typed failures without storing personal data.

# Testing

## Handoff qualification

CM111-01: replay USD12, USD-5 and USD3 to USD10 without double application or EUR mixing.

Pinned owner: `rust/crates/common/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

Cases below follow verified source inventory at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. No proposed scenario was run in the current handoff.

## CM111-01

**Accumulation | NotRun.** USD 12 plus USD -5 plus USD 3 gives USD 10. Resuming does not repeat USD -5; an EUR row is refused instead of folded into USD and overlapping coverage cannot claim a complete sum.

## CM111-02

**Compatibility | NotRun.** Preserve old decoder behavior for legacy null and division-by-zero fixtures. For the qualified path distinguish Null, explicit zero and DivisionByZero, and fail a lossy conversion when caller required exactness.

## CM111-03

**Cryptography | NotRun.** Compare complete whole/chunked representations using published known-answer input/output pairs and an approved established implementation. Interrupted input is Incomplete, not proof of full integrity.

## CM111-04

**Encoding | NotRun.** Round-trip exact decimal text 9007199254740993.0100001, original bytes with leading zeros, explicit Null and absent field. Never let an intermediate float or zero default change values.

## CM111-05

**Errors | NotRun.** Test invalid amount, unsupported scale and digit-budget exhaustion. Each retains distinct typed code, sanitized field, no raw secret content and no fabricated numeric result.

## CM111-06

**Foundation | NotRun.** Two caller roles request identical admitted primitive input and context. Their output and error must be identical; role-specific policy belongs outside Common.

## CM111-07

**Monetary | NotRun.** USD 10 with weights [1,1,1] at increment 0.01 and declared first-position residual gives 3.34, 3.33, 3.33. Preserve exact total and decline EUR/USD addition. Unknown weight is not zero weight.

## CM111-08

**Numeric | NotRun.** Exact 1/3 yields a rational or NonTerminating as specified; explicitly quantizing to two places yields 0.33 and signed residual. Compare huge values differing in the last digit without converting to float.

## CM111-09

**Primitives | NotRun.** Equal text in different namespaces is not the same ID. Compare [1,2) and [2,3) with zero overlap; exhausting a fixed sequence refuses instead of wrapping.

## CM111-10

**Temporal | NotRun.** A timestamp without offset where an absolute instant is required stays ambiguous. A declared local civil date remains a date. Fixed-clock rerun yields the same instant without sampling system time.

## CM111-11

**Validation | NotRun.** A blank numeric string, explicit null, zero and digit-budget exhaustion each follow their declared distinct outcome. Configure smaller budget to ensure checks happen before costly construction.
