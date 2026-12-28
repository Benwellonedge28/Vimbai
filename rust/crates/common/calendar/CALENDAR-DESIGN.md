**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### VIMBAI — Universal Calendar and Temporal Infrastructure

### Comprehensive design document for `common/calendar/`

The proposed `vimbai_calendar` crate shall provide Vimbai with authoritative, deterministic, historically accurate and internationally extensible calendar and temporal computation infrastructure.

It shall support individuals, households, communities, businesses, financial institutions, governments and international organisations operating across different calendars, time zones, financial years, business days, public holidays and economic environments.

Vimbai must not assume that everyone uses the same calendar, works on the same days, observes the same holidays, operates in the same time zone or follows the same financial year.

Introducing a calendar, changing a public holiday, modifying a time-zone definition or establishing a new business-day convention must not require rewriting Accounting, Taxation, Financial Instruments, Treasury or Ledger Core.

### 1\. Repository verification

I accessed the actual Vimbai repository through the Repository Manager and inspected its current common directory.

| Property                | Information                                                             |
| ----------------------- | ----------------------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                                  |
| Inspected commit        | d2dfa33deb1f37c60d475498d32d067567f9330c                                |
| Proposed directory      | rust/crates/common/calendar/                                            |
| Proposed package        | vimbai_calendar                                                         |
| Proposed document       | CALENDAR-DESIGN.md                                                      |
| Architecture layer      | Common foundation                                                       |
| Implementation language | Safe Rust                                                               |
| Target design readiness | D4                                                                      |
| Deployment              | Offline, mobile, desktop, cloud, self-hosted, distributed and federated |

### 1.1 Verified existing directory structure

```text
rust/crates/common/
├── Cargo.toml
├── commodities/
│   └── COMMODITIES-DESIGN.md
├── currency/
│   └── CURRENCY-DESIGN.md
├── financial_instruments/
│   └── FINANCIAL-INSTRUMENTS.md
├── jurisdiction/
│   └── JURISDICTION-DESIGN.md
├── units/
│   └── UNITS-DESIGN.md
├── src/
│   ├── clock.rs
│   ├── currencies.rs
│   ├── dates.rs
│   ├── document_money.rs
│   ├── fx.rs
│   ├── hash.rs
│   ├── ids.rs
│   ├── iso_currencies.rs
│   ├── ledger.rs
│   ├── lib.rs
│   ├── money.rs
│   ├── normal.rs
│   └── numbers.rs
└── tests/
    └── secret.rs
```

The five previously discussed specialist foundation designs are now present in the repository, including Commodities and Jurisdiction.

The `common/calendar/` directory does not yet exist in the inspected commit.

However, Vimbai already has `common/src/dates.rs` and `common/src/clock.rs`. Therefore, Calendar must be an expansion and consolidation of existing temporal functionality, rather than a competing implementation.

