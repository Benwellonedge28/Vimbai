# Regression specifications 092 (not executed)

1. **Repeated account selection** — A,A with movement 100; expected: 100 or explicit duplicate rejection.
2. **Distinct accounts** — A=100 B=50; expected: 150.
3. **Snapshot race** — commit between account reads; expected: single snapshot or explicit retry.
4. **Historical classification** — account reclassified after cutoff; expected: historical classification.
5. **Malformed receivable** — amount=invalid; expected: invalid evidence, not zero.
6. **Missing payable** — amount absent; expected: unavailable.
7. **Confirmed zero payable** — complete empty obligations; expected: verified zero.
8. **Malformed tax** — closing invalid; expected: invalid evidence.
9. **Missing tax count** — count absent; expected: unknown count.
10. **Zero tax count** — complete no accounts; expected: verified zero count.
11. **Zero revenue** — profit=-10 revenue=0; expected: undefined margin.
12. **Positive revenue** — profit=25 revenue=100; expected: 25 percent.
13. **Negative revenue** — revenue=-100; expected: policy-defined signed ratio or undefined.
14. **Partial draft scan** — truncated page with no drafts; expected: partial, not complete.
15. **Pending approval** — unposted approval state; expected: explicit lifecycle count.
16. **Unknown status** — unrecognised state; expected: review, not silently dropped.
17. **Draft search** — authorized draft; expected: draft label.
18. **Unauthorized draft** — denied scope; expected: no disclosure.
19. **Cross-book search** — same reference in other book; expected: no cross-scope hit.
20. **Historical obligation** — settlement after cutoff; expected: exclude later settlement.
21. **Mixed currency** — USD 100 EUR 50; expected: separate or evidenced conversion.
22. **Missing measure dependency** — unknown measure ID; expected: explicit dependency problem.
23. **Continuous reporting** — open period; expected: available snapshot.
24. **External consumer** — same facts and authority; expected: same result independent of consumer.
