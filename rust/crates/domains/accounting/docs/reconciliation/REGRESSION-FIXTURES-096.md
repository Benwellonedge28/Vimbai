# Batch 096 — 24 unexecuted regression specifications

1. **Custom premises measure:** Posted rent 300 increases premises by 300; unrelated inventory purchase does not.
2. **Draft rent:** Draft 50 leaves committed premises unchanged.
3. **Draft count:** One visible draft increments count by one.
4. **Promotion:** Committed promotion removes draft count and adds effect exactly once.
5. **Retry:** Equivalent promotion retry does not add another effect.
6. **Assets versus cash:** Receivable and inventory excluded from cash measure.
7. **Historical cash:** Later cash classification does not change earlier report.
8. **Unknown source:** Explicit unsupported outcome; no zero fallback.
9. **Unknown classification:** Invalid classification refused.
10. **Unused valid classification:** Complete empty selection yields verified zero.
11. **Missing dependency:** Explicit dependency failure.
12. **Duplicate name:** Concurrent same scoped name creates at most one definition.
13. **Cross-book name:** Same name in separate authorised books permitted.
14. **Retirement:** Retired margin absent from current list.
15. **Historical retirement:** Earlier report reproduces retired revision.
16. **Dependent retirement:** Reject or explicitly migrate dependent definitions.
17. **Repeat retirement:** Equivalent retry resolves original outcome.
18. **Definition provenance:** Revenue exposes source, types and window.
19. **Derived provenance:** Profit exposes revenue and costs dependency revisions.
20. **Metadata privacy:** Storage internals excluded from public definition.
21. **Unauthorised provenance:** Restricted dependencies do not leak through errors.
22. **Missing date:** Explicit validation failure.
23. **Invalid date:** Reject malformed reporting date.
24. **Agency tax:** For net revenue 1000 and collected agency tax 150, exclude tax from revenue and expense; rent 300 yields profit 700 assuming no other costs.