[View the verified common directory](https://github.com/Benwellonedge28/Vimbai/tree/d2dfa33deb1f37c60d475498d32d067567f9330c/rust/crates/common).

### 1.2 Verified existing temporal functionality

I read the complete contents of `common/src/dates.rs`, `common/src/clock.rs`, `common/src/lib.rs` and `common/Cargo.toml`.

The existing common crate already provides the following functions.

| Existing function     | Current responsibility                       | Proposed destination                        |
| --------------------- | -------------------------------------------- | ------------------------------------------- |
| month_of()            | Extract calendar month                       | calendar/src/civil/month.rs                 |
| day_of()              | Convert a date into an epoch-day count       | calendar/src/conversion/epoch_day.rs        |
| days_between()        | Calculate differences between calendar dates | calendar/src/arithmetic/difference.rs       |
| date_of()             | Convert an epoch-day count into a date       | calendar/src/conversion/epoch_day.rs        |
| date_after()          | Add calendar days                            | calendar/src/arithmetic/addition.rs         |
| civil_day()           | Gregorian calendar computation               | calendar/src/systems/gregorian/algorithm.rs |
| instant_of()          | Parse timestamps into epoch seconds          | calendar/src/parsing/instant.rs             |
| first_of_next_month() | Calculate the next month boundary            | calendar/src/boundaries/month.rs            |
| month_before()        | Determine the previous month                 | calendar/src/arithmetic/months.rs           |
| split_offset()        | Extract a timestamp's UTC offset             | calendar/src/parsing/offset.rs              |
| written_at()          | Format epoch seconds as UTC timestamps       | calendar/src/formatting/instant.rs          |
| moment()              | Obtain the current system-clock reading      | calendar/src/clock/system.rs                |

These existing functions must be migrated or delegated to the new foundation, not independently reimplemented in both crates.

### 1.3 Existing consumers identified in the source

The documentation inside `dates.rs` explicitly identifies existing temporal functionality used for:

* Subsidiary journal ageing.

* Treasury cash-flow ageing.

* Ledger receivables ageing.

* Receivables provisions.

* Intraday transaction reporting.

* Due-date calculations.

* Monthly depreciation schedules.

* Timestamp conversion and formatting.

The Calendar crate must preserve these capabilities while introducing stronger temporal contracts.

### 1.4 Verified weaknesses in existing implementations

The actual source contains several limitations that must be addressed during migration.

| Existing implementation  | Identified limitation                                                                                    |
| ------------------------ | -------------------------------------------------------------------------------------------------------- |
| day_of()                 | Checks whether the day is between 1 and 31, but does not validate the actual number of days in the month |
| instant_of()             | Uses floating-point epoch seconds                                                                        |
| instant_of()             | Numeric parsing can accept non-finite floating-point values                                              |
| instant_of()             | Malformed clock components can silently become zero                                                      |
| instant_of()             | Does not fully validate seconds or the special semantics of hour 24                                      |
| split_offset()           | Malformed offsets can silently become UTC                                                                |
| date_after()             | Uses unchecked integer addition                                                                          |
| date_of()                | Uses unchecked arithmetic for extreme input values                                                       |
| first_of_next_month()    | Contains fallback values that can conceal invalid input                                                  |
| month_before()           | Contains default year and month values                                                                   |
| written_at()             | Discards fractional seconds                                                                              |
| moment()                 | Returns zero if the system clock is before the Unix epoch                                                |
| Clock test               | Assumes the system wall clock cannot move backwards                                                      |
| Calendar representation  | Gregorian-focused, without explicit calendar identity                                                    |
| Time-zone representation | Fixed offsets rather than versioned regional time-zone rules                                             |

For example, the current date validation permits a day number of 30 in February before passing it into the Gregorian calculation.

This must be replaced by strict calendar-aware validation.

The new Calendar foundation shall also distinguish a legitimate historical timestamp before 1970 from an unavailable or unreliable clock reading.

### 1.5 Repository evidence

* [Existing dates.rs](https://github.com/Benwellonedge28/Vimbai/blob/d2dfa33deb1f37c60d475498d32d067567f9330c/rust/crates/common/src/dates.rs)

* [Existing clock.rs](https://github.com/Benwellonedge28/Vimbai/blob/d2dfa33deb1f37c60d475498d32d067567f9330c/rust/crates/common/src/clock.rs)

* [Existing common lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/d2dfa33deb1f37c60d475498d32d067567f9330c/rust/crates/common/src/lib.rs)

* [Existing common Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/d2dfa33deb1f37c60d475498d32d067567f9330c/rust/crates/common/Cargo.toml)

### 1.6 Existing accounting and ledger integration

I also inspected the relevant crate directory listings, the Ledger Core public interface and portions of the existing accounting implementations.

| Existing source                              | Verified responsibility                                     | Required integration                                               |
| -------------------------------------------- | ----------------------------------------------------------- | ------------------------------------------------------------------ |
| domains/accounting/src/periods.rs            | Monthly accounting periods, closing and reopening           | Delegate calendar calculations while retaining accounting controls |
| domains/accounting/src/depreciation.rs       | Posting depreciation charges into accounting journals       | Consume calendar-generated period boundaries                       |
| domains/accounting/src/accruals.rs           | Accruals, prepayments and periodic recognition              | Consume calendar schedules                                         |
| domains/accounting/src/cash_flow_schedule.rs | Existing schedule-related module                            | Inspect and reconcile temporal calculations                        |
| domains/assets/src/asset_schedule.rs         | Existing asset schedule module                              | Delegate reusable calendar calculations                            |
| domains/assets/src/depreciation.rs           | Existing depreciation module                                | Preserve asset-domain responsibilities                             |
| domains/finance/src/payback_period.rs        | Existing financial calculation module                       | Consume appropriate temporal primitives                            |
| kernel/ledger-core/src/lib.rs                | Double-entry, hash-chain, reversal and analytics interfaces | Preserve ledger ownership                                          |
| common/jurisdiction/JURISDICTION-DESIGN.md   | Existing proposed jurisdiction foundation                   | Integrate jurisdiction-associated calendars                        |

The accounting periods implementation currently treats a month as the principal accounting-period unit.

The new Calendar crate must make alternative period structures possible without taking ownership of closing, reopening or financial posting decisions.

### 2\. Institutional purpose

The Calendar crate shall answer foundational temporal questions consistently throughout Vimbai.

These include:

* What date or instant does a record represent?

* Which calendar system is being used?

* What was the applicable local time?

* How many calendar or business days separate two dates?

* When does a financial year begin and end?

* When does a contractual payment become due?

* Which days are public holidays?

* When does a financial market operate?

* How should a maturity date be adjusted?

* Which accounting period contains a particular transaction?

* Which historical calendar and time-zone rules applied when an event occurred?

Calendar shall become the single authoritative implementation of reusable temporal computation throughout Vimbai.

### 3\. Fundamental design objectives

| Objective            | Mandatory requirement                                          |
| -------------------- | -------------------------------------------------------------- |
| Universality         | Support documented calendar systems worldwide                  |
| Precision            | Exact canonical temporal representations                       |
| Determinism          | Identical inputs and versions produce identical results        |
| Extensibility        | Introduce calendar definitions without rewriting consumers     |
| Historical integrity | Preserve historical calendar and time-zone rules               |
| Offline-first        | Perform temporal calculations without internet access          |
| Sovereignty          | Support independently maintained calendar registries           |
| Localisation         | Support different languages, eras and date conventions         |
| Scalability          | No arbitrary hardcoded limits on schedules or registry entries |
| Interoperability     | Support international temporal standards                       |
| Security             | Authenticate reference-data updates                            |
| Resilience           | Recover safely from failed updates                             |
| Concurrency          | Consistent calculations across concurrent consumers            |
| Modularity           | Avoid duplication of accounting and financial engines          |
| Longevity            | Accommodate future calendar reforms                            |
| Privacy              | Avoid unnecessary collection of user location                  |
| Accessibility        | Basic temporal functionality available to every book           |
| Safety               | Safe Rust and checked arithmetic                               |

### 4\. Architectural responsibility boundaries

### 4.1 Responsibility ownership

| Responsibility                    | Owning component                                        |
| --------------------------------- | ------------------------------------------------------- |
| Calendar systems                  | Calendar                                                |
| Date validation                   | Calendar                                                |
| Time representation               | Calendar                                                |
| Time-zone conversion              | Calendar                                                |
| Calendar arithmetic               | Calendar                                                |
| Business-day calculations         | Calendar                                                |
| Public holiday definitions        | Calendar                                                |
| Financial calendar definitions    | Calendar                                                |
| Recurrence calculation            | Calendar                                                |
| Schedule date generation          | Calendar                                                |
| Day-count conventions             | Calendar                                                |
| Temporal interval calculations    | Calendar                                                |
| Fiscal period boundaries          | Calendar                                                |
| Accounting period closing         | Accounting                                              |
| Accounting period reopening       | Accounting                                              |
| Depreciation amounts              | Assets and relevant calculation components              |
| Interest amounts                  | Financial Mathematics                                   |
| Bond contractual terms            | Financial Instruments                                   |
| Bond cash-flow amounts            | Financial Instruments and relevant financial components |
| Present-value calculations        | Valuation                                               |
| Tax filing obligations            | Taxation                                                |
| Payroll calculations              | Payroll-related components                              |
| Employee attendance records       | Relevant business domain                                |
| Scheduled task execution          | Runtime and orchestration infrastructure                |
| Country and territory definitions | Jurisdiction                                            |
| Currency definitions              | Currency                                                |
| Monetary arithmetic               | Money                                                   |
| Journal entries                   | Ledger Core and Accounting                              |
| Financial transaction ordering    | Ledger and storage infrastructure                       |
| Access-control decisions          | Security, RBAC and ABAC                                 |
| Distributed consensus             | Distributed infrastructure                              |
| Database persistence              | Storage infrastructure                                  |

The Calendar crate calculates when something occurs, not the financial consequences of that occurrence.

### 4.2 Conceptual architecture

Proposed dependency architecture. Calendar must remain independent of financial and business domains.

### 4.3 Dependency rules

The Calendar crate shall not depend on Accounting, Ledger Core, Taxation, Assets, Treasury, Financial Instruments, Security or Tenancy.

The existing `vimbai_common` crate may depend on Calendar during migration and expose compatibility interfaces.

Calendar must not simultaneously depend on `vimbai_common` if that introduces a circular dependency.

Shared identifiers, jurisdiction references and integrity contracts must be reconciled through an acyclic foundation dependency graph.

### 5\. Universal calendar coverage

Vimbai shall not restrict its users to the Gregorian calendar.

| Calendar system      | Required support                                       |
| -------------------- | ------------------------------------------------------ |
| Gregorian            | Civil and financial dates                              |
| Proleptic Gregorian  | Historical computational representation                |
| Julian               | Historical and religious dates                         |
| Revised Julian       | Relevant religious and historical contexts             |
| Islamic Hijri        | Lunar calendar variants                                |
| Umm al-Qura          | Published Saudi calendar data                          |
| Hebrew               | Lunisolar calendar                                     |
| Persian Solar Hijri  | Solar calendar                                         |
| Ethiopian            | Ethiopian calendar                                     |
| Coptic               | Coptic calendar                                        |
| Chinese              | Traditional lunisolar calendar                         |
| Japanese             | Era-based calendar representation                      |
| Buddhist             | Applicable Buddhist calendar conventions               |
| Indian National      | Saka calendar                                          |
| Vikram Samvat        | Documented regional variants                           |
| Bengali              | Documented regional variants                           |
| Nepali Bikram Sambat | Authoritative date mappings                            |
| Tibetan              | Documented traditional variants                        |
| Baháʼí               | Badíʻ calendar                                         |
| Armenian             | Historical calendar references                         |
| Burmese              | Traditional Myanmar calendar                           |
| Korean               | Documented traditional calendar variants               |
| Vietnamese           | Documented lunisolar variants                          |
| ISO week-date        | Week-based date representation                         |
| Historical calendars | Documented historical systems                          |
| Indigenous calendars | Reliably documented local systems                      |
| Custom calendars     | Validated organisational and institutional definitions |

Different variants of the same calendar must have separate definition identities where their calculations differ.

Observational calendars must distinguish confirmed dates from predicted dates.

The system must not present an estimated future lunar observation as an established historical fact.

### 6\. Fundamental temporal concepts

Vimbai must distinguish between different types of temporal information.

| Concept              | Meaning                                         |
| -------------------- | ----------------------------------------------- |
| Civil date           | A date within a named calendar                  |
| Local time           | Time of day without a unique global instant     |
| Local date-time      | Calendar date and local time                    |
| Instant              | A uniquely represented moment                   |
| UTC offset           | Difference between local time and UTC           |
| Time zone            | Versioned regional time rules                   |
| Duration             | Exact elapsed time                              |
| Calendar period      | Years, months, weeks or calendar days           |
| Date interval        | Range of calendar dates                         |
| Instant interval     | Range of moments                                |
| Business day         | Day satisfying a business calendar              |
| Financial period     | Defined reporting or contractual interval       |
| Fiscal year          | Configured financial-year structure             |
| Recurrence           | Rule describing repeated occurrences            |
| Schedule             | Generated sequence of temporal occurrences      |
| Clock reading        | Observed system or external time                |
| Temporal uncertainty | Information about incomplete or uncertain dates |

A month is not necessarily thirty days.

A local calendar day is not necessarily twenty-four elapsed hours.

A UTC offset is not equivalent to a time zone.

### 7\. Comprehensive proposed directory structure

All directories below represent proposed implementation targets. They are not existing Rust modules in the inspected repository.

```text
rust/crates/common/calendar/
│
├── Cargo.toml
├── README.md
├── CALENDAR-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   │
│   ├── identity/
│   │   ├── mod.rs
│   │   ├── calendar_id.rs
│   │   ├── calendar_definition_id.rs
│   │   ├── timezone_id.rs
│   │   ├── business_calendar_id.rs
│   │   ├── fiscal_calendar_id.rs
│   │   ├── holiday_calendar_id.rs
│   │   ├── convention_id.rs
│   │   ├── snapshot_id.rs
│   │   └── namespace.rs
│   │
│   ├── primitives/
│   │   ├── mod.rs
│   │   ├── epoch_day.rs
│   │   ├── instant.rs
│   │   ├── duration.rs
│   │   ├── time_of_day.rs
│   │   ├── utc_offset.rs
│   │   ├── precision.rs
│   │   ├── time_scale.rs
│   │   ├── uncertainty.rs
│   │   └── checked_arithmetic.rs
│   │
│   ├── civil/
│   │   ├── mod.rs
│   │   ├── date.rs
│   │   ├── datetime.rs
│   │   ├── year.rs
│   │   ├── month.rs
│   │   ├── week.rs
│   │   ├── weekday.rs
│   │   ├── day.rs
│   │   ├── era.rs
│   │   ├── leap_year.rs
│   │   ├── ordinal_date.rs
│   │   ├── week_date.rs
│   │   └── validation.rs
│   │
│   ├── systems/
│   │   ├── mod.rs
│   │   ├── calendar_system.rs
│   │   ├── calendar_definition.rs
│   │   ├── calendar_algorithm.rs
│   │   ├── calendar_capabilities.rs
│   │   ├── calendar_variant.rs
│   │   │
│   │   ├── gregorian/
│   │   │   ├── mod.rs
│   │   │   ├── algorithm.rs
│   │   │   ├── leap_year.rs
│   │   │   └── historical_reform.rs
│   │   │
│   │   ├── julian/
│   │   │   ├── mod.rs
│   │   │   ├── algorithm.rs
│   │   │   └── conversion.rs
│   │   │
│   │   ├── islamic/
│   │   │   ├── mod.rs
│   │   │   ├── tabular.rs
│   │   │   ├── umm_al_qura.rs
│   │   │   ├── observational.rs
│   │   │   └── variant.rs
│   │   │
│   │   ├── hebrew/
│   │   │   ├── mod.rs
│   │   │   ├── algorithm.rs
│   │   │   └── leap_month.rs
│   │   │
│   │   ├── persian/
│   │   │   ├── mod.rs
│   │   │   ├── arithmetic.rs
│   │   │   └── astronomical_reference.rs
│   │   │
│   │   ├── chinese/
│   │   │   ├── mod.rs
│   │   │   ├── lunisolar.rs
│   │   │   ├── leap_month.rs
│   │   │   └── published_dates.rs
│   │   │
│   │   ├── ethiopian/
│   │   │   ├── mod.rs
│   │   │   └── algorithm.rs
│   │   │
│   │   ├── coptic/
│   │   │   ├── mod.rs
│   │   │   └── algorithm.rs
│   │   │
│   │   ├── japanese/
│   │   │   ├── mod.rs
│   │   │   └── era_mapping.rs
│   │   │
│   │   ├── buddhist/
│   │   │   ├── mod.rs
│   │   │   └── era_mapping.rs
│   │   │
│   │   ├── indian/
│   │   │   ├── mod.rs
│   │   │   ├── saka.rs
│   │   │   └── regional_variants.rs
│   │   │
│   │   ├── historical/
│   │   │   ├── mod.rs
│   │   │   ├── reform.rs
│   │   │   ├── transition.rs
│   │   │   └── historical_mapping.rs
│   │   │
│   │   ├── tabulated/
│   │   │   ├── mod.rs
│   │   │   ├── date_table.rs
│   │   │   ├── coverage.rs
│   │   │   └── lookup.rs
│   │   │
│   │   └── custom/
│   │       ├── mod.rs
│   │       ├── definition.rs
│   │       ├── declarative_rules.rs
│   │       ├── cycle.rs
│   │       ├── intercalation.rs
│   │       └── validation.rs
│   │
│   ├── conversion/
│   │   ├── mod.rs
│   │   ├── epoch_day.rs
│   │   ├── calendar_conversion.rs
│   │   ├── instant_conversion.rs
│   │   ├── local_conversion.rs
│   │   ├── offset_conversion.rs
│   │   ├── era_conversion.rs
│   │   ├── ordinal_conversion.rs
│   │   └── conversion_result.rs
│   │
│   ├── arithmetic/
│   │   ├── mod.rs
│   │   ├── addition.rs
│   │   ├── subtraction.rs
│   │   ├── difference.rs
│   │   ├── years.rs
│   │   ├── months.rs
│   │   ├── weeks.rs
│   │   ├── days.rs
│   │   ├── duration.rs
│   │   ├── month_end.rs
│   │   ├── overflow.rs
│   │   └── adjustment_policy.rs
│   │
│   ├── boundaries/
│   │   ├── mod.rs
│   │   ├── year.rs
│   │   ├── quarter.rs
│   │   ├── month.rs
│   │   ├── week.rs
│   │   ├── day.rs
│   │   ├── hour.rs
│   │   ├── minute.rs
│   │   └── custom.rs
│   │
│   ├── intervals/
│   │   ├── mod.rs
│   │   ├── date_interval.rs
│   │   ├── instant_interval.rs
│   │   ├── bound.rs
│   │   ├── containment.rs
│   │   ├── intersection.rs
│   │   ├── union.rs
│   │   ├── difference.rs
│   │   ├── partition.rs
│   │   └── validation.rs
│   │
│   ├── timezones/
│   │   ├── mod.rs
│   │   ├── timezone.rs
│   │   ├── timezone_definition.rs
│   │   ├── timezone_version.rs
│   │   ├── zoned_datetime.rs
│   │   ├── transition.rs
│   │   ├── daylight_saving.rs
│   │   ├── fixed_offset.rs
│   │   ├── historical_offset.rs
│   │   ├── local_resolution.rs
│   │   ├── ambiguous_time.rs
│   │   ├── nonexistent_time.rs
│   │   ├── alias.rs
│   │   ├── jurisdiction_mapping.rs
│   │   │
│   │   └── iana/
│   │       ├── mod.rs
│   │       ├── tzdb_version.rs
│   │       ├── tzif_reader.rs
│   │       ├── transition_table.rs
│   │       ├── zone_index.rs
│   │       └── validation.rs
│   │
│   ├── time_scales/
│   │   ├── mod.rs
│   │   ├── utc.rs
│   │   ├── tai.rs
│   │   ├── unix.rs
│   │   ├── gps.rs
│   │   ├── leap_second.rs
│   │   ├── leap_second_table.rs
│   │   └── scale_conversion.rs
│   │
│   ├── clock/
│   │   ├── mod.rs
│   │   ├── clock.rs
│   │   ├── system.rs
│   │   ├── monotonic.rs
│   │   ├── fixed.rs
│   │   ├── simulated.rs
│   │   ├── observation.rs
│   │   ├── uncertainty.rs
│   │   ├── clock_quality.rs
│   │   └── clock_error.rs
│   │
│   ├── holidays/
│   │   ├── mod.rs
│   │   ├── holiday.rs
│   │   ├── holiday_definition.rs
│   │   ├── holiday_calendar.rs
│   │   ├── holiday_category.rs
│   │   ├── holiday_status.rs
│   │   ├── observance.rs
│   │   ├── substitution.rs
│   │   ├── jurisdiction_scope.rs
│   │   ├── exceptional_closure.rs
│   │   │
│   │   ├── rules/
│   │   │   ├── mod.rs
│   │   │   ├── fixed_date.rs
│   │   │   ├── relative_date.rs
│   │   │   ├── weekday_occurrence.rs
│   │   │   ├── easter.rs
│   │   │   ├── lunar_reference.rs
│   │   │   ├── calendar_reference.rs
│   │   │   ├── published_date.rs
│   │   │   └── one_off.rs
│   │   │
│   │   └── resolution/
│   │       ├── mod.rs
│   │       ├── resolver.rs
│   │       ├── precedence.rs
│   │       ├── observed_date.rs
│   │       └── conflict.rs
│   │
│   ├── business_days/
│   │   ├── mod.rs
│   │   ├── business_calendar.rs
│   │   ├── business_calendar_definition.rs
│   │   ├── working_week.rs
│   │   ├── weekend_rule.rs
│   │   ├── working_day.rs
│   │   ├── non_working_day.rs
│   │   ├── partial_working_day.rs
│   │   ├── business_hours.rs
│   │   ├── business_day_count.rs
│   │   ├── business_day_addition.rs
│   │   ├── business_day_search.rs
│   │   ├── calendar_composition.rs
│   │   ├── joint_calendar.rs
│   │   └── exceptional_working_day.rs
│   │
│   ├── conventions/
│   │   ├── mod.rs
│   │   │
│   │   ├── business_day/
│   │   │   ├── mod.rs
│   │   │   ├── convention.rs
│   │   │   ├── unadjusted.rs
│   │   │   ├── following.rs
│   │   │   ├── modified_following.rs
│   │   │   ├── preceding.rs
│   │   │   ├── modified_preceding.rs
│   │   │   ├── nearest.rs
│   │   │   └── custom.rs
│   │   │
│   │   ├── day_count/
│   │   │   ├── mod.rs
│   │   │   ├── convention.rs
│   │   │   ├── year_fraction.rs
│   │   │   ├── actual_360.rs
│   │   │   ├── actual_365_fixed.rs
│   │   │   ├── actual_365_l.rs
│   │   │   ├── actual_actual_isda.rs
│   │   │   ├── actual_actual_icma.rs
│   │   │   ├── actual_actual_afb.rs
│   │   │   ├── thirty_360_us.rs
│   │   │   ├── thirty_e_360.rs
│   │   │   ├── thirty_e_360_isda.rs
│   │   │   ├── thirty_e_plus_360.rs
│   │   │   ├── business_252.rs
│   │   │   ├── no_leap.rs
│   │   │   ├── reference_period.rs
│   │   │   └── custom.rs
│   │   │
│   │   └── roll/
│   │       ├── mod.rs
│   │       ├── end_of_month.rs
│   │       ├── day_of_month.rs
│   │       ├── weekday.rs
│   │       ├── imm.rs
│   │       └── custom.rs
│   │
│   ├── fiscal/
│   │   ├── mod.rs
│   │   ├── fiscal_calendar.rs
│   │   ├── fiscal_definition.rs
│   │   ├── fiscal_year.rs
│   │   ├── fiscal_quarter.rs
│   │   ├── fiscal_period.rs
│   │   ├── fiscal_week.rs
│   │   ├── fiscal_boundary.rs
│   │   ├── fiscal_transition.rs
│   │   ├── shortened_year.rs
│   │   ├── extended_year.rs
│   │   │
│   │   ├── patterns/
│   │   │   ├── mod.rs
│   │   │   ├── calendar_year.rs
│   │   │   ├── offset_year.rs
│   │   │   ├── four_four_five.rs
│   │   │   ├── four_five_four.rs
│   │   │   ├── five_four_four.rs
│   │   │   ├── fifty_two_week.rs
│   │   │   ├── fifty_three_week.rs
│   │   │   ├── thirteen_period.rs
│   │   │   └── custom.rs
│   │   │
│   │   └── resolution/
│   │       ├── mod.rs
│   │       ├── period_lookup.rs
│   │       ├── year_lookup.rs
│   │       ├── comparative_period.rs
│   │       └── boundary_resolution.rs
│   │
│   ├── recurrence/
│   │   ├── mod.rs
│   │   ├── recurrence_rule.rs
│   │   ├── frequency.rs
│   │   ├── interval.rs
│   │   ├── anchor.rs
│   │   ├── termination.rs
│   │   ├── exception.rs
│   │   ├── inclusion.rs
│   │   ├── occurrence.rs
│   │   ├── iterator.rs
│   │   ├── expansion.rs
│   │   ├── filtering.rs
│   │   └── validation.rs
│   │
│   ├── schedules/
│   │   ├── mod.rs
│   │   ├── schedule_definition.rs
│   │   ├── schedule_request.rs
│   │   ├── schedule_generator.rs
│   │   ├── schedule_occurrence.rs
│   │   ├── schedule_version.rs
│   │   ├── schedule_period.rs
│   │   ├── frequency.rs
│   │   ├── anchor.rs
│   │   ├── forward_generation.rs
│   │   ├── backward_generation.rs
│   │   ├── adjustment.rs
│   │   ├── payment_lag.rs
│   │   ├── fixing_lag.rs
│   │   ├── settlement_lag.rs
│   │   ├── duplicate_dates.rs
│   │   │
│   │   ├── stubs/
│   │   │   ├── mod.rs
│   │   │   ├── short_initial.rs
│   │   │   ├── long_initial.rs
│   │   │   ├── short_final.rs
│   │   │   └── long_final.rs
│   │   │
│   │   └── validation/
│   │       ├── mod.rs
│   │       ├── ordering.rs
│   │       ├── coverage.rs
│   │       └── consistency.rs
│   │
│   ├── market_calendars/
│   │   ├── mod.rs
│   │   ├── market_calendar.rs
│   │   ├── market_reference.rs
│   │   ├── trading_day.rs
│   │   ├── settlement_day.rs
│   │   ├── trading_session.rs
│   │   ├── session_boundary.rs
│   │   ├── overnight_session.rs
│   │   ├── early_close.rs
│   │   ├── exceptional_closure.rs
│   │   ├── cutoff.rs
│   │   └── calendar_mapping.rs
│   │
│   ├── reporting/
│   │   ├── mod.rs
│   │   ├── temporal_window.rs
│   │   ├── as_of.rs
│   │   ├── rolling_window.rs
│   │   ├── period_to_date.rs
│   │   ├── comparative_window.rs
│   │   ├── time_bucket.rs
│   │   └── partition.rs
│   │
│   ├── historical/
│   │   ├── mod.rs
│   │   ├── historical_date.rs
│   │   ├── calendar_reform.rs
│   │   ├── missing_dates.rs
│   │   ├── historical_era.rs
│   │   ├── historical_timezone.rs
│   │   ├── historical_holiday.rs
│   │   └── historical_resolution.rs
│   │
│   ├── temporal/
│   │   ├── mod.rs
│   │   ├── effective_period.rs
│   │   ├── publication_time.rs
│   │   ├── knowledge_time.rs
│   │   ├── temporal_query.rs
│   │   ├── temporal_precision.rs
│   │   ├── partial_date.rs
│   │   └── uncertainty.rs
│   │
│   ├── parsing/
│   │   ├── mod.rs
│   │   ├── date.rs
│   │   ├── time.rs
│   │   ├── datetime.rs
│   │   ├── instant.rs
│   │   ├── offset.rs
│   │   ├── duration.rs
│   │   ├── interval.rs
│   │   ├── recurrence.rs
│   │   ├── strict.rs
│   │   └── ambiguous_input.rs
│   │
│   ├── formatting/
│   │   ├── mod.rs
│   │   ├── date.rs
│   │   ├── time.rs
│   │   ├── datetime.rs
│   │   ├── instant.rs
│   │   ├── duration.rs
│   │   ├── interval.rs
│   │   ├── fiscal_period.rs
│   │   └── format_definition.rs
│   │
│   ├── localisation/
│   │   ├── mod.rs
│   │   ├── locale_reference.rs
│   │   ├── month_names.rs
│   │   ├── weekday_names.rs
│   │   ├── era_names.rs
│   │   ├── date_pattern.rs
│   │   ├── time_pattern.rs
│   │   ├── week_preferences.rs
│   │   ├── numeral_system.rs
│   │   └── calendar_preferences.rs
│   │
│   ├── standards/
│   │   ├── mod.rs
│   │   ├── iso_8601.rs
│   │   ├── rfc_3339.rs
│   │   ├── rfc_5545.rs
│   │   ├── rfc_9557.rs
│   │   ├── iana_tzdb.rs
│   │   ├── unicode_cldr.rs
│   │   ├── financial_conventions.rs
│   │   └── standard_version.rs
│   │
│   ├── registry/
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   ├── registry_reader.rs
│   │   ├── registry_builder.rs
│   │   ├── registration.rs
│   │   ├── lookup.rs
│   │   ├── query.rs
│   │   │
│   │   ├── indexes/
│   │   │   ├── mod.rs
│   │   │   ├── calendar.rs
│   │   │   ├── timezone.rs
│   │   │   ├── jurisdiction.rs
│   │   │   ├── holiday.rs
│   │   │   └── temporal.rs
│   │   │
│   │   ├── snapshots/
│   │   │   ├── mod.rs
│   │   │   ├── snapshot.rs
│   │   │   ├── manifest.rs
│   │   │   ├── comparison.rs
│   │   │   └── retention.rs
│   │   │
│   │   └── overlays/
│   │       ├── mod.rs
│   │       ├── organisation.rs
│   │       ├── book.rs
│   │       ├── local.rs
│   │       └── resolution.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── calendar.rs
│   │   ├── date.rs
│   │   ├── instant.rs
│   │   ├── timezone.rs
│   │   ├── holiday.rs
│   │   ├── business_calendar.rs
│   │   ├── fiscal_calendar.rs
│   │   ├── recurrence.rs
│   │   ├── schedule.rs
│   │   ├── registry.rs
│   │   └── validation_report.rs
│   │
│   ├── provenance/
│   │   ├── mod.rs
│   │   ├── source_reference.rs
│   │   ├── publication.rs
│   │   ├── authority_reference.rs
│   │   ├── verification_status.rs
│   │   ├── licensing.rs
│   │   └── source_history.rs
│   │
│   ├── integrity/
│   │   ├── mod.rs
│   │   ├── canonical_representation.rs
│   │   ├── digest_reference.rs
│   │   ├── signature_envelope.rs
│   │   ├── manifest_validation.rs
│   │   └── verifier.rs
│   │
│   ├── interoperability/
│   │   ├── mod.rs
│   │   ├── canonical_schema.rs
│   │   ├── schema_version.rs
│   │   ├── json.rs
│   │   ├── csv.rs
│   │   ├── icalendar.rs
│   │   ├── import.rs
│   │   └── export.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_dates.rs
│   │   ├── legacy_clock.rs
│   │   ├── legacy_epoch_seconds.rs
│   │   ├── legacy_period.rs
│   │   ├── legacy_timestamp.rs
│   │   └── migration_report.rs
│   │
│   ├── updates/
│   │   ├── mod.rs
│   │   ├── update_package.rs
│   │   ├── update_manifest.rs
│   │   ├── change_set.rs
│   │   ├── delta.rs
│   │   ├── staging.rs
│   │   ├── verification.rs
│   │   ├── activation.rs
│   │   ├── rollback.rs
│   │   └── recovery.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── registry_health.rs
│       ├── calendar_coverage.rs
│       ├── timezone_coverage.rs
│       ├── holiday_coverage.rs
│       ├── clock_quality.rs
│       ├── unresolved_dates.rs
│       └── diagnostic.rs
│
├── data/
│   ├── README.md
│   ├── calendars/
│   │   ├── arithmetic/
│   │   ├── observational/
│   │   ├── tabulated/
│   │   ├── historical/
│   │   └── custom_templates/
│   │
│   ├── timezones/
│   │   ├── iana/
│   │   │   ├── releases/
│   │   │   ├── transitions/
│   │   │   └── aliases/
│   │   └── historical/
│   │
│   ├── time_scales/
│   │   └── leap_seconds/
│   │
│   ├── holidays/
│   │   ├── africa/
│   │   ├── asia/
│   │   ├── europe/
│   │   ├── north_america/
│   │   ├── south_america/
│   │   ├── oceania/
│   │   ├── international/
│   │   ├── religious/
│   │   ├── regional/
│   │   └── historical/
│   │
│   ├── business_calendars/
│   │   ├── national/
│   │   ├── regional/
│   │   ├── banking/
│   │   ├── settlement/
│   │   └── templates/
│   │
│   ├── fiscal_calendars/
│   │   ├── government/
│   │   ├── commercial/
│   │   ├── retail/
│   │   └── templates/
│   │
│   ├── market_calendars/
│   │   ├── securities/
│   │   ├── commodities/
│   │   ├── derivatives/
│   │   └── settlement/
│   │
│   ├── conventions/
│   │   ├── business_day/
│   │   ├── day_count/
│   │   └── roll/
│   │
│   ├── localisation/
│   ├── historical_reforms/
│   ├── standards/
│   ├── schemas/
│   ├── snapshots/
│   ├── manifests/
│   └── licenses/
│
├── docs/
│   ├── architecture/
│   ├── contracts/
│   ├── decisions/
│   ├── temporal_model/
│   ├── calendar_systems/
│   ├── timezones/
│   ├── time_scales/
│   ├── business_calendars/
│   ├── financial_conventions/
│   ├── fiscal_calendars/
│   ├── schedules/
│   ├── data_governance/
│   ├── security/
│   ├── migration/
│   ├── verification/
│   └── file_specifications/
│
├── tests/
│   ├── primitives/
│   ├── calendar_systems/
│   ├── conversions/
│   ├── arithmetic/
│   ├── intervals/
│   ├── boundaries/
│   ├── timezones/
│   ├── daylight_saving/
│   ├── leap_seconds/
│   ├── clocks/
│   ├── holidays/
│   ├── business_days/
│   ├── financial_conventions/
│   ├── fiscal_calendars/
│   ├── recurrence/
│   ├── schedules/
│   ├── market_calendars/
│   ├── reporting_windows/
│   ├── historical/
│   ├── parsing/
│   ├── formatting/
│   ├── localisation/
│   ├── registry/
│   ├── provenance/
│   ├── integrity/
│   ├── updates/
│   ├── recovery/
│   ├── compatibility/
│   ├── interoperability/
│   ├── completeness/
│   ├── concurrency/
│   ├── property/
│   ├── fuzz/
│   ├── offline/
│   ├── scale/
│   ├── integration/
│   └── fixtures/
│
└── benches/
    ├── date_conversion.rs
    ├── instant_conversion.rs
    ├── timezone_resolution.rs
    ├── business_day_count.rs
    ├── day_count_fraction.rs
    ├── fiscal_period_lookup.rs
    ├── recurrence_expansion.rs
    ├── schedule_generation.rs
    ├── registry_loading.rs
    └── concurrent_readers.rs
```

### 7.1 Structural requirements

Calendar-specific source modules shall exist only where genuinely different algorithms or contracts are required.

Calendar variants that can share algorithms must do so. Country-specific holidays, time-zone changes, fiscal definitions and market operating hours should ordinarily be reference-data records rather than individual Rust implementations.

Repeated filenames across validation, resolution and definition directories represent different responsibilities, not permission to duplicate the underlying calculations.

### 8\. Canonical temporal primitives

The existing floating-point timestamp representation must not remain the authoritative internal temporal representation.

Illustrative proposed contracts:

```rust
pub struct EpochDay(i64);

pub struct Instant {
    seconds: i128,
    nanoseconds: u32,
    time_scale: TimeScaleId,
}

pub struct ExactDuration {
    seconds: i128,
    nanoseconds: u32,
}

pub struct CivilDate {
    calendar: CalendarDefinitionId,
    year: i64,
    month: MonthIdentifier,
    day: u32,
}
```

These types must have validated constructors and private internal fields.

The proposed numeric representations must be reviewed against interoperability, storage and precision requirements before freezing.

### 8.1 Precision requirements

| Representation                   | Requirement                                   |
| -------------------------------- | --------------------------------------------- |
| Calendar dates                   | Exact                                         |
| Whole seconds                    | Exact                                         |
| Milliseconds                     | Exact                                         |
| Microseconds                     | Exact                                         |
| Nanoseconds                      | Exact within the supported representation     |
| Higher precision                 | Explicit extension or loss-of-precision error |
| Financial year fractions         | Exact rational representation where possible  |
| Historical uncertainty           | Explicit metadata                             |
| Floating-point legacy timestamps | Compatibility boundary only                   |

There shall be no silent rounding, saturation, overflow or conversion to an unrelated timestamp.

### 9\. Calendar identity

Every calendar definition shall have a stable identity and an immutable definition revision.

| Identifier           | Responsibility                |
| -------------------- | ----------------------------- |
| CalendarId           | Permanent calendar identity   |
| CalendarDefinitionId | Immutable definition revision |
| TimeZoneId           | Regional time-zone identity   |
| TimeZoneDefinitionId | Versioned time-zone rules     |
| HolidayCalendarId    | Holiday calendar identity     |
| BusinessCalendarId   | Business calendar identity    |
| FiscalCalendarId     | Fiscal calendar identity      |
| ConventionId         | Financial temporal convention |
| ScheduleDefinitionId | Schedule rule identity        |
| CalendarSnapshotId   | Immutable registry snapshot   |

Calendar identity must not depend exclusively on a display name.

### 10\. Calendar-system interface

Illustrative proposed interface:

```rust
pub trait CalendarSystem {
    fn definition_id(&self) -> &CalendarDefinitionId;

    fn validate(
        &self,
        date: &CivilDate,
    ) -> Result<(), CalendarError>;

    fn to_epoch_day(
        &self,
        date: &CivilDate,
    ) -> Result<EpochDay, CalendarError>;

    fn from_epoch_day(
        &self,
        day: EpochDay,
    ) -> Result<CivilDate, CalendarError>;

    fn days_in_month(
        &self,
        year: i64,
        month: &MonthIdentifier,
    ) -> Result<u32, CalendarError>;
}
```

Calendar implementations must declare their supported date ranges, variants, conversion guarantees and source dependencies.

Unsupported dates must produce explicit errors.

### 11\. Calendar conversion

The system shall convert between supported calendar systems using a common canonical day representation where a deterministic mapping exists.

Calendar conversion must preserve the underlying day while allowing different calendar representations.

The original calendar identity and input representation must remain recoverable when required for historical evidence.

Observational calendars may require a confirmed mapping, a provisional mapping or an unresolved result rather than an exact conversion.

### 12\. Calendar arithmetic

The crate shall support exact and validated operations involving years, months, weeks, days, hours, minutes, seconds and subsecond durations.

It must distinguish calendar arithmetic from elapsed-time arithmetic.

For example, adding one calendar month to 31 January requires an explicit adjustment convention.

### Calendar arithmetic example

Add one calendar month to 31 January.

2026

2028 (leap year)

Clamp to last valid day

Carry excess days forward

Reject invalid resulting date

Preserve end-of-month convention

Calculated result

### 28 February 2026

The adjustment policy must be supplied explicitly or obtained from an authoritative, versioned schedule definition.

### 13\. Time-zone infrastructure

Vimbai shall support the complete approved IANA Time Zone Database, including available historical transitions and aliases.

Examples include:

| Time zone    | Identifier          |
| ------------ | ------------------- |
| Harare       | Africa/Harare       |
| Johannesburg | Africa/Johannesburg |
| Nairobi      | Africa/Nairobi      |
| London       | Europe/London       |
| New York     | America/New_York    |
| Dubai        | Asia/Dubai          |
| Kolkata      | Asia/Kolkata        |
| Tokyo        | Asia/Tokyo          |
| Sydney       | Australia/Sydney    |
| UTC          | Etc/UTC             |

The crate must not hardcode current offsets for geographical time zones.

Time-zone rules can change through legislation.

A historical transaction must remain reproducible using the applicable time-zone database revision.

### 14\. Daylight-saving transitions

Local times can be ambiguous or nonexistent when clocks change.

Forward clock transition

Backward clock transition

Illustrative transitions. Actual transition times and durations depend on the versioned regional rules.

Resolution outcomes shall distinguish:

| Outcome     | Meaning                                   |
| ----------- | ----------------------------------------- |
| Unique      | One corresponding instant                 |
| Ambiguous   | Multiple corresponding instants           |
| Nonexistent | Local time falls inside a transition gap  |
| Unknown     | Required time-zone definition unavailable |
| Unsupported | Outside the available rule coverage       |

Calendar must not silently choose between ambiguous instants unless an explicit policy authorises that choice.

### 15\. Time scales and leap seconds

Vimbai shall distinguish UTC, TAI, Unix/POSIX time and GPS time where required for interoperability.

The Calendar crate shall maintain versioned leap-second reference data and explicit conversion semantics.

A Unix timestamp does not independently preserve every UTC leap-second distinction.

Conversions that cannot preserve the original temporal information must report that limitation.

Future leap seconds or time-scale reforms must not be assumed before authoritative information is available.

### 16\. Clock architecture

The existing `moment()` function obtains a system-clock reading.

The expanded architecture must distinguish observed wall time from monotonic elapsed time.

| Clock                      | Responsibility                                 |
| -------------------------- | ---------------------------------------------- |
| System clock               | Observed wall-clock time                       |
| Monotonic clock            | Measuring elapsed runtime                      |
| Fixed clock                | Deterministic calculation and testing          |
| Simulated clock            | Scenario and simulation execution              |
| External clock observation | Time supplied by an approved external provider |
| Recorded clock             | Replay using previously recorded observations  |

Illustrative contract:

```rust
pub trait Clock {
    fn now(
        &self,
    ) -> Result<ClockObservation, ClockError>;
}
```

A clock observation should carry the represented instant, source, precision and available uncertainty information.

The Calendar crate must not claim that a system-clock reading proves when a transaction actually occurred.

### 17\. Deterministic temporal processing

Financial calculations must not implicitly read the system clock.

For example:

```rust
pub struct TemporalContext {
    pub as_of: Instant,
    pub calendar_snapshot: CalendarSnapshotId,
    pub timezone: TimeZoneDefinitionId,
    pub fiscal_calendar: Option<FiscalCalendarId>,
}
```

A calculation performed twice using the same temporal context must produce the same temporal result.

The runtime may obtain the current time, but it must supply that time explicitly to deterministic calculations.

### 18\. Worldwide public holiday infrastructure

Vimbai shall support authoritative public holiday calendars across every documented jurisdiction.

Coverage shall include national holidays, provincial holidays, municipal holidays, religious observances, banking holidays, market holidays, special government-declared holidays and exceptional closures.

| Holiday rule            | Example                                       |
| ----------------------- | --------------------------------------------- |
| Fixed date              | Annual independence anniversary               |
| Relative weekday        | First Monday of a month                       |
| Calendar-relative       | Holiday defined in a non-Gregorian calendar   |
| Lunar                   | Observational or calculated religious holiday |
| Substitution            | Holiday observed on another working day       |
| One-off                 | Special government declaration                |
| Partial closure         | Half-day holiday                              |
| Exceptional working day | Normally non-working day declared operational |

Holiday data shall preserve its jurisdiction, effective period, authority, original date, observed date and confirmation status.

### 19\. Business calendars

The crate must not assume that Saturday and Sunday are universally non-working days.

### Configurable working week

Saturday and Sunday weekend

Friday and Saturday weekend

Sunday-only weekend

Seven-day operation

Mon

Tue

Wed

Thu

Fri

Sat

Sun

Illustrative weekly rules before holidays and exceptional closures are applied.

Working-week definitions must be effective-dated because jurisdictions and organisations can change their working arrangements.

### 20\. Joint business calendars

Cross-border transactions may depend on several business calendars simultaneously.

For example, a contractual settlement date might require banks in Zimbabwe, the United Kingdom and the United States to be operating.

The crate shall support configurable composition rules.

| Composition          | Meaning                                      |
| -------------------- | -------------------------------------------- |
| All open             | Every selected calendar must be open         |
| Any open             | At least one selected calendar must be open  |
| Primary calendar     | A designated calendar controls               |
| Explicit combination | Validated composition of calendar conditions |

The number of participating calendars must not be arbitrarily limited.

### 21\. Business-day adjustment conventions

Financial instruments and commercial contracts frequently require date adjustments.

| Convention         | Behaviour                                                                           |
| ------------------ | ----------------------------------------------------------------------------------- |
| Unadjusted         | Retain the original date                                                            |
| Following          | Move to the next business day                                                       |
| Modified Following | Move forward unless this crosses the applicable month boundary, then move backwards |
| Preceding          | Move to the previous business day                                                   |
| Modified Preceding | Move backwards unless this crosses the applicable month boundary, then move forward |
| Nearest            | Move to the nearest business day using an explicit tie rule                         |
| Custom             | Apply a validated declarative convention                                            |

The unadjusted contractual date and adjusted operational date must both be preserved.

### 21.1 Interactive adjustment example

### Payment due on Sunday, 31 January 2027

Assuming Saturday and Sunday are non-working days and there are no additional holidays.

Fri

29 Jan

Sat

30 Jan

Sun

31 Jan Original

Mon

1 Feb

Tue

2 Feb

Wed

3 Feb

Following

Modified Following

Preceding

Unadjusted

Adjusted payment date

### 1 February 2027

### 22\. Financial day-count conventions

Calendar shall provide reusable temporal fractions required by financial calculations.

| Convention          | Required support     |
| ------------------- | -------------------- |
| Actual/360          | Yes                  |
| Actual/365 Fixed    | Yes                  |
| Actual/365L         | Yes                  |
| Actual/Actual ISDA  | Yes                  |
| Actual/Actual ICMA  | Yes                  |
| Actual/Actual AFB   | Yes                  |
| 30/360 US           | Yes                  |
| 30E/360             | Yes                  |
| 30E/360 ISDA        | Yes                  |
| 30E+/360            | Yes                  |
| Business/252        | Yes                  |
| No-Leap conventions | Yes                  |
| Custom conventions  | Validated extensions |

Calendar shall calculate the applicable day count or year fraction.

Financial Mathematics shall calculate interest, discounting and other financial amounts.

For example:

\\text{Interest}=P\\times r\\times f

Where Calendar supplies , the applicable year fraction. Financial Mathematics owns the monetary calculation.

### 22.1 Day-count comparison

### Illustrative day-count impact

Principal (USD)

Annual interest rate

5%

Actual elapsed days

90 days

Actual/360

Year fraction: 90/360

### $125.00

Actual/365

Year fraction: 90/365

### $123.29

Simple-interest illustration only. Production monetary calculations must use Vimbai's exact Money and Financial Mathematics contracts.

The crate must not approximate all day-count conventions by dividing elapsed days by 365.

### 23\. Fiscal calendar infrastructure

Vimbai shall support organisations whose financial years do not correspond to January through December.

| Fiscal structure               | Required support |
| ------------------------------ | ---------------- |
| January–December               | Yes              |
| April–March                    | Yes              |
| July–June                      | Yes              |
| October–September              | Yes              |
| Arbitrary financial-year start | Yes              |
| Monthly periods                | Yes              |
| Quarterly periods              | Yes              |
| Weekly periods                 | Yes              |
| Thirteen-period years          | Yes              |
| 4-4-5 retail calendars         | Yes              |
| 4-5-4 retail calendars         | Yes              |
| 5-4-4 retail calendars         | Yes              |
| 52-week years                  | Yes              |
| 53-week years                  | Yes              |
| Shortened financial years      | Yes              |
| Extended financial years       | Yes              |
| Custom reporting periods       | Yes              |

### 23.1 Configurable fiscal-year example

Financial year starts inJul

### Jul 2026 – Jun 2027

Q1

Jul

2026

Aug

2026

Sep

2026

Q2

Oct

2026

Nov

2026

Dec

2026

Q3

Jan

2027

Feb

2027

Mar

2027

Q4

Apr

2027

May

2027

Jun

2027

Illustrative twelve-month fiscal calendar. Actual period boundaries are defined by the selected fiscal calendar revision.

Calendar shall determine the boundaries and identities of these periods.

Accounting shall determine whether a period is open, closed, locked, reopened or otherwise restricted.

### 24\. Retail and week-based fiscal calendars

A 4-4-5 calendar divides a typical quarter into periods containing four, four and five weeks.

### Illustrative 4-4-5 fiscal quarter

Period 1

1

2

3

4

Period 2

5

6

7

8

Period 3

9

10

11

12

13

13 weeks · 91 calendar days. Additional-week placement in a 53-week year must follow the fiscal definition.

The architecture must support explicit year-end anchoring rules, leap-week placement and comparative-period mappings.

### 25\. Continuous accounting and real-time reporting

This is a fundamental requirement for Vimbai.

Users shall be able to request financial statements and reports for any supported temporal interval without being forced to wait for the end of an accounting month or year.

Calendar shall provide boundaries for:

| Reporting interval         | Support |
| -------------------------- | ------- |
| Individual instant         | Yes     |
| Second                     | Yes     |
| Minute                     | Yes     |
| Hour                       | Yes     |
| Day                        | Yes     |
| Week                       | Yes     |
| Month                      | Yes     |
| Quarter                    | Yes     |
| Financial year             | Yes     |
| Calendar year              | Yes     |
| Rolling interval           | Yes     |
| Custom historical interval | Yes     |
| Inception to date          | Yes     |
| Comparative interval       | Yes     |

Accounting must still distinguish committed financial information from estimates, incomplete accruals, unposted transactions and adjustments not yet recognised.

Calendar supplies the temporal query. Accounting and Ledger supply the financial information.

### 26\. Reporting-window architecture

The crate shall support reusable temporal window definitions.

| Window                 | Meaning                                      |
| ---------------------- | -------------------------------------------- |
| Today                  | Current local calendar day                   |
| Yesterday              | Previous local calendar day                  |
| Week to date           | Start of applicable week through as-of time  |
| Month to date          | Start of applicable month through as-of time |
| Quarter to date        | Start of applicable quarter                  |
| Year to date           | Start of calendar year                       |
| Financial year to date | Start of applicable financial year           |
| Rolling 24 hours       | Exact elapsed-time window                    |
| Rolling 30 days        | Explicit calendar-day or duration semantics  |
| Previous period        | Previous equivalent period                   |
| Custom interval        | Explicit user-selected boundaries            |

The Calendar crate must distinguish a rolling 24-hour interval from a local calendar day.

It must also distinguish a reporting date from the instant at which the report was generated.

### 27\. Temporal intervals

The preferred internal interval convention shall be half-open intervals.

```text
[start, end)
```

The start is included and the end is excluded.

This avoids counting a transaction twice when adjacent reporting periods share a boundary.

A transaction at the exact shared boundary belongs to February, not both months.

External contractual conventions using inclusive endpoints must be translated explicitly without changing their intended meaning.

### 28\. Recurrence infrastructure

Calendar shall generate recurring temporal occurrences without executing the associated business activity.

Supported recurrence patterns shall include:

| Frequency  | Examples                         |
| ---------- | -------------------------------- |
| Subdaily   | Every hour or minute             |
| Daily      | Every calendar or business day   |
| Weekly     | Selected weekdays                |
| Monthly    | Selected day or month-end        |
| Quarterly  | Every three applicable months    |
| Semiannual | Every six applicable months      |
| Annual     | Anniversary-based recurrence     |
| Fiscal     | Defined financial periods        |
| Custom     | Validated recurrence expressions |

The architecture shall support recurrence anchors, inclusion dates, exclusion dates, termination dates, occurrence counts and unbounded recurrence definitions.

Unbounded definitions must be evaluated through bounded queries or lazy iterators rather than materialising infinite schedules.

### 29\. Financial schedule generation

Calendar shall generate temporal schedules for:

| Financial activity   | Calendar responsibility             |
| -------------------- | ----------------------------------- |
| Loan repayments      | Payment dates                       |
| Mortgage instalments | Repayment intervals                 |
| Bond coupons         | Coupon dates and accrual boundaries |
| Treasury bills       | Maturity dates                      |
| Deposits             | Interest and maturity dates         |
| Lease contracts      | Payment dates                       |
| Insurance            | Premium dates                       |
| Pensions             | Contribution and benefit dates      |
| Payroll              | Pay-cycle dates                     |
| Depreciation         | Applicable temporal intervals       |
| Accruals             | Recognition intervals               |
| Prepayments          | Release intervals                   |
| Subscriptions        | Renewal dates                       |
| Taxation             | Rule-supplied deadline calculations |
| Investment           | Settlement and valuation dates      |

The Calendar crate shall not calculate the associated monetary amounts or post financial entries.

### 30\. Bond and financial instrument schedules

The Financial Instruments crate shall provide contractual terms.

Calendar shall generate the corresponding temporal structure.

For example, consider a hypothetical bond with semiannual coupons and a three-year term.

### Illustrative bond schedule

Calendar determines dates and accrual intervals. Financial Instruments and financial calculation components determine contractual cash-flow amounts.

The crate must support forward and backward schedule generation, initial and final stub periods, irregular intervals, month-end rules, fixing dates, payment lags and settlement lags.

### 31\. Market calendars

Financial markets do not necessarily operate on the same schedule as national governments or commercial banks.

The crate shall support:

| Market feature          | Requirement                                 |
| ----------------------- | ------------------------------------------- |
| Trading days            | Versioned definitions                       |
| Trading sessions        | Local opening and closing boundaries        |
| Overnight sessions      | Cross-midnight support                      |
| Multiple daily sessions | Arbitrary session structures                |
| Early closing           | Exceptional schedules                       |
| Settlement days         | Independent settlement calendars            |
| Market holidays         | Authoritative references                    |
| Temporary closure       | Effective-dated exceptional data            |
| Cutoff times            | Versioned temporal rules                    |
| Continuous markets      | Configurable 24-hour or seven-day operation |

Market identity and market-data prices remain outside Calendar.

Calendar must distinguish a scheduled market session from confirmation that a market actually operated during that session.

### 32\. Settlement-date calculations

The architecture shall support contractual settlement conventions such as T+0, T+1, T+2 and arbitrary validated business-day offsets.

No universal settlement delay shall be hardcoded.

### Illustrative settlement calculation

Trade date: Friday, 4 December 2026. Saturday and Sunday are non-working days; no additional holidays assumed.

T+0

T+1

T+2

T+3

Fri

4

Sat

5

Sun

6

Mon

7

Tue

8

Wed

9

Settlement date

### 8 December 2026

The contractual settlement convention shall come from the relevant instrument or business domain.

### 33\. Historical calendar preservation

Different jurisdictions adopted calendar reforms at different times.

The crate must support historical calendar definitions without assuming that the Gregorian calendar was universally in use throughout history.

Historical records may include dates that use discontinued calendar systems, previous eras or locally applicable calendar reforms.

For example, during the Gregorian reform of 1582, participating jurisdictions skipped dates between 4 October and 15 October.

Other jurisdictions adopted the reform later.

Calendar must distinguish:

| Representation            | Meaning                                            |
| ------------------------- | -------------------------------------------------- |
| Historical civil date     | Date used under the applicable historical calendar |
| Proleptic date            | Modern computational calendar extended backwards   |
| Converted date            | Equivalent date in another calendar                |
| Uncertain historical date | Date whose mapping cannot be established exactly   |

Historical conversions must retain their assumptions and provenance.

### 34\. Partial and uncertain dates

Not every source document provides a complete timestamp.

Examples include:

```text
2026
December 2026
Approximately 1900
Before 15 June 2026
Between January and March 2026
Date unknown
```

Calendar shall represent partial dates, bounded uncertainty and unknown values explicitly.

It must not automatically convert a year-only value into 1 January or a date-only value into midnight UTC unless the consuming contract explicitly requires that interpretation.

### 35\. International standards

| Standard or source   | Intended integration                             |
| -------------------- | ------------------------------------------------ |
| ISO 8601             | Date, time, duration and interval representation |
| RFC 3339             | Internet timestamp representation                |
| RFC 9557             | Extended date-time information                   |
| RFC 5545             | iCalendar recurrence interoperability            |
| IANA TZDB            | Regional time-zone rules                         |
| Unicode CLDR         | Calendar and locale metadata                     |
| BCP 47               | Locale and language references                   |
| ISDA conventions     | Applicable financial day-count and date rules    |
| ICMA conventions     | Applicable fixed-income temporal rules           |
| National authorities | Official holidays and calendar changes           |
| IERS publications    | Leap-second reference information                |

The crate must preserve standard versions and respect applicable licensing and redistribution requirements.

It must not claim conformance to a standard without corresponding verification evidence.

### 36\. Parsing and formatting

The architecture shall distinguish strict canonical parsing from user-facing localised parsing.

For example:

```text
03/04/2026
```

This could mean 3 April or 4 March depending on the applicable convention.

The parser must use an explicitly supplied format or locale context, or return an ambiguous result.

| Input condition         | Required behaviour                      |
| ----------------------- | --------------------------------------- |
| Valid canonical date    | Accept                                  |
| Invalid leap day        | Reject                                  |
| Invalid month           | Reject                                  |
| Invalid offset          | Reject                                  |
| Ambiguous date          | Request or return disambiguation        |
| Non-finite timestamp    | Reject                                  |
| Unknown calendar        | Explicit error                          |
| Unsupported precision   | Explicit error or authorised conversion |
| Historical partial date | Preserve uncertainty                    |

Formatting must not alter the underlying canonical temporal value.

### 37\. Localisation

Calendar shall support localised month names, weekday names, era names, date patterns, time patterns, numeral systems and calendar preferences.

The user's preferred display calendar must remain independent of the organisation's fiscal calendar and the canonical transaction representation.

For example, a user may display dates using the Islamic calendar while an organisation maintains Gregorian fiscal periods.

Both representations must remain consistent with the underlying temporal information.

### 38\. Jurisdiction integration

The existing Jurisdiction design establishes country, territory, authority and jurisdictional reference infrastructure.

Calendar shall consume canonical jurisdiction references for:

| Information                | Calendar responsibility                |
| -------------------------- | -------------------------------------- |
| Public holidays            | Applicable holiday definitions         |
| Working weeks              | Effective-dated working arrangements   |
| Regional time zones        | Time-zone associations                 |
| Government financial years | Published fiscal calendar definitions  |
| Historical reforms         | Jurisdiction-specific calendar changes |
| Exceptional closures       | Authority-declared temporal exceptions |

Jurisdiction shall own jurisdiction identities and authority definitions.

Calendar shall own temporal rules associated with those identities.

Neither crate shall duplicate the other's registry.

### 39\. Currency and Units integration

Currency shall retain monetary identity, denominations, minor units and currency lifecycle.

Units shall retain general physical measurement and unit-conversion infrastructure.

Calendar shall own temporal semantics involving calendar dates, civil time, time zones and calendar-relative periods.

For example:

* Units may define a second as a measurement unit.

* Calendar determines the elapsed duration between two represented instants.

* Calendar determines whether adding one month changes a date by 28, 29, 30 or 31 calendar days.

There must not be two independent authoritative implementations of elapsed-time conversion.

### 40\. Accounting integration

The existing Accounting crate must retain:

| Responsibility                     | Ownership  |
| ---------------------------------- | ---------- |
| Recognition of income and expenses | Accounting |
| Accrual recognition                | Accounting |
| Prepayment recognition             | Accounting |
| Financial statement generation     | Accounting |
| Accounting period closing          | Accounting |
| Accounting period reopening        | Accounting |
| Adjusting journal entries          | Accounting |
| Accounting policy application      | Accounting |
| Fiscal period boundary computation | Calendar   |
| Temporal report-window computation | Calendar   |

The verified `domains/accounting/src/periods.rs` must eventually consume reusable calendar-period calculations instead of maintaining independent Gregorian month-end logic.

However, its posting restrictions and book-specific closing decisions must remain in Accounting.

### 41\. Ledger Core integration

Calendar must not duplicate Ledger Core.

It shall not implement double-entry validation, journal balancing, ledger hash chains, reversals, transaction durability, financial posting, ledger balances or ledger concurrency control.

A financial transaction may retain temporal metadata such as:

```text
Transaction identifier
Effective business date
Occurrence instant
Recording instant
Settlement date
Calendar definition revision
Time-zone definition revision
Fiscal period reference
Calendar snapshot reference
```

The authoritative transaction record remains with the appropriate ledger and storage components.

### 41.1 Transaction ordering

Two transactions can have identical timestamps.

Calendar timestamps must not be used as the sole mechanism for establishing financial transaction order.

Ledger ordering must rely on its authoritative sequencing and concurrency contracts.

A system-clock adjustment must never reorder committed financial transactions.

### 42\. Temporal dimensions of financial information

Vimbai must distinguish the different dates associated with a transaction.

| Temporal dimension | Meaning                                |
| ------------------ | -------------------------------------- |
| Occurrence time    | When the economic event occurred       |
| Effective date     | Date on which the event is recognised  |
| Recording time     | When Vimbai recorded the event         |
| Posting time       | When the financial entry was committed |
| Settlement date    | When settlement occurs                 |
| Value date         | Applicable contractual value date      |
| Due date           | When an obligation becomes due         |
| Maturity date      | When an instrument matures             |
| Valuation date     | Date associated with a measurement     |
| Reporting date     | Date or instant used for reporting     |
| Knowledge time     | When information became available      |
| Correction time    | When a correction was recorded         |

Calendar shall provide canonical types and operations for these temporal values.

The consuming domains shall define their business meaning.

### 43\. Taxation integration

Calendar shall support deadline calculation using rules supplied by Taxation.

Examples include monthly filing deadlines, annual tax periods, business-day extensions, statutory holidays and effective-dated tax windows.

Calendar must not independently determine whether a tax return is required or whether a taxpayer qualifies for an extension.

The Taxation domain owns those decisions.

### 44\. Security and distributed-system integration

The Calendar crate shall support exact temporal comparisons required by security-related components.

Examples include token validity intervals, certificate validity periods, policy effective dates, temporary permissions and session expiration.

However, Calendar shall not authenticate users, validate cryptographic signatures independently, enforce access policies or manage distributed consensus.

Security must decide how clock uncertainty affects access decisions.

Distributed infrastructure must own logical clocks, causal ordering, replication sequencing and consensus where applicable.

A wall-clock timestamp must not be treated as proof of distributed event ordering.

### 45\. Vimbai Intelligence integration

Vimbai Intelligence may consume deterministic Calendar validation to identify temporal inconsistencies.

| Detection               | Example                                              |
| ----------------------- | ---------------------------------------------------- |
| Invalid date            | 30 February                                          |
| Ambiguous local time    | Repeated daylight-saving hour                        |
| Invalid sequence        | Maturity preceding issue date                        |
| Missed obligation       | Due date passed                                      |
| Schedule drift          | Monthly occurrence no longer follows its anchor      |
| Fiscal mismatch         | Transaction assigned to an unrelated fiscal period   |
| Time-zone inconsistency | Offset incompatible with selected time-zone revision |
| Stale calendar          | Holiday information outside confirmed coverage       |
| Duplicate occurrence    | Adjusted dates collide                               |
| Clock inconsistency     | Observed system time moves backwards                 |

Calendar shall supply structured facts and validation results.

Intelligence shall own higher-level interpretation, recommendations and cross-domain analysis.

### 46\. OCR and multimodal integration

OCR and multimodal components may extract dates from invoices, bank statements, handwritten books, contracts, receipts, tax documents and historical records.

Calendar shall resolve and validate extracted temporal representations.

The original text, OCR confidence and source evidence must remain separate from the canonical temporal result.

An uncertain OCR extraction must not become a confirmed transaction date merely because it can be parsed.

### 47\. Registry architecture

The Calendar registry shall support independently versioned definitions.

| Registry layer        | Responsibility                      |
| --------------------- | ----------------------------------- |
| Global baseline       | Common calendar systems             |
| Time-zone registry    | Regional time-zone definitions      |
| Holiday registry      | Public and institutional holidays   |
| Business registry     | Working-day definitions             |
| Fiscal registry       | Financial calendar definitions      |
| Market registry       | Trading and settlement schedules    |
| Historical registry   | Previous temporal rules             |
| Organisation overlays | Organisation-specific schedules     |
| Book overlays         | Book-specific temporal preferences  |
| Local registry        | Offline custom definitions          |
| Federated registry    | Independently administered packages |

Private overlays must not overwrite authoritative public definitions.

They may create independently identified calendar variants.

### 48\. Reference-data governance

Potential authoritative sources include IANA, Unicode, national governments, national gazettes, central banks, securities exchanges, settlement institutions, international financial associations and documented historical archives.

Each imported definition must preserve:

| Metadata            | Requirement                                   |
| ------------------- | --------------------------------------------- |
| Source              | Traceable authoritative reference             |
| Publication date    | When published                                |
| Effective period    | When applicable                               |
| Knowledge time      | When obtained                                 |
| Definition version  | Immutable revision                            |
| Verification status | Confirmed, provisional or unresolved          |
| Coverage            | Supported dates and jurisdictions             |
| Licensing           | Applicable redistribution rights              |
| Integrity evidence  | Approved digest and authentication references |

Future public holidays and observational calendar dates must be marked provisional when they have not been officially confirmed.

### 49\. Offline-first operation

| Operation                                   | Internet required?                          |
| ------------------------------------------- | ------------------------------------------- |
| Date validation                             | No                                          |
| Calendar arithmetic                         | No                                          |
| Calendar conversion using local definitions | No                                          |
| Time-zone conversion using local rules      | No                                          |
| Business-day calculation                    | No                                          |
| Holiday lookup                              | No                                          |
| Fiscal-period resolution                    | No                                          |
| Schedule generation                         | No                                          |
| Financial day-count calculation             | No                                          |
| Historical date lookup                      | No                                          |
| Local registry package import               | No                                          |
| Retrieve newly published reference data     | Yes, unless supplied through offline import |

Vimbai must remain functional without a connection to a central calendar service.

Unavailable or stale data must be reported explicitly.

### 50\. Authenticated updates and historical reproducibility

* Acquire authorised calendar reference data.

* Validate source, schema and redistribution rights.

* Reconcile calendar identities and revisions.

* Validate temporal coverage and transition rules.

* Build an immutable candidate registry snapshot.

* Verify integrity and compatibility.

* Activate through existing transactional storage infrastructure.

* Retain previous snapshots and recovery evidence.

A newly declared public holiday must not silently change the temporal evidence associated with an already committed financial transaction.

Future schedules may be recalculated under an authorised policy, but the original schedule revision must remain recoverable.

### 51\. Concurrency, scalability and resilience

The Calendar crate shall scale from offline mobile devices to multinational and government deployments.

| Requirement                  | Proposed architecture                      |
| ---------------------------- | ------------------------------------------ |
| Concurrent date calculations | Immutable calendar definitions             |
| Concurrent registry reads    | Snapshot-based readers                     |
| Calendar updates             | Atomic snapshot activation                 |
| Large schedules              | Lazy generation                            |
| Large historical datasets    | Indexed and paginated access               |
| Time-zone transitions        | Efficient indexed lookup                   |
| Business-day counting        | Indexed exceptions and reusable arithmetic |
| Repeated computations        | Bounded version-aware caching              |
| Low-memory devices           | Resource-aware loading                     |
| Large date ranges            | Checked arithmetic                         |
| Unbounded recurrence         | Bounded evaluation                         |
| Failed updates               | Recovery to verified previous snapshots    |
| Distributed deployment       | Existing synchronisation infrastructure    |

No arbitrary hardcoded limit shall exist on the number of calendars, holidays, schedules, fiscal periods, registry revisions or organisational overlays.

Mathematical limits, standard-defined constraints, representation bounds and configurable security budgets must still be enforced.

### 52\. Security requirements

| Threat                           | Required protection                         |
| -------------------------------- | ------------------------------------------- |
| Forged calendar definitions      | Authenticated reference packages            |
| Malicious time-zone updates      | Provenance and integrity verification       |
| Integer overflow                 | Checked arithmetic                          |
| Invalid temporal input           | Strict validation                           |
| Infinite recurrence expansion    | Bounded or lazy evaluation                  |
| Excessive resource consumption   | Configurable resource budgets               |
| Historical rule tampering        | Immutable versioned definitions             |
| Cross-organisation contamination | Namespace isolation                         |
| Clock manipulation               | Explicit clock observations and uncertainty |
| Unauthorised registry changes    | Existing access-control infrastructure      |
| Silent timestamp substitution    | Typed errors                                |
| Failed activation                | Transactional activation and recovery       |

Every crate-owned Rust module shall enforce safe Rust through the crate-level restriction:

```rust
#![forbid(unsafe_code)]
```

Calendar must reuse approved cryptographic and security infrastructure rather than introduce its own competing cryptographic algorithms.

### 53\. Error architecture

```text
CalendarError
├── UnknownCalendar
├── UnknownCalendarDefinition
├── UnknownCalendarVariant
├── UnknownTimeZone
├── UnknownTimeScale
├── UnknownHolidayCalendar
├── UnknownBusinessCalendar
├── UnknownFiscalCalendar
├── UnknownConvention
├── InvalidDate
├── InvalidYear
├── InvalidMonth
├── InvalidDay
├── InvalidLeapDay
├── InvalidTime
├── InvalidInstant
├── InvalidOffset
├── InvalidDuration
├── InvalidInterval
├── InvalidEra
├── InvalidRecurrence
├── InvalidSchedule
├── InvalidFiscalPeriod
├── InvalidHolidayDefinition
├── InvalidCalendarDefinition
├── AmbiguousDate
├── AmbiguousLocalTime
├── NonexistentLocalTime
├── HistoricalDateUnavailable
├── UnsupportedDateRange
├── UnsupportedPrecision
├── PrecisionLoss
├── ArithmeticOverflow
├── ArithmeticUnderflow
├── MissingReferencePeriod
├── MissingCalendarData
├── UnconfirmedCalendarData
├── StaleCalendarData
├── ConflictingDefinitions
├── ClockUnavailable
├── ClockUncertainty
├── SnapshotNotFound
├── UnsupportedSchema
├── IntegrityFailure
├── SignatureVerificationFailure
├── RegistryUpdateRejected
├── ResourceBudgetExceeded
└── CompatibilityFailure
```

Errors shall be typed, machine-readable and localisable.

No invalid date shall silently become the Unix epoch, the current date or an arbitrary default date.

### 54\. Migration of existing common functionality

The migration must preserve existing consumers while establishing one authoritative implementation.

```text
Existing consumers
        │
        ▼
vimbai_common::dates
vimbai_common::clock
        │
        ▼
Compatibility interfaces
        │
        ▼
vimbai_calendar
        │
        ▼
Canonical temporal implementation
```

The existing functions must remain available until consumers have been migrated or their compatibility contracts have been formally retired.

### 54.1 Migration sequence

| Phase | Required work                                        |
| ----- | ---------------------------------------------------- |
| M1    | Complete repository-wide temporal consumer discovery |
| M2    | Reconcile governance and existing design documents   |
| M3    | Establish canonical temporal primitives              |
| M4    | Establish acyclic Cargo dependency graph             |
| M5    | Migrate Gregorian date calculations                  |
| M6    | Introduce strict date validation                     |
| M7    | Introduce checked temporal arithmetic                |
| M8    | Replace authoritative floating-point timestamps      |
| M9    | Establish clock abstraction                          |
| M10   | Introduce compatibility interfaces                   |
| M11   | Implement calendar conversion infrastructure         |
| M12   | Implement additional calendar systems                |
| M13   | Establish time-zone infrastructure                   |
| M14   | Establish historical time-scale data                 |
| M15   | Implement holiday infrastructure                     |
| M16   | Implement business calendars                         |
| M17   | Implement financial day-count conventions            |
| M18   | Implement fiscal calendars                           |
| M19   | Implement recurrence infrastructure                  |
| M20   | Implement financial schedule generation              |
| M21   | Implement market calendars                           |
| M22   | Implement reporting windows                          |
| M23   | Integrate Accounting                                 |
| M24   | Integrate Assets                                     |
| M25   | Integrate Treasury                                   |
| M26   | Integrate Taxation                                   |
| M27   | Integrate Financial Instruments                      |
| M28   | Integrate Jurisdiction                               |
| M29   | Reconcile Ledger Core consumers                      |
| M30   | Reconcile persistence and wire representations       |
| M31   | Implement authenticated registry updates             |
| M32   | Remove superseded duplicate implementations          |
| M33   | Complete independent verification                    |

Migration must not silently reinterpret historical timestamps that were accepted under the existing permissive parsing rules.

### 55\. Integration with every Vimbai Book

| Book                       | Calendar-related capabilities                                  |
| -------------------------- | -------------------------------------------------------------- |
| Personal                   | Budgets, reminders, income cycles and financial reporting      |
| Household                  | Household expenses, bills and recurring obligations            |
| Community                  | Contributions, membership cycles and multinational schedules   |
| Sole Trader                | Invoices, due dates, financial periods and taxation            |
| Company                    | Fiscal years, payroll, depreciation and financial reporting    |
| Government                 | Public financial years, administrative calendars and reporting |
| Financial Institution      | Settlement, interest, maturity and market calendars            |
| International Organisation | Multiple jurisdictions and reporting calendars                 |
| Future books               | Reusable temporal contracts                                    |

Adding a new book must not require rewriting Calendar.

Basic calendar recognition and date handling shall remain available independently of monetisation.

### 56\. Testing and verification

### 56.1 Fundamental invariants

| Invariant             | Required guarantee                                   |
| --------------------- | ---------------------------------------------------- |
| Date validity         | Every accepted date exists in its specified calendar |
| Conversion            | Reversible where the underlying mapping permits      |
| Arithmetic            | No unchecked overflow                                |
| Instant precision     | No silent precision loss                             |
| Time-zone correctness | Versioned transition rules                           |
| Historical integrity  | Previous definitions remain reproducible             |
| Determinism           | Same inputs and versions produce identical results   |
| Schedule ordering     | Explicit ordering and collision handling             |
| Interval correctness  | No accidental boundary duplication                   |
| Fiscal correctness    | Period boundaries follow their definition            |
| Offline operation     | Local computation requires no network                |
| Isolation             | Private calendars cannot corrupt global definitions  |
| Security              | Untrusted definitions cannot execute arbitrary code  |

### 56.2 Required verification suites

| Suite                 | Required verification                                |
| --------------------- | ---------------------------------------------------- |
| Gregorian             | Leap years, month lengths and century boundaries     |
| Alternative calendars | Authoritative conversion fixtures                    |
| Historical calendars  | Reforms and missing dates                            |
| Exact instants        | Precision and range preservation                     |
| Arithmetic            | Overflow and negative intervals                      |
| Time zones            | Historical offsets and transitions                   |
| Daylight saving       | Ambiguous and nonexistent local times                |
| Time scales           | Leap-second conversion semantics                     |
| Clocks                | Backward wall-clock changes and unavailable readings |
| Holidays              | Substitution and exceptional dates                   |
| Business days         | Working-week variations and joint calendars          |
| Day counts            | Standard-specific financial reference cases          |
| Fiscal periods        | Arbitrary starts and week-based structures           |
| Recurrence            | Exceptions, termination and lazy generation          |
| Schedules             | Stub periods, month-end and date adjustment          |
| Market calendars      | Sessions and exceptional closures                    |
| Reporting             | Intraday and cross-boundary windows                  |
| Compatibility         | Existing temporal API behaviour                      |
| Concurrency           | Consistent concurrent snapshot readers               |
| Recovery              | Failed registry update recovery                      |
| Fuzz testing          | Malformed temporal input                             |
| Property testing      | Round-trip and arithmetic invariants                 |
| Integration           | Existing Vimbai consumers                            |

### 56.3 Regression cases identified from actual source

The following cases must receive explicit tests during migration.

| Input or condition         | Required target behaviour                            |
| -------------------------- | ---------------------------------------------------- |
| 2026-02-30                 | Reject                                               |
| 2024-02-29                 | Accept                                               |
| 2026-02-29                 | Reject                                               |
| 1900-02-29                 | Reject in Gregorian calendar                         |
| 2000-02-29                 | Accept in Gregorian calendar                         |
| NaN timestamp              | Reject                                               |
| Infinite timestamp         | Reject                                               |
| Malformed clock component  | Reject                                               |
| Malformed UTC offset       | Reject                                               |
| Extreme day-count addition | Checked result or error                              |
| Timestamp before 1970      | Preserve valid historical instant                    |
| Wall clock moves backwards | Report observation without false monotonic guarantee |
| Fractional timestamp       | Preserve supported precision                         |
| Ambiguous local date       | Explicit resolution requirement                      |

### 57\. Acceptance targets

| Metric                                     | Target |
| ------------------------------------------ | ------ |
| Approved IANA time-zone coverage           | 100%   |
| Approved baseline calendar-system coverage | 100%   |
| Approved holiday dataset coverage          | 100%   |
| Approved financial convention conformance  | 100%   |
| Historical revision preservation           | 100%   |
| Provenance for authoritative definitions   | 100%   |
| Invalid dates silently accepted            | 0      |
| Silent timestamp substitutions             | 0      |
| Silent precision losses                    | 0      |
| Unchecked temporal arithmetic              | 0      |
| Unauthorised registry overwrites           | 0      |
| Duplicate authoritative date engines       | 0      |
| Duplicate financial calculation engines    | 0      |
| Duplicate Ledger Core implementations      | 0      |
| Unsafe crate-owned Rust                    | 0      |
| Arbitrary hardcoded calendar-count limits  | 0      |

Coverage must be measured against approved and identified authoritative datasets.

Absolute completeness across every undocumented historical calendar or local holiday arrangement cannot be guaranteed.

### 58\. Individual file documentation standards

Every implementation file shall have an individual design contract reconciled with `AGENTS.md`.

| Section             | Required information               |
| ------------------- | ---------------------------------- |
| PURPOSE             | Reason for existence               |
| STATUS              | Readiness and implementation state |
| SCOPE               | Owned responsibilities             |
| NON_SCOPE           | Explicit exclusions                |
| PUBLIC_CONTRACTS    | Types and interfaces               |
| DEPENDENCIES        | Permitted dependencies             |
| INVARIANTS          | Mandatory correctness guarantees   |
| DATA_MODEL          | Canonical representation           |
| ALGORITHMS          | Computational semantics            |
| TEMPORAL_SEMANTICS  | Calendar and time interpretation   |
| PRECISION           | Exactness and conversion rules     |
| ERROR_SEMANTICS     | Failure behaviour                  |
| SECURITY            | Trust boundaries                   |
| CONCURRENCY         | Concurrent operation               |
| RESOURCE_MANAGEMENT | Computational budgets              |
| COMPATIBILITY       | Existing consumer requirements     |
| VERIFICATION        | Required test evidence             |
| ACCEPTANCE_CRITERIA | Completion requirements            |
| FREEZE_CRITERIA     | Conditions for interface stability |

Placeholder implementations, empty modules and fabricated calendar datasets shall not satisfy acceptance requirements.

### 59\. D4 design readiness checklist

### Calendar design acceptance

0/37

### 0%

Complete repository governance reconciliation

Complete temporal consumer audit

Canonical exact temporal primitives

Calendar identity contracts

Strict date validation

Checked arithmetic contracts

Calendar conversion contracts

Worldwide calendar-system architecture

Time-zone transition architecture

Time-scale and leap-second semantics

Clock abstraction and uncertainty

Worldwide holiday infrastructure

Business-day calendar composition

Financial day-count conventions

Fiscal calendar definitions

Recurrence contracts

Financial schedule generation

Market calendar definitions

Continuous reporting windows

Historical calendar preservation

Localisation and interoperability

Reference-data provenance

Dataset licensing verification

Authenticated registry updates

Offline operation and recovery

Jurisdiction integration

Currency and Units boundary reconciliation

Financial Instruments integration

Accounting integration

Taxation integration

Assets and Treasury integration

Ledger Core non-duplication

Legacy API migration

Acyclic dependency verification

Individual file specifications

Complete verification specifications

Independent D4 assessment

Future acceptance checklist. Checking an item here does not constitute independent repository verification.

### 60\. Expanded common foundation architecture

Following the six specialist foundations discussed so far, the proposed common architecture shall become:

```text
rust/crates/common/
│
├── Cargo.toml
│
├── currency/
│   ├── Cargo.toml
│   ├── CURRENCY-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── financial_instruments/
│   ├── Cargo.toml
│   ├── FINANCIAL-INSTRUMENTS.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── units/
│   ├── Cargo.toml
│   ├── UNITS-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── commodities/
│   ├── Cargo.toml
│   ├── COMMODITIES-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── jurisdiction/
│   ├── Cargo.toml
│   ├── JURISDICTION-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── calendar/
│   ├── Cargo.toml
│   ├── CALENDAR-DESIGN.md
│   ├── src/
│   ├── data/
│   ├── docs/
│   ├── tests/
│   └── benches/
│
├── src/
│   ├── clock.rs
│   ├── currencies.rs
│   ├── dates.rs
│   ├── document_money.rs
│   ├── fx.rs
│   ├── hash.rs
│   ├── ids.rs
│   ├── iso_currencies.rs
│   ├── ledger.rs
│   ├── lib.rs
│   ├── money.rs
│   ├── normal.rs
│   └── numbers.rs
│
└── tests/
```

The existing source files shall remain until their responsibilities have been formally migrated or retained.

### 61\. Overall Vimbai foundation architecture

Calendar

When did, does or will an economic event occur?

Jurisdiction

Where and within which authority's scope does it occur?

Currency

Which monetary denomination is involved?

Money

What exact monetary amount is represented?

Units

What quantity or measurement is represented?

Commodities

What physical resource or material is involved?

Financial Instruments

What contractual financial right or obligation exists?

Business domains

What economic activity occurred?

Accounting

How should the economic activity be recognised?

Ledger Core

How are authoritative financial recording invariants preserved?

### 62\. Repository verification and outstanding work

| Verification item                            | Status              |
| -------------------------------------------- | ------------------- |
| Actual repository accessed                   | Verified            |
| Current commit identified                    | Verified            |
| Common directory inspected                   | Verified            |
| Calendar directory existence                 | Not present         |
| Existing dates.rs                            | Fully inspected     |
| Existing clock.rs                            | Fully inspected     |
| Existing common Cargo.toml                   | Fully inspected     |
| Existing common lib.rs                       | Fully inspected     |
| Ledger Core public interface                 | Fully inspected     |
| Accounting periods implementation            | Partially inspected |
| Accounting depreciation implementation       | Partially inspected |
| Accounting accruals implementation           | Partially inspected |
| Jurisdiction design                          | Partially inspected |
| Repository governance                        | Partially inspected |
| Complete temporal consumer audit             | Outstanding         |
| Complete workspace dependency reconciliation | Outstanding         |
| Authoritative calendar datasets              | Not yet acquired    |
| Individual file design contracts             | Outstanding         |
| D4 certification                             | Not achieved        |
| Repository modifications                     | None                |

The proposed package name, expanded directory hierarchy, exact temporal representations, interval conventions, registry architecture and migration sequence are architectural decisions introduced by this design.

They are not claims that these implementations already exist.

### 63\. Ultimate objective

The `vimbai_calendar` crate shall become Vimbai's universal temporal foundation, capable of supporting:

* Every reliably documented calendar system.

* Worldwide time zones and public holidays.

* Historical, present and future temporal definitions.

* Arbitrary organisational financial years.

* International financial day-count conventions.

* Complex financial instrument schedules.

* Cross-border business and settlement calendars.

* Continuous accounting and intraday reporting.

* Offline, sovereign and independently hosted deployments.

* Deterministic and historically reproducible calculations.

Calendar shall own temporal computation throughout Vimbai, while Accounting owns financial recognition, Ledger Core owns financial recording invariants, and the remaining crates retain their respective institutional responsibilities.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/calendar/CALENDAR-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/calendar/CALENDAR-DESIGN.md#L2770). The pinned Common owner narrative preserves the quoted ownership boundary. Archived file-level coverage counts are planned scope, not a declaration that each target is reconciled or runtime-tested; held paths stay open.

Reconciliation rule: Nominal civil date arithmetic and effective adjusted result are distinct; clamp is explicit and the selected convention is retained. See [D140-A](CALENDAR-ACCEPTANCE-140.md#d140-a) (proposed NotRun).

File-specific proposed acceptance (NotRun): D140-A: fixture 2024-01-31 stepped one month returns 2024-02-29 for Clamp and InvalidDay for Reject; the half-open interval excludes the end date.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

### Rev140: Calendar arithmetic, versions and activation

[Acceptance and implementation gates](CALENDAR-ACCEPTANCE-140.md): the remaining 468 mapped Rust targets have colocated contracts. These specifications preserve existing Common implementations; runtime acceptance is NotRun.

---

## Reconciled requirements

This design has a second half: [RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md). Read both before implementing. This file governs scope, file paths and module layout; the second half adds requirements, interfaces and acceptance cases. A binding ADR outranks both. Where the two halves disagree and no ADR settles it, record the conflict and stop.


---

## How the two halves fit together

Compared on 2026-12-26. This section settles where this design and [RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md) differ. Read it
first: where it speaks, it governs both. The rules shared by all sixteen specialists are in
[COMMON-DESIGN.md](../COMMON-DESIGN.md), under "Rules for the sixteen specialists".

### Where each requirement goes

This design's file layout stands. The other half names some files that are not in it. Each such requirement (FC) goes to the files on the
right, under `src/`, and is not a file to create. The first file listed holds the function; the others hold the types and checks it uses.

| Requirement | Named in the other half as | Belongs to |
| --- | --- | --- |
| FC-179 | `business/adjustment.rs` | `conventions/business_day/` |
| FC-180 | `business/editions.rs` | `business_days/business_calendar_definition.rs`, `business_days/business_calendar.rs` |
| FC-184 | `compatibility/legacy.rs` | `compatibility/legacy_dates.rs`, `compatibility/legacy_timestamp.rs`, `compatibility/legacy_epoch_seconds.rs` |
| FC-186 | `day_count/conventions.rs` | `conventions/day_count/` |
| FC-188 | `intervals/boundaries.rs` | `intervals/bound.rs`, `intervals/containment.rs`, `boundaries/` |
| FC-192 | `temporal/zones.rs` | `timezones/local_resolution.rs`, `timezones/ambiguous_time.rs`, `timezones/nonexistent_time.rs`, `timezones/timezone_version.rs` |

### Decisions

| Question | Decision |
| --- | --- |
| Direction of dependency | Section 4.3 lets Common depend on this crate during migration. ADR-019 forbids that. This crate depends on Common, and `dates.rs` and `clock.rs` stay in Common until their users have moved |
| Dates, instants, durations and clocks | Common owns the basic types. `primitives/`, `civil/date.rs` and `clock/` use them and add calendar meaning. Only Common reads the system clock, through `temporal/clocks/system.rs` |
| Local times that happen twice or never | The caller says how to resolve them. There is no default |
| Old dates that are not valid | They are reported and kept as written. `dates.rs` accepts them today, and nothing may quietly repair them |

### One definition each

These pairs share a name and would define the same thing twice. The file on the left defines it. The one on the right uses it and adds only
what its own folder needs.

| Defines | Uses |
| --- | --- |
| `primitives/duration.rs` | `arithmetic/duration.rs` |
| `holidays/exceptional_closure.rs` | `market_calendars/exceptional_closure.rs` |
| `recurrence/frequency.rs` | `schedules/frequency.rs` |
| `recurrence/anchor.rs` | `schedules/anchor.rs` |
| `clock/clock_quality.rs` | `diagnostics/clock_quality.rs` |

### As built, 2026-12-27

The crate `vimbai_calendar` exists with its first part: `civil/` (months, weekdays, ISO weeks), `arithmetic/` (months, with a choice for the
end of the month) and `fiscal/` (financial years). The second part is `holidays/`, `business_days/` and `conventions/business_day/`. Every page in
these folders says what was built and where it is tested.

- The first user is a Book's financial year: `/accounting/financial-year`, closing the year, the balance sheet, and the app.
- A Book's year may start on any day of a month. Its months are then closed from that day to the day before it, such as `2026-07-15/2026-08-14`.
- Years of whole weeks, such as 4-4-5, are worked out here, but a Book cannot choose one yet.
- The second user is a Book's working days and holidays: `/accounting/working-days`, a page in the app, and the due date of an invoice.
- A business writes down its own holidays. No official list is built in, and none is chosen.
- The third part is `conventions/day_count/`, `conventions/roll/`, `recurrence/`, `schedules/` and `intervals/`. Its users are entries that come back by
  themselves (`/accounting/repeating-entries`), interest between two days (`/calc/interest-between-dates`), household bills, subscriptions and loans.
- The fourth part is `timezones/`, `systems/` and `localisation/month_names.rs`. Its users are the clock of a Book (`/accounting/time-zone`), by which its day
  starts and its month is closed, a day in other calendars (`/accounting/calendars/day`), and holidays that follow another calendar.
- Of the calendars in section 5, ten are built. The Chinese, Korean, Vietnamese, Vikram Samvat, Bengali, Nepali, Tibetan, Burmese, Bahá’í, Armenian and
  Revised Julian calendars are not, and neither are historical, indigenous and custom ones. Most of them need published tables, and no source is chosen.
- Every page of this crate now says what was built, where it is tested, or why it was not.
- Half days and the hours a business is open are not kept yet.
- Nothing here says how long a law lets a long year be.

### Still open

- The holiday sources and their licences are not chosen. The time zones are those of IANA, which are in the public domain.

No test named in this design has been run.
