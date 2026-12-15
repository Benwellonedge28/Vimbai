# Public function inventory 122

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Complete source retrieval; lexical public free-function inventory, not compiler-certified.

## chart.rs
Blob `89dd720a678bd1a762a932e4afd01690a7390c31`. Proposed destination: policy-defined chart and account resolution.

- `opening_chart`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.
- `opening_numbers`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.
- `seed_opening_chart`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.

## payroll.rs
Blob `077e60047c87a447f5d664bfcf186f88b59ad704`. Proposed destination: treatments/employee_benefits and authoritative payroll facts.

- `post_run`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.
- `list_runs`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.

## periods.rs
Blob `2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3`. Proposed destination: temporal/period_governance; delegate calendar arithmetic to Common.

- `period_of`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.
- `last_day_of`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.
- `closed_months`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.
- `close_period`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.
- `list_periods`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.
- `protected_period_listing`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.
- `reopen_period`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.
- `prepare_protected_change`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.
- `first_day_after`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.
- `refusal_for`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.

## stock_adjustments.rs
Blob `fa4a512e67644b91d6e5783b4fa53255cbba3dcf`. Proposed destination: treatments/inventory.

- `adjust`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.
- `list_adjustments`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.

## year_end_close.rs
Blob `647de253e1163580812aed6d39754cbb8cb97703`. Proposed destination: temporal/period_governance and engine/posting_intent.

- `close_year`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.
- `list_closed_years`: preserve legacy entry point until caller migration and equivalent authorised outcomes are verified.

