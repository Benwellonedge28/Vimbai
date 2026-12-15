# Batch 073 — 24 unexecuted regression specifications

| ID | Scenario | Input | Expected |
|---|---|---|---|
| 073-01-POL | Equivalent activation retry | Same operation and revision | Original outcome; no extra revision |
| 073-02-POL | Unknown framework | Unresolved standard ID | Reject or indeterminate; no activation |
| 073-03-POL | Concurrent activation | Two commands share expected revision | One commits; other conflicts |
| 073-04-POL | Interrupted replacement | Failure before atomic commit | Previous configuration remains readable |
| 073-05-POL | Historical policy | Revision A effective January, B July | March query uses A |
| 073-06-POL | Backdated policy | New revision recorded July effective March | Original March knowledge view unchanged |
| 073-07-POL | Untrusted scope | Payload includes foreign book ID | Reject scope override |
| 073-08-POL | Unclassified mapping | No account category | No default asset classification |
| 073-09-POL | Overlapping policies | Two applicable conflicting revisions | Explicit conflict; no silent selection |
| 073-10-POL | Large policy catalogue | Matching record beyond first 1000 | Complete scoped lookup or explicit incomplete |
| 073-11-EQ | Retained earnings | 1000 + 250.25 - 100 + 10 - 60 | 1100.25 exact |
| 073-12-EQ | Equity components | 1000 capital + 200 premium + 75 reserves + 300.55 retained | 1575.55 exact |
| 073-13-EQ | Future movement | May movement queried at March cutoff | Exclude movement and related balance effects |
| 073-14-EQ | Missing balance evidence | Empty capital and reserve records | Unknown unless complete snapshot proves zero |
| 073-15-EQ | Share classes | Ordinary and preference holdings | Entitlement only eligible class at record date |
| 073-16-EQ | Withholding | Authoritative tax determination differs from 10% | Use determination; reconcile gross/net/tax |
| 073-17-DIM | Revenue allocation | Pool 300; weights 100 and 200 | 100 and 200 exact |
| 073-18-DIM | Zero denominator | Pool 300; all weights zero | 300 unresolved; not certified closed |
| 073-19-DIM | Excluded target | Approved scope excludes department B | No allocation to B |
| 073-20-DIM | Financial summary | Revenue 1000; direct 400; allocated 100.25 | Expenses 500.25; net 499.75 |
| 073-21-DIM | Revenue budget | Budget 1000; revenue 800 | 200 shortfall under stated convention |
| 073-22-DIM | Expense budget | Budget 1000; expense 900 | 100 favourable under stated convention |
| 073-23-DIM | Missing budget | No approved budget revision | Variance unavailable |
| 073-24-DIM | Internal bill proposal | 250.75 proposed journal without receipt | Prepared only; no committed financial effect |
