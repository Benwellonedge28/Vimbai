# Regression specifications 069

Unexecuted; expected target behaviour, not current test results.

| ID | Area | Input | Expected |
|---|---|---|---|
| 069-01 | Capital | Unknown company | No mutation; explicit missing entity |
| 069-02 | Capital | Missing company reference | Reject before recording |
| 069-03 | Capital | 100 shares at 2 nominal plus 50 premium, consideration 250 | Balanced intent 250 debit and 200+50 credits |
| 069-04 | Capital | Same issuance consideration 249 | Reject inconsistent effects |
| 069-05 | Capital | Unregistered bank role | No committed outcome |
| 069-06 | Capital | Unknown capital event | Explicit unsupported treatment |
| 069-07 | Capital | Dividend already declared | Settlement reduces payable, no duplicate distribution |
| 069-08 | Capital | Retry after unknown commit | Resolve original operation receipt |
| 069-09 | Allocation | Pool includes A only, B active | B excluded |
| 069-10 | Allocation | A included and excluded | Explicit policy conflict |
| 069-11 | Allocation | Headcounts 1 and 3, pool 100 | 25 and 75 using approved driver |
| 069-12 | Allocation | Missing headcount | Indeterminate, no equal fallback |
| 069-13 | Allocation | Explicit equal allocation 100 across 3 | Exact conserved residual |
| 069-14 | Allocation | Missing revenue versus explicit zero | Distinct outcomes |
| 069-15 | Allocation | Failure after preparing run | No false committed status; recover by identity |
| 069-16 | Allocation | Repeat run with changed policy | New version, prior evidence retained |
| 069-17 | Intercompany | A to B and A to B, 500 each | Reject reciprocal match |
| 069-18 | Intercompany | A to B USD500 and B to A GBP500 | No automatic match |
| 069-19 | Intercompany | A to B and B to A same verified obligation 500 | One eligible elimination intent |
| 069-20 | Intercompany | Same pair reversed order retry | Same operation outcome |
| 069-21 | Intercompany | 500 vs 500.01 | Unresolved difference, no forced match |
| 069-22 | Intercompany | 500 vs 300 approved partial match | 300 matched, 200 remaining |
| 069-23 | Intercompany | Failure between match and elimination | Recover without duplicate effects |
| 069-24 | Intercompany | Entity outside consolidation perimeter | No elimination |
