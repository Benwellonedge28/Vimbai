# Source regression and migration fixtures — batch 024
All scenarios are specifications, not executed tests. Bind to pinned source and caller inventory before cutover.

| ID | Fixture | Expected |
|---|---|---|
| SR24-01 | Legacy spent/received valid chart | Same valid treatment and rehearsal; rehearsal never commits |
| SR24-02 | Receipt of loan principal | Liability treatment, not automatic revenue |
| SR24-03 | Two matching chart names | Explicit ambiguity, no posting |
| SR24-04 | Non-English event description | Structured canonical evidence accepted without English keyword requirement |
| SR24-05 | 4001 closed-period records | Complete snapshot or explicit incomplete result, never silent truncation |
| SR24-06 | Concurrent close requests | One authoritative transition; equivalent retry resolves existing outcome |
| SR24-07 | Same-month close | Explicit versioned policy decision; no accidental default |
| SR24-08 | February 2000 and 2100 | 29 and 28 days via canonical calendar |
| SR24-09 | Spoofed closed_by | Trusted actor evidence controls; spoof cannot authorize |
| SR24-10 | FX side typo | Invalid classification, no financial effect |
| SR24-11 | Carried 100, received 110 | Receivable gain 10; payable loss 10 |
| SR24-12 | Equal carried and settlement | Zero FX difference |
| SR24-13 | Due today, days 1/30/31/60/61/90/91 | Legacy ageing boundaries unchanged |
| SR24-14 | Custom bands overlap | Reject invalid policy |
| SR24-15 | Historical ageing policy revision | Reproduce original snapshot and policy version |
| SR24-16 | Void aliases and unknown status | Preserve documented aliases; unknown status explicit, not silently valid |

Release requires source-level caller coverage, historical fixtures, exact money, authorization and durable receipt evidence. No test has been run. Common and Calculations remain design-only dependencies; no invented API signatures.
