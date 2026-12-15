# Regression fixtures 072
Unexecuted target specifications; preserve correct legacy capabilities, not defects.

## 072-01 — Capital precision
Input: 1000 shares at 123456789012345678.90155.
Expected: 123456789012345678901.55 exact.

## 072-02 — Capital split
Input: 1100 consideration, 1000 nominal, 100 premium.
Expected: balanced prepared intent.

## 072-03 — Capital mismatch
Input: 1101 consideration, 1000 nominal, 100 premium.
Expected: reject inconsistent intent.

## 072-04 — Share transfer
Input: secondary transfer with no entity effect.
Expected: explicit no-post decision.

## 072-05 — Ownership ratio
Input: 250 and 750 equal-right shares.
Expected: 25% and 75%.

## 072-06 — Zero shares
Input: zero denominator.
Expected: undefined ownership ratio.

## 072-07 — Dividend history
Input: USD 100 and EUR 100.
Expected: separate totals absent conversion.

## 072-08 — Dividend cancellation
Input: declared 100 then cancelled.
Expected: historical declaration retained; outstanding zero when cancellation lawful.

## 072-09 — Numeric ordering
Input: 9, 100, -2, -10.
Expected: 100, 9, -2, -10.

## 072-10 — Dimension evidence
Input: A revenue 100, B revenue 300.
Expected: aggregate 400, not repeated input.

## 072-11 — Duplicate dimension
Input: A selected twice.
Expected: reject or deduplicate explicitly.

## 072-12 — Historical membership
Input: department closed after report date.
Expected: include when applicable at date.

## 072-13 — Equal allocation
Input: 900, two eligible targets, approved equal method.
Expected: 450 each.

## 072-14 — Headcount allocation
Input: 900, headcounts 1 and 2.
Expected: 300 and 600.

## 072-15 — Missing driver
Input: headcount method without counts.
Expected: indeterminate, no equal fallback.

## 072-16 — Zero cost denominator
Input: all costs zero.
Expected: undefined proportion with reason.

## 072-17 — Framework comparison
Input: same label, different effective measurement rules.
Expected: structured difference.

## 072-18 — Equivalent principles
Input: different labels, equivalent rule identity.
Expected: no fabricated difference.

## 072-19 — Unknown framework
Input: unregistered standard reference.
Expected: unsupported, not empty compliance.

## 072-20 — Disclosure completeness
Input: missing required disclosure evidence.
Expected: not certified.

## 072-21 — Currency missing
Input: new configuration lacks currency.
Expected: require authoritative configuration.

## 072-22 — Framework missing
Input: new configuration lacks applicable framework.
Expected: no silent IFRS default.

## 072-23 — Configuration lookup
Input: target after first 1000 records.
Expected: complete scoped lookup.

## 072-24 — Policy history
Input: framework changes after report date.
Expected: historical report retains original revision.

