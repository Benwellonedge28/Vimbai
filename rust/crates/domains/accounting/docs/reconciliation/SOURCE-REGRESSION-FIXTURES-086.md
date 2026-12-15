# Batch 086 — unexecuted acceptance specifications

### A086-01: Control account movement consistency
Given the relevant scoped evidence, exercise `bookkeeping.rs` compatibility or its replacement. Expected: Opening 100, credit sale 50, receipt 30 yields closing 120; each after balance is 150 then 120.

### A086-02: Control account classification
Given the relevant scoped evidence, exercise `bookkeeping.rs` compatibility or its replacement. Expected: Unknown account type returns review, not creditor totals.

### A086-03: Control account interest
Given the relevant scoped evidence, exercise `bookkeeping.rs` compatibility or its replacement. Expected: Payable 100 plus authorised interest 5 yields 105 in both views.

### A086-04: Control account contra
Given the relevant scoped evidence, exercise `bookkeeping.rs` compatibility or its replacement. Expected: Unlinked contra cannot extinguish a receivable.

### A086-05: Control account provenance
Given the relevant scoped evidence, exercise `bookkeeping.rs` compatibility or its replacement. Expected: Caller totals alone cannot certify reconciliation.

### A086-06: Control account scope
Given the relevant scoped evidence, exercise `bookkeeping.rs` compatibility or its replacement. Expected: USD and EUR are not summed without translation evidence.

### A086-07: Control account ordering
Given the relevant scoped evidence, exercise `bookkeeping.rs` compatibility or its replacement. Expected: Same-day movements reproduce identical ordered balances.

### A086-08: Control account completeness
Given the relevant scoped evidence, exercise `bookkeeping.rs` compatibility or its replacement. Expected: 2001 records remain discoverable.

### A086-09: Compound tax prerequisites
Given the relevant scoped evidence, exercise `taxes.rs` compatibility or its replacement. Expected: Missing mandatory predecessor produces indeterminate, not reduced tax.

### A086-10: Compound tax identity
Given the relevant scoped evidence, exercise `taxes.rs` compatibility or its replacement. Expected: Duplicate selected rule cannot double charge.

### A086-11: Compound tax rounding
Given the relevant scoped evidence, exercise `taxes.rs` compatibility or its replacement. Expected: Gross 115.50 equals net plus all tax lines exactly.

### A086-12: Compound tax simulation
Given the relevant scoped evidence, exercise `taxes.rs` compatibility or its replacement. Expected: Missing expense mapping returns configuration gap with zero writes.

### A086-13: Compound tax agency
Given the relevant scoped evidence, exercise `taxes.rs` compatibility or its replacement. Expected: Collected agency tax does not create revenue or expense.

### A086-14: Compound tax historical rules
Given the relevant scoped evidence, exercise `taxes.rs` compatibility or its replacement. Expected: Later rate changes do not alter historical result.

### A086-15: Compound tax base
Given the relevant scoped evidence, exercise `taxes.rs` compatibility or its replacement. Expected: Discount applicability differs by verified rule, not fixed assumption.

### A086-16: Compound tax precision
Given the relevant scoped evidence, exercise `taxes.rs` compatibility or its replacement. Expected: High precision rate is not silently truncated to display precision.

### A086-17: Tax zero movement
Given the relevant scoped evidence, exercise `tax_ledger.rs` compatibility or its replacement. Expected: Complete empty movement snapshot shows confirmed zero.

### A086-18: Tax shared account
Given the relevant scoped evidence, exercise `tax_ledger.rs` compatibility or its replacement. Expected: Two taxes sharing account retain separate attribution.

### A086-19: Tax ambiguous settlement
Given the relevant scoped evidence, exercise `tax_ledger.rs` compatibility or its replacement. Expected: Ambiguous payment cannot select first obligation.

### A086-20: Tax historical rate
Given the relevant scoped evidence, exercise `tax_ledger.rs` compatibility or its replacement. Expected: Two effective rates remain traceable in one interval.

### A086-21: Tax settlement replay
Given the relevant scoped evidence, exercise `tax_ledger.rs` compatibility or its replacement. Expected: Equivalent retry returns original receipt.

### A086-22: Tax settlement conflict
Given the relevant scoped evidence, exercise `tax_ledger.rs` compatibility or its replacement. Expected: Changed amount with same identity returns conflict.

### A086-23: Tax ledger scope
Given the relevant scoped evidence, exercise `tax_ledger.rs` compatibility or its replacement. Expected: Cross-authority obligations cannot silently offset.

### A086-24: Tax settlement noncustody
Given the relevant scoped evidence, exercise `tax_ledger.rs` compatibility or its replacement. Expected: Recording payment invokes no transfer operation.
