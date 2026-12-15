# Batch 055 — regression specifications

Not executed. Each scenario must also assert scope isolation and absence of unintended financial effects.

| ID | Scenario | Expected outcome |
|---|---|---|
| 055-01 | Restore equivalent request | Return original receipt; no new journal |
| 055-02 | Restore changed token | Conflict; no mutation |
| 055-03 | Restore after release | Original receipt distinct from current projection |
| 055-04 | Concurrent restore | One register only |
| 055-05 | Existing release journal | Review before reconstruction |
| 055-06 | Unsupported atomic store | Explicit unsupported outcome |
| 055-07 | Lost restore response | Resolve committed receipt |
| 055-08 | Evidence changed before commit | Reject stale plan atomically |
| 055-09 | 5001 prepayments | Complete paginated result |
| 055-10 | Filtered prepayments beyond first page | Include eligible records |
| 055-11 | Opening reordered lines | Equivalent fingerprint |
| 055-12 | Opening changed amount | Conflict and correction route |
| 055-13 | Opening changed notes | Explicit fingerprint conflict |
| 055-14 | Multiple legacy openings | Review; no new opening |
| 055-15 | Legacy journal missing | Unverified outcome |
| 055-16 | Legacy journal tampered | Reject verification |
| 055-17 | Current receipt detached from journal | Reject certification |
| 055-18 | Opening invalid calendar date | Reject via Common date contract |
| 055-19 | Opening migration overlaps existing position | Reject duplicate recognition |
| 055-20 | Bank fixture 1225 vs 1287.50 | Explained 62.50; residual zero |
| 055-21 | Pending cash entry | Exclude from committed match |
| 055-22 | Opposite direction same amount | No match |
| 055-23 | Two statement lines one entry | At most one confirmed match |
| 055-24 | Zero residual with ambiguous identities | Arithmetic agreement only; review required |
