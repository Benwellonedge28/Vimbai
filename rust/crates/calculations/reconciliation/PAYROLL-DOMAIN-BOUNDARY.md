# Payroll domain boundary — Revision 36

Evidence: domains/payroll/PAYROLL-DESIGN.md, pinned commit ba0466dca2a0e33d60f482d6bab25210bc2128e7. Complete continuation retrieval (105674 characters); extracted ownership passages reviewed, not source code. The design explicitly assigns financial remuneration calculations to Payroll, requires Common money, currency, duration, rates and quantities, and prohibits duplication of actuarial, cost allocation and tax authority (PAY-066–070).

| Capability | Disposition in Calculations | Verification gate |
|---|---|---|
| Gross/net remuneration, overtime, benefits | Do not introduce competing payroll engine; preserve legacy access pending Payroll equivalence | Approved remuneration facts and policies; gross minus deductions reconciles to net |
| Proration and rounding | Delegate generic operations to Common; Payroll supplies applicable policy | Residual conservation; negative adjustments; arbitrary currency minor units |
| Withholding | Consume parameter-driven tax mathematics only where unique; Taxation determines applicability | Threshold boundaries, cumulative inputs, no fabricated rates |
| Pension | Delegate actuarial models to Common Actuarial; reconcile duplicate pension roll-forwards before migration | Opening plus movements equals closing; historical assumptions preserved |
| Cost allocation | Delegate generic allocation to Common and specialised costing to canonical Cost Accounting | Allocated amounts plus residual equal input |
| Retroactive and cumulative payroll | Payroll owns historical state and orchestration; pure functions may consume explicit snapshots | Same snapshot gives same result; no duplicate accumulation; original result retained by Payroll |
| Journal, benefits administration, payment | Exclude from pure calculations | No persistence, posting, identity or network dependency |

PAY-011, PAY-021–022, PAY-043–048 and PAY-055 are domain integration requirements, not authority to add stateful services to Calculations. Pure numerical functions accept explicit policies and snapshots; callers own retries, immutable evidence and processing coordination. Missing canonical APIs block migration. No deletion or finding closure authorised. OVL-018,060,116,210 remain open. Common and Domains remain frozen.
