# Exact Money and bounded ingress

Pinned source: [rust/crates/common/src/money.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/money.rs). Git blob `26ce98e6c0dde373f2e631422e5a35ef0e399f94`.

**Observed at the pin.** Money wraps BigDecimal and serializes as strings; measure_plain_decimal preflights shape/resource use, exact rounding and remainder arithmetic remain centralized.

**Implementation and preservation contract.** Do not route large tokens through float or duplicate semantics elsewhere; explicit resource budgets separate from numeric meaning; wire compatibility versioned.

**Acceptance and floor.** Round-trip precision beyond 15 digits, JSON string, negative rounding ties, exact allocation remainder and bounded-input rejection separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Batch 101 readiness rider: Exact amount admission

[Review scope](../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `26ce98e6c0dde373f2e631422e5a35ef0e399f94`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Common owns representation; the Book posting adapter owns currency scale and resource policy.

**Typed input and preconditions:** BookId, CurrencyCode, Scale, CanonicalDecimal, DigitBudget.

**Required result:** A USD minor-unit adapter represents 12.34 as 1234 at scale2, and passes exact Money to the existing canonical boundary.

**Failure/no-effect boundary:** Reject excess precision or budget violation before allocations with financial effects; never infer ISO or scale from amount.

**Acceptance cases (NotRun):**

- B101-01-A: USD12.345 refuses before journal submission.
- B101-01-B: A value beyond 15 significant digits round-trips under exact supported policy.


## Batch 103 readiness rider: No exactness by float re-encoding

[Review scope](../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `26ce98e6c0dde373f2e631422e5a35ef0e399f94`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Common owns Money. Protected adapter owns ingress policy and never changes legacy from_json.

**Typed input and preconditions:** QualifiedAmountInput with state PresentText, Absent, Null or Invalid, plus DigitBudget, currency and target scale.

**Required result:** Only bounded decimal strings enter the exact protected path. Normalize negative zero to numerical zero; serialize qualified handoff as canonical decimal text. Reject excess nonzero fraction rather than rounding at admission.

**Failure/no-effect boundary:** Invalid type, null, absent, excessive digits and precision mismatch are separate typed outcomes. A valid numerical zero cannot stand in for any of them.

**Acceptance cases (NotRun):**

- B103-01-A: Decimal string 9007199254740993.01 parses unchanged with sufficient budget; unquoted input of same digits is refused in this profile.
- B103-01-B: Null is MissingAmount rather than 0; text 0 is accepted, and USD 0.001 is rejected for exact scale 2.


## Exact money parsing and pre-allocation validation

### Ownership

This file owns decimal grammar, typed validation result and input-budget measurement.

### Does not own

This file does not own currency policy, financial interpretation, or transport authorization.

### Invariants

Preserve legacy Money::from_json accepting Null as zero and numeric compatibility conversion. Qualified text rejects invalid and excessive input before decimal construction; require distinct absent, null, explicit zero and invalid outcomes. A caller-required exact value never crosses an intermediate float; no rounding on parse.

### Integration

~~~text
Decimal text plus parsing budget and admission profile
   ↓
Exact money parsing and pre-allocation validation
   ↓
Exact Money callers
~~~

### Scalability

Bound input bytes, scale and digit work explicitly by configured profile; report budget rather than rewriting amounts.

### Determinism

Same text, grammar edition and budget yield same normalized exact value or field reason.

### Resource safety

Use safe Rust, pre-scan bounded input, and omit raw sensitive field values from diagnostics.

### Errors

NullNotAllowed, InvalidDecimal, DigitBudgetExceeded.

### Serialization

Exact decimal text, optional presence state and stable typed reason.

### Testing

**Proposed; NotRun.** 9007199254740993.0100001 round-trips from text. Blank, null and zero differ; over-budget digits fail before construction.
