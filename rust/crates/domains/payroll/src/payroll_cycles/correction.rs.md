<!-- Payroll correction cycle calculates a distinct exact delta; planned design only, no implementation claimed. -->

# Ownership

This file owns calculation and approval of one original-linked adjustment.

# Does not own

This file does not own accepting employment inputs, recognizing Accounting or paying.

# Invariants

Keep original closed result immutable. Proposed correction requires approved HR delta, original payroll basis and verified compensation rule; calculate affected components as separate adjustment and never infer money moved from acknowledgement.

# Integration

~~~text
Approved HR correction and prior result with pay basis
   ↓
Payroll correction cycle calculates a distinct exact delta
   ↓
Payroll approval and Accounting intake
~~~

# Scalability

Enumerate impacted workers/components with scoped coverage.

# Determinism

Pin original and correction revisions, rule edition and operation.

# Resource safety

Use exact Money; no automatic remittance.

# Errors

CorrectionSourceMismatch, PriorResultMissing, RecalculationUnqualified.

# Serialization

Original/correction cycle IDs, component amounts and currency, outcome stage.

# Testing

**Proposed; NotRun.** 24→26 approved hours at USD10 leaves USD240 original, emits USD20 adjustment once and not posted or paid.
