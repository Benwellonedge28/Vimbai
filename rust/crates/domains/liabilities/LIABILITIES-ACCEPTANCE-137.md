# Ownership

This file owns integrated acceptance for the remaining 442 parsed Rust-target companions. Pinned baseline: `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. These scenarios are proposed, not run.

# Does not own

This file does not own implementation, activation approval, production performance limits, business policy approval or any other domain’s result.

# Invariants

Preserve stable identities and all legacy Treasury and Payables behavior. At the pin, [Treasury debt_management.rs](../treasury/src/debt_management.rs) uses Common Money internally but assumes monthly repayment and emits certain lossy display numbers in quick amortisation. [Accounting accruals.rs](../accounting/src/accruals.rs) verifies original and reversal journal evidence. [IFRS provisions.rs](../../calculations/ifrs/src/provisions.rs) uses legacy floating point and defaults absent or invalid probability to true; its status is not qualification for a new liability. The Liabilities crate is design-only at this pin.

# Integration

```text
Pinned legacy tests, owner fixtures and proposed contracts
   ↓
Liabilities independent acceptance
   ↓
implementation and upgrade gate
```

Implementation order: scoped obligation register and terms; qualified schedules and measurement; verified settlement/financial outcome links; then migration and reproducibility acceptance. No phase publishes qualified results before its prerequisites pass.

# Scalability

No semantic limit is imposed on legitimate obligations, schedule lines, holdings scopes or historical portfolio volumes. Measure growth independently from policy execution budgets; page and apply backpressure explicitly.

# Determinism

Use pinned seed, owner editions, scopes, clocks and amount representation. Compare full outcomes and independent receipt bindings, not totals alone.

# Resource safety

Use isolated test stores and fixtures, checked units, safe Rust and explicit budgets. Do not copy production credentials or records into test runs.

# Errors

Track NotRun, Blocked, Failed and Passed independently; statically valid documents do not promote runtime readiness.

# Serialization

Fixtures carry versioned scope, owner and operation IDs; quantities use exact unit/currency evidence and null/zero/unknown distinctions.

# Testing

## Handoff qualification

D137-C: USD80 invoice against USD100 accrual leaves USD20 unbilled; reject supplier mismatch and duplicate replay.

Pinned owner: `rust/crates/domains/liabilities/LIABILITIES-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## D137-A

**Identity, recognition and classification (NotRun).** Register contract C revision 2 with verified obligations L1 USD100 and L2 USD50 in the same Book. Replay the identical operation and retain exactly two IDs. Retarget L1's confirmation to another Book or omit qualifying Accounting evidence: retain the prior state without classifying the record as recognized. A report issued at revision 2 remains reproducible after a revision 3 reclassification.

## D137-B

**Schedules and precise currency exposures (NotRun).** Test a USD1,000 term loan whose approved principal installments are USD150, USD250 and USD600 on irregular dates. Preserve terms, their exact sum and prior editions; legacy monthly Treasury response remains unchanged. Add ZWG500: report separate denominated exposures without approved FX. A qualified reporting-currency conversion may use only a valid explicit rate/basis; missing or stale returns unavailable, not 1.

## D137-C

**Accrual and payable overlap (NotRun).** Accepted service supports a USD100 accrual. A verified USD80 invoice applies to the same original obligation, leaving USD20 unbilled and USD80 invoiced under approved Accounting treatment, not USD180 owed. Same invoice import replay does not increase either amount. Preserve original journal, use approved reversal/correction linkage and exclude an invoice with wrong supplier or scope.

## D137-D

**Provision evidence compatibility (NotRun).** For USD80 best estimate with omitted or invalid probable flag, reproduce legacy Calculations response unchanged; its default true may label the row recognized. A qualified new assessment without explicit probability evidence returns EvidenceMissing and cannot request posting. Explicit false and explicit qualified true are distinguishable, with the recognition decision still owned by Accounting.

## D137-E

**Lease change and independent evidence (NotRun).** An accepted lease has USD1,000 recognized carrying amount, and an independently approved partial termination measures USD300 attributable to termination. Keep original edition and show proposed USD700 retained under the fixture basis. Asset update, liability measurement and committed financial effects are independent outcomes: one receipt cannot approve all. Missing valuation input blocks qualified new measurement, not retrieval of prior one.

## D137-F

**Settlement and lost reply (NotRun).** For USD1,000 principal plus USD70 separate eligible charges, observe actual USD240 paid. Before allocation the liability component outcome remains unapplied. Approved allocation of USD200 principal and USD40 eligible charges yields USD800 and USD30 remaining respectively. Replaying original receipt after a lost reply applies no second effect; replacing its currency/recipient conflicts. Ledger posting remains unconfirmed until its original receipt is matched.

## D137-G

**Offline and cutoff (NotRun).** Capture a candidate settlement offline with cached policy and rate revision 4; owner withdraws authority before reconnect at revision 5. Do not mutate authoritative liability or mark payment verified; retain provisional state and rejection evidence. A second operation with a known prior commit but delayed notification resolves original ID without new effect. Preserve report view when a later correction is backdated.

## D137-H

**Migration and regression (NotRun).** Maintain exact Treasury legacy API shapes, including historically lossy display conversions, without accepting binary float as authoritative money. Import equal row counts and exact total but swap two unrelated supplier IDs; refuse migration activation. Use receipt-level comparisons and maintain all original lineage. Benchmarks measure seeded scale and correctness without artificial business caps.
