# Automation domain boundary — revision 40

Source: rust/crates/domains/automation/AUTOMATION-DESIGN.md, pinned repository commit ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full continuation retrieval: 105831 characters; selected ownership passages reviewed.

Evidence: the design preserves the caller-owned deterministic scheduler state machine, identifies durable distributed scheduling as unfinished, supports local calculations and explicitly assigns date/calendar, actuarial, tax and payroll calculations to their respective owners. Runtime/scheduler integration verification remains outstanding.

| Capability | Disposition | Acceptance test |
|---|---|---|
| Scheduling and recurrence | Automation orchestrates; Calendar supplies date mathematics | Same explicit dates across manual and scheduled calls |
| Numerical evaluation | Retain only unique pure compositions; delegate Common algorithms | Same inputs and algorithm version produce same result regardless of trigger |
| Retry and recovery | External Automation/Runtime; no persistent state in Calculations | Repeated evaluation produces no postings or task mutations |
| Cancellation and resource budget | Caller supplies execution context; numerical loops cooperate | Cancellation returns typed incomplete result, never fabricated success |
| Parallel evaluation | External Runtime coordinates; deterministic reduction inside numerical contract | Partitioning does not alter exact totals; approximate tolerance declared |
| Tax/payroll/actuarial | Consume authoritative results or explicit numerical inputs | No local policy or actuarial fallback |
| Time-dependent evaluation | Explicit as-of date, calendar and version | No implicit wall clock or timezone |

No scheduler, queue, worker, retry engine, workflow, persistence or AI dependency is authorised in Calculations. A pure calculation may return diagnostics and numerical provenance; durable evidence and execution records belong outside it. Missing canonical interfaces block migration. Preserve legacy capabilities until equivalence and consumer migration are verified. OVL-058, OVL-116 and OVL-210 remain open. No Rust implementation or repository change.
