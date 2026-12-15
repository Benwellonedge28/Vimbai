# Batch 053 regression specifications (not executed)

| ID | Scenario | Input | Expected |
|---|---|---|---|
| 053-01 | Interrupted release | existing journal without receipt | review; no second posting |
| 053-02 | Concurrent tip change | another journal commits | resolve prior outcome then revalidate |
| 053-03 | Lost response | release committed | return original verified receipt |
| 053-04 | Legacy partial write | journal exists register absent | repair metadata only after verification |
| 053-05 | Unregistered journal | valid stamp and matching cash | candidate not automatic certification |
| 053-06 | Tampered journal | invalid stamp | review |
| 053-07 | Ambiguous cash | two eligible candidates | review without selection |
| 053-08 | Missing cash | no eligible candidate | explicit missing evidence |
| 053-09 | Cash only | no linked journal | candidate for review |
| 053-10 | Existing register | matching journal identity | no duplicate restoration |
| 053-11 | Reversed journal | reversal link present | exclude original-creation candidate |
| 053-12 | Unbalanced evidence | debit differs from credit | reject candidate |
| 053-13 | Same account | debit and credit same account | review |
| 053-14 | Reference collision | different obligations same reference | resolve by canonical identity |
| 053-15 | Direction collision | sale and bill same reference | keep separate |
| 053-16 | Currency grouping | USD and ZAR positions | separate units |
| 053-17 | Partial settlement | 1000 units less 400 | 600 outstanding |
| 053-18 | Overpayment | 1200 paid against 1000 | zero debt plus separately classified 200 |
| 053-19 | Corrupt amount | unparseable outstanding | error or incomplete, never zero |
| 053-20 | Missing lookup | position not found | explicit incomplete evidence |
| 053-21 | Receivable FX | 25500 carried 27000 received | 1500 gain |
| 053-22 | Payable FX | 25500 carried 27000 paid | 1500 loss |
| 053-23 | Cheaper payable | 25500 carried 24000 paid | 1500 gain |
| 053-24 | No FX difference | 25500 both sides | no adjustment journal; explicit no-effect outcome |
