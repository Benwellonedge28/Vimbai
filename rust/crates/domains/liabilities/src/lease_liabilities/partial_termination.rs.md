<!-- Partial lease termination preserves remaining basis by edition; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified comparison of terminated and retained portions.

# Does not own

This file does not own asset retirement, approving legal change or posting.

# Invariants

Identify approved amendment, original basis and exact scope of terminated portion. Preserve original historical carrying state. Proposed retained basis remains separate from independently qualified owner receipt, so no inferred Assets or posting effect.

# Integration

~~~text
Approved amendment and comparable carrying basis
   ↓
Partial lease termination preserves remaining basis by edition
   ↓
Liabilities and owner review
~~~

# Scalability

Page impacted links without suppressing missing valuation.

# Determinism

Pin lease components, currency and original terms.

# Resource safety

Do not silently truncate or rewrite old results.

# Errors

TerminationBasisMissing, RetainedMismatch, OwnerReceiptUnknown.

# Serialization

Lease/edition/component, exact before, terminated and retained amounts.

# Testing

**Proposed; NotRun.** 1000 less qualified 300 gives proposed 700. Missing valuation blocks successor without hiding original.
