# Regression specifications 058
Not executed. Use canonical exact Money and verified snapshots.

| ID | Scenario | Expected |
|---|---|---|
| R058-01 | Balanced omission | No automatic suspense movement |
| R058-02 | Complete reversal of balanced entry | Correct signed effects; no invented suspense |
| R058-03 | Unknown error kind | Review without posting |
| R058-04 | Missing intended account | Incomplete evidence |
| R058-05 | Large exact balance 123456789012345678901.55 | No float loss |
| R058-06 | Two identical suspense amounts | Distinct item identities |
| R058-07 | Partial clearing 40 of 100 | 60 remains |
| R058-08 | Concurrent clearing 70 and 60 of 100 | No overclear |
| R058-09 | Write-off 1000 with allowance 600 | Use allowance and residual 400 where policy applies |
| R058-10 | Write-off without exposure | Reject |
| R058-11 | Partial write-off 200 of 500 | 300 gross remains |
| R058-12 | Same debtor two obligations same day | Both independently eligible |
| R058-13 | Retry same write-off | Original receipt |
| R058-14 | Changed payload same identity | Conflict |
| R058-15 | Recovery after write-off | Policy-selected recovery treatment, no duplicate sale |
| R058-16 | Closed period | Authorised correction route |
| R058-17 | 5001 write-off records | Complete paginated result |
| R058-18 | Allowance 450 to 700 | Increase 250 |
| R058-19 | Allowance 450 to 200 | Decrease 250 |
| R058-20 | Allowance 200 to zero | Release 200 if justified |
| R058-21 | Unchanged allowance | Evidence only; no zero journal |
| R058-22 | Two same-day portfolio assessments | Distinct scoped identities |
| R058-23 | Concurrent stale allowance revision | Conflict and reevaluate |
| R058-24 | Historical allowance query | As-of snapshot, not current standing |
