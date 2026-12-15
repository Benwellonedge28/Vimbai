# Batch 074 regression specifications

Not executed.

| ID | Scenario | Input | Expected |
|---|---|---|---|
| 074-01 | Missing validation | Known mandatory requirement with no evidence | Indeterminate, never pass |
| 074-02 | Unknown framework | Unresolved framework identifier | Explicit unsupported outcome, not empty successful assessment |
| 074-03 | Invalid status | Caller supplies arbitrary status | Reject invalid evidence |
| 074-04 | Conflicting evidence | Two incompatible findings for same requirement | Indeterminate with conflict references |
| 074-05 | Stale evidence | Evidence outside required effective interval | Indeterminate |
| 074-06 | Not applicable | No applicability evidence | Cannot certify not applicable |
| 074-07 | History | Two assessments of same framework | Both retained with revision identities |
| 074-08 | Parallel frameworks | Assess A then B | A history remains accessible |
| 074-09 | Interrupted assessment | Failure after first result | No complete certification; recover safely |
| 074-10 | Retry | Same assessment identity and inputs | Original outcome, no duplicate |
| 074-11 | Changed retry | Same identity different evidence | Conflict |
| 074-12 | Currency outage | Configuration read fails | Dependency failure, not USD |
| 074-13 | Currency missing | No configuration | Explicit unresolved currency |
| 074-14 | Currency ambiguity | Two conflicting applicable configurations | Indeterminate |
| 074-15 | Historical currency | Currency changes after report date | Earlier report uses earlier configuration |
| 074-16 | Currency purposes | Functional USD, presentation EUR | Distinct purposes with conversion evidence |
| 074-17 | Policy pagination | Applicable policy beyond first 1000 records | Complete scoped lookup or explicit incomplete result |
| 074-18 | Zero revenue | Revenue 0, expense 50 | Undefined ratio; no Good rating |
| 074-19 | Allocation supersession | Two runs for same pool | Both preserved; committed effects corrected through ledger |
| 074-20 | Historical department | Department closed after reporting date | Included if applicable at historical date |
| 074-21 | Unknown template | New consumer with custom roles | Supported via validated template without consumer dispatch |
| 074-22 | Role ambiguity | Two eligible accounts for same role | Explicit ambiguity, no arbitrary selection |
| 074-23 | Suspense credit | Unresolved credit balance | Classification based on evidence, not forced asset |
| 074-24 | Contra revenue | Sales 100, returns 20 | Net revenue 80 with distinct role evidence |
