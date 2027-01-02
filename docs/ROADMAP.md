# Vimbai roadmap

The one plan for building Vimbai, from today to the complete design. Every developer and every AI agent follows it. `AGENTS.md`,
section 11, makes that binding: work goes in phase order, and a later phase does not start because it is convenient.

This file has two parts.

- **Part two, phases P15 to P33, is the current plan.** It comes first because it is what to work on now.
- **Part one, phases P0 to P14, is the first plan.** It put the structure in place, and its record is kept unchanged below. Its rules in
  section 2 and its definition of done in section 4 still apply.

Nothing here has a date. A phase ends when its proof is committed, not when a day arrives.

---

# Part two: from here to the complete Vimbai

## A. Where Vimbai stands

Counted on 2026-12-27.

| What was counted | Figure |
| --- | --- |
| Design pages that describe a Rust file | 86,910 |
| Those pages with the Rust file beside them | 1,345 |
| Pages with an "As built" section | 452 |

Many small pages describe one job and are built as one file, so these figures are not a percentage of the work. The engine runs and its tests
pass, but **Vimbai is not ready for real customers**. A phase marked done in part one means its structure was put in place. It does not mean that
every design in that area is built.

## B. How to use this plan

1. Read `AGENTS.md`, then this page, then the design of the part you will build.
2. Take the first part in section F that is not finished and that nobody has claimed. Do not skip ahead.
3. Claim it as section 8 of `AGENTS.md` says, with a draft pull request. One part has one owner.
4. Build it with the steps in section C. Stop at its end and prove it with section D.
5. Change its state in section G in the same commit as the work.

**Which document wins when two disagree**

1. An accepted decision in `docs/decisions/`.
2. `AGENTS.md`.
3. This roadmap, for the order of the work.
4. The part's master design, the file ending in `-DESIGN.md` in its folder. Its last section, "How the two halves fit together", settles
   differences with `RECONCILED-REQUIREMENTS.md`.
5. The page of a single file, `name.rs.md`.

A design decides what a part does and where its files go. This page decides only when. If a design cannot be followed, write down why in
`docs/architecture/design-readiness-register.md` and ask the owner. Do not choose a business rule yourself.

## C. The steps for every part

1. **Read** the master design, its second half, the pages of its files, and the code that already does part of the job.
2. **Settle** what is open: missing rules, two owners for one job, and the matching OVL findings in
   `docs/architecture/MASTER-ARCHITECTURAL-RECONCILIATION.md`. Questions about business rules go to the owner.
3. **Plan the files.** Several pages that describe one job become one program file. Every rule on every page is kept, and each page says
   where its rule was built. Never create a file only because a page exists.
4. **Build the inside first:** types, then rules, then errors, then storage, then the addresses and the screen.
5. **Test with figures worked out separately** from the code, including wrong, missing, very large and unreadable input.
6. **Connect it to its users,** through the engine, the contract, the gateway and the app where the design asks for them. Work offline too, where it does.
7. **Write the page with the code.** Add "As built" with the date, and name the test that proves each rule.
8. **Check and save:** `./scripts/preflight.sh`, then commit and push to a branch. Never push to `main`.

Work in small pieces. Each saved piece must leave the engine working.

## D. When a part is finished

All of these must be true. Sections 68 and 69 of `AGENTS.md` have the full list.

- [ ] Every rule in its designs is built, or is listed as open with a reason.
- [ ] Every rule that is built has a test that fails without it, and the page names that test.
- [ ] No amount, rate or quantity uses `f32` or `f64`. Every digit is kept and shown.
- [ ] A missing or unreadable figure is refused or shown as missing. It never becomes zero and is never made up.
- [ ] No account number, currency, tax rate, country rule or limit is written into the code. It is data that can be changed.
- [ ] One business cannot see or change another business's data, and a test proves it.
- [ ] Something real uses it, from the screen or address through to the store and back.
- [ ] Old records still open and old addresses still answer, or a tested move is provided.
- [ ] There is one home for each job. An older copy is moved into it and nothing is lost.
- [ ] `./scripts/preflight.sh` passes, and the state in section G is right.

A part whose only missing piece is a user from a later phase is marked **built, waiting for its user**. It is finished when that user is connected.

## E. The order and why

```
P15 correct what runs today
 └─ P16 first nine specialists
     └─ P17 ledger-core ─ P18 database ─ P19 ledger-services
         └─ P20 sign-in, permissions, offline
             └─ P21 accounting, tenancy, books
                 └─ P22 shared services
                     └─ P23 everyday business
                         └─ P24 GATE: first release
                             └─ P25 other seven specialists
                                 └─ P26 finance, groups and advice
                                     └─ P27 industries
                                         └─ P28 people, insurance, public bodies
                                             └─ P29 intelligence and subscriptions
                                                 └─ P30 programs complete
                                                     └─ P31 app complete
                                                         └─ P32 regulation, operations
                                                             └─ P33 GATE: full release
```

- **Not all sixteen specialists come first.** The nine that accounting needs do. The other seven are built just before the parts that use them,
  because a specialist is only proven when something real uses it.
- **Contracts is in the first nine** because Economic Events needs it (`COMMON-DESIGN.md`, section 32).
- **A domain never uses another domain directly** (rule R5). The order among domains is therefore about usefulness, not about what compiles.
- **Programs and app are not left to the end.** Each part is connected as it is built. P30 and P31 finish what their own designs still ask for.
- **P24 may be released before the rest is built.** Whether to release there is the owner's choice. The work after it does not change.

Paths below start at `rust/crates/` unless they start with another folder of the repository. "Runs" means code exists and still has to be
brought up to its design. "New" means there is no crate yet.

## F. The phases

### P15. Correct what runs today

Finish step 6 of `common`, and put right the faults already known.

| Order | Work |
| --- | --- |
| 1 | Budget comparison screen: use the real figures from the ledger, judge income the other way round from costs, and show a missing percentage as missing |
| 2 | Move the remaining files that use `f64` to exact decimals. About 50 files hold it; some only for things that are not amounts, and those say so |
| 3 | Remove figures made up inside the ledger reports, such as an interest cost of 5% |
| 4 | Sign-in codes: send them by the method chosen, and keep them out of the audit record |
| 5 | GraphQL: answer from the Book, not from sample rows |
| 6 | An unreadable amount in the app is shown as unreadable, not as zero |
| 7 | Move every user of the old names in `common`, then close step 6 |

**Proof:** no float in a calculation of an amount, held by a check in `rust/xtask`; each fault above has a test that failed before the fix.

### P16. The first nine specialists

One at a time, in this order. Each is new and gets its own crate, as ADR-019 decides.

| Order | Part | Needs | First real user that proves it |
| --- | --- | --- | --- |
| 1 | `common/currency` | common | An invoice in a currency without cents and one with three decimals |
| 2 | `common/units` | common | A stock quantity in one unit, sold in another |
| 3 | `common/calendar` | common | A financial year that does not start in January |
| 4 | `common/jurisdiction` | common | The rules that apply to a Book on a given day |
| 5 | `common/classification` | common | The groups of a Book's chart of accounts |
| 6 | `common/internationalisation` | common | The app in a second language, every digit of an amount shown |
| 7 | `common/standards` | common, Jurisdiction | The accounting standard and edition named on a report |
| 8 | `common/contracts` | Calendar, Currency, Jurisdiction, Units | The terms of a sale over several months |
| 9 | `common/economic_events` | Classification, Contracts, Currency, Units | A sale recorded as an event before it is posted |

**Proof:** each user in the last column works with a test. Rule R10 holds: none of them imports a layer above it.

### P17. The ledger

`kernel/ledger-core`, runs. The only part that may post. Build its files in the waves of section 88.58 of its
`RECONCILED-REQUIREMENTS.md`, as its master design decides.

Include: balances kept up to date so a large Book stays fast, and hashes made earlier that still verify.

**Proof:** the suites `tests/financial-integrity` and `tests/scale`, extended; an unbalanced, changed or repeated entry is refused.

### P18. The database

`adapters/database`, runs. Postgres for a server and SQLite on a device, with one set of rules (ADR-007, ADR-011).

Include: reading more than a fixed number of records, a label for people that is not the label for ledger accounts, repair of an interrupted
move or restore, the work package `docs/architecture/verified-store-cutover.md`, and `apps/store-move`.

**Proof:** one conformance suite, grown into `tests/conformance`, passes on both stores, and a full copy is taken, restored and compared.

### P19. Ledger services

`kernel/ledger-services`, runs. Reading, checking and reporting on what the ledger holds. It never posts.

Include ADR-015: a ledger account is found, or created when a posting needs it, and a control account is never invented
(`docs/architecture/posting-account-resolution.md`).

Also give the ledger kernel's contract modules their doors. The design in `kernel/ledger-core` is being built ahead of the layers that call
it (RECONCILED-REQUIREMENTS section 88.58), so the repository rule that counts modules nothing can call sets the kernel apart for now
(`rust/xtask/tests/repository_rules.rs`, `maths_with_no_door_is_written_down_rather_than_forgotten`). When P18 and P19 route them,
take that exception out.

Samuel decided on 2027-01-02 that P19 routes what it owns (the ledger's reads and checks) and hands the rest on: the offline,
security, storage, replica and recovery contracts of the ledger core and the ledger services keep the exception until the step that
builds their feature routes them (P20 for offline, sign-in and security; P21 for accounting and Books), and each of those steps takes
its modules out of the exception as it routes them.

**Proof:** trial balance, profit and loss and balance sheet agree with the entries for any two dates.

### P20. Sign-in, permissions, security and offline work

| Order | Part | Today |
| --- | --- | --- |
| 1 | `platform/identity` | Runs |
| 2 | `domains/identity` | Runs |
| 3 | `platform/offline-sync`, with `docs/architecture/book-sync-at-scale.md` | Runs |
| 4 | `platform/access-control/rbac` | Runs |
| 5 | `platform/access-control/abac` | Runs |
| 6 | `platform/access-control`, the contract that joins the two | Runs: its acceptance cases pass against the security evaluator (2027-01-02) |
| 7 | `domains/security` | Runs |

**Proof:** a person without permission is refused at every address, a stolen or old session is refused, and a device that was offline sends its work once.

**Progress, 2027-01-02:** all three proofs pass: `rust/apps/api-server/tests/every_address_refuses_a_stranger.rs`, `rust/crates/adapters/gateway/tests/sessions.rs` and `rust/apps/api-server/tests/offline_work_is_sent_once.rs`. The contract that joins the two permission models runs its acceptance cases in `rust/crates/domains/security/tests/access_control_contract.rs`. The sync push routes five of the kernel's twelve offline contracts, and `rust/xtask/tests/repository_rules.rs` holds those five to the dead-module rule again. The other seven, with the kernel's security and distributed contracts, stay exempt.

### P21. Accounting, businesses and Books

| Order | Part | Today |
| --- | --- | --- |
| 1 | `domains/accounting` | Runs |
| 2 | `platform/tenancy` | Runs |
| 3 | `platform/books` | New. It takes over Book work done elsewhere today |

`domains/accounting` has four more designs inside its folder, built with it: `domains/accounting/docs/universal_domains`,
`domains/accounting/docs/distributed_accounting`, `domains/accounting/docs/product_accounting` and
`domains/accounting/docs/project_accounting`. The last two need goods and projects, so they stay "built, waiting for its user" until P23 and P27.
`platform/books` has one, for very small businesses: `platform/books/docs/profiles/hustle`.

Work packages: `docs/architecture/book-policy-gate.md`, `docs/architecture/book-access-and-navigation.md`,
`docs/architecture/period-reopening.md` and `docs/domains/accounting-policy-evidence.md`. Also the lines of part one's status table that are still
open for P12.

**Proof:** one Book is opened, trades, closes a month and is reported on, end to end, and every report agrees with the ledger.

### P22. Shared services

In this order: `platform/runtime` (new), `platform/reference-data` (new), `platform/capabilities` (new), `platform/cache`, `platform/webhooks`,
`platform/events`, `platform/documents`, `platform/notifications`, `platform/alerts`, `platform/integrations`, `platform/admin`. The last eight run
today.

Work package: `docs/domains/business-document-evidence.md`. ADR-006 still defers the developer platform, so `platform/integrations` covers only
what Vimbai itself uses.

**Proof:** currency, tax and calendar data can be updated without a new program, and a message is delivered once even after a crash.

### P23. Everyday business

What almost every business uses. Finish the calculators first, then the parts that use them.

| Order | Group | Parts |
| --- | --- | --- |
| 1 | Calculators | `calculations/reporting`, `calculations/tax`, `calculations/tax_reporting`, `calculations/performance_measures`, `calculations/assurance`, `calculations/variance`, `calculations/budgeting`, `calculations/equity_payroll` |
| 2 | What is sold and agreed | `domains/catalogue` (new), `domains/contracts` (new) |
| 3 | Selling | `domains/sales` (new), `domains/invoicing`, `domains/receivables` |
| 4 | Buying | `domains/procurement` (new), `domains/purchases` (new), `domains/payables` |
| 5 | Stock | `domains/inventory` (new) |
| 6 | Money in the bank | `domains/banking`, `domains/payments` |
| 7 | Tax | `domains/taxation` |
| 8 | Pay | `domains/payroll` |
| 9 | What the business owns and owes | `domains/assets`, `domains/liabilities` (new) |
| 10 | Planning | `domains/budgeting`, `domains/departmental` (new) |
| 11 | Control | `domains/workflow`, `domains/automation`, `domains/audit`, `domains/compliance` |
| 12 | Reports and data | `domains/reporting`, `domains/data` |

Work packages: `docs/domains/financial-report-completeness.md`, `docs/domains/statement-import-and-replay.md`,
`docs/domains/jurisdiction-tax-rule-versions.md` and `docs/domains/foreign-currency-settlement.md`.

`domains/payments` stays a record of payments and till support. Vimbai does not hold or move customers' money (ADR-005).

**Proof:** a test business buys, sells, pays staff and tax, and closes a year in the app, online and offline.

### P24. Gate: first release

Nothing new is built here. Everything built so far is proven together. **All of these must be true before a real business uses Vimbai:**

- [ ] P15 to P23 are finished, and no known fault can give a wrong figure or show one business's data to another.
- [ ] A server is set up from the files in `infrastructure/`, used, updated and rolled back.
- [ ] A backup is made and restored on another machine, and the Books are identical (`docs/architecture/portable-book-recovery.md`).
- [ ] The Android app is signed with a release key (`docs/architecture/android-pilot-release.md`).
- [ ] The hosted release can be built again and gives the same program (`docs/architecture/hosted-and-self-hosted-release.md`).
- [ ] The system stays quick and correct with many businesses working at once.
- [ ] An accountant from outside has checked the figures, and a security expert from outside has checked the system.
- [ ] Tax rules for each country offered are approved by someone qualified there.
- [ ] Terms, privacy policy and a way to get help are ready.
- [ ] A few businesses have used it with test data, and what they found is fixed.
- [ ] The owner approves the release.

### P25. The other seven specialists

All are new. Each is finished when its user in P26, P27 or P28 is connected.

| Order | Part | Needs | First user |
| --- | --- | --- | --- |
| 1 | `common/statistics` | common | Forecasts and audit samples |
| 2 | `common/financial_math` | common, Calendar | Loans and the value of money over time |
| 3 | `common/financial_instruments` | Contracts, Currency, Classification | Treasury |
| 4 | `common/market_data` | Currency, Units, Financial Instruments, Calendar | Treasury and Investment |
| 5 | `common/valuation` | Financial Mathematics, Statistics, Market Data, Financial Instruments | Investment |
| 6 | `common/commodities` | Units, Classification | Trade and farming |
| 7 | `common/actuarial` | Statistics, Financial Mathematics, Calendar | Insurance and pensions |

### P26. Finance, groups and advice

| Order | Group | Parts |
| --- | --- | --- |
| 1 | Calculators | `calculations/market_risk`, `calculations/capital_valuation`, `calculations/treasury_fx`, `calculations/group_accounting`, `calculations/ifrs`, `calculations/ratios_statements`, `calculations/cost_accounting`, `calculations/advisory` |
| 2 | The master of all calculators | `calculations`, closed against its own register |
| 3 | Money and cost | `domains/finance`, `domains/treasury`, `domains/costing` |
| 4 | Who owns the business | `domains/ownership` (new), `domains/equity`, `domains/partnerships` |
| 5 | Investing and risk | `domains/investment` (new), `domains/risk` (new) |
| 6 | Understanding the business | `domains/analytics` |
| 7 | Use cases that join the parts | `application` |

Work package: `docs/domains/cross-book-consolidation.md`.

**Proof:** the accounts of a group of companies in two currencies are put together from their own Books, and every figure can be traced to an entry.

### P27. Industries

`domains/projects`, `domains/manufacturing`, `domains/maintenance`, `domains/trade`, `domains/logistics`, `domains/transport`,
`domains/environmental` (all new), and `domains/multimodal`, which runs. In this order.

**Proof:** for each, one real job of that industry goes from start to the accounts.

### P28. People, insurance and public bodies

`domains/human_resources` (new), `domains/pensions` (new), `domains/insurance` (new), `domains/npo` (runs), `domains/public_finance` (new). In this
order. Work package: `docs/domains/government-budget-control-pilot.md`.

**Proof:** for each, a case from the design is checked by someone who works in that field.

### P29. Intelligence and subscriptions

| Order | Part | Today |
| --- | --- | --- |
| 1 | `platform/intelligence` | New. It advises. It never posts, and it shows where each answer came from |
| 2 | `platform/monetization` | New. Charging for Vimbai itself, kept outside customers' Books |

Work packages: `docs/architecture/commercial-subscriptions.md` and `docs/architecture/referral-awards.md`. If the owner wants to charge
from the first release, `platform/monetization` moves before P24 by a written change to this page.

### P30. Programs complete

| Order | Part |
| --- | --- |
| 1 | `adapters/wire`, `adapters/gateway`, `gateway/go` |
| 2 | `application/automation-hands`, `rust/apps/worker` |
| 3 | `rust/apps/api-server`, `contracts`, `catalog` |
| 4 | `rust/apps/local-runtime`, `rust/apps/sync-server`, `rust/apps/store-move` |

**Proof:** every address has a contract and a test, amounts travel as text from end to end, and a program stopped at any moment starts again without
losing or repeating work.

### P31. App complete

`apps/flutter`, for every part above: Android, iOS, web, Windows, macOS and Linux, each to its own design in that folder. Work package:
`docs/architecture/windows-offline-release.md`.

**Proof:** every job a person does in Vimbai can be done from the app, by someone using a screen reader, on a small phone, without a connection where the
design says so.

### P32. Regulation and operations

| Order | Part |
| --- | --- |
| 1 | `regulatory`, in the order of its own `regulatory/REGULATORY-ROADMAP.md`, and `legal-and-policies` |
| 2 | `infrastructure`: servers, monitoring and alarms, and Neo4j no longer started |
| 3 | `.github`, `scripts`, `rust/xtask` |
| 4 | `rust/tests`: `tests/financial-integrity`, `tests/scale`, `tests/support`, `tests/conformance` and the other suites its design adds |

A completed page here never means that a regulator has approved Vimbai.

### P33. Gate: full release

- [ ] Every part in this plan meets section D, and every design page says where it was built or why it is not needed.
- [ ] No OVL finding and no item in the readiness register is open without the owner's written answer.
- [ ] Every check in P24 is done again on the complete system.
- [ ] The owner approves the release.

**Not in this plan:** Vimbai Pay (ADR-005), and the developer platform with `docs/architecture/partner-event-delivery.md` (ADR-006). Each needs a new
decision by the owner first.

## G. State

Change this table in the commit that does the work. Use only these words: not started, in progress, built and waiting for its user, done.

| Phase | Work | State | Evidence |
| --- | --- | --- | --- |
| P15 | Correct what runs today | done | Step 1, the budget comparison, step 2, exact decimals everywhere, step 3, no made-up figures in the ledger reports, step 4, sign-in codes, step 5, GraphQL from the Book, step 6, unreadable amounts in the app, and step 7, the old names in `common`, are done. New identifiers use the random numbers of the operating system, as the owner approved on 2026-12-27; `cargo run -p xtask -- safety` keeps binary fractions out. Steps 1 to 6 of `rust/crates/common` are done; see "Build order" in `rust/crates/common/COMMON-DESIGN.md`. |
| P16 | First nine specialists | done | Steps 1, Currency, and 2, Units, are done; what was left out and why is at the end of [CURRENCY-DESIGN.md](../rust/crates/common/currency/CURRENCY-DESIGN.md) and [UNITS-DESIGN.md](../rust/crates/common/units/UNITS-DESIGN.md). Units came with a small stock register, `/inventory`, as its first user; the rest of Inventory stays in P23. Step 3, Calendar, is done: weeks, months and financial years that start on any day, working days and holidays are done, and so are counting days for interest, repetition and schedules. First users are the closing of the year, the due date of an invoice, entries that come back by themselves such as the rent, and an interest calculator. Time zones and ten other calendars are done too: a Book's day and month end by the clock of its own place, and a holiday can follow another calendar. What was left out and why is in [CALENDAR-DESIGN.md](../rust/crates/common/calendar/CALENDAR-DESIGN.md). Step 4, Jurisdiction, is done: places, their names and codes over time, what holds what, authorities, claims and which apply on a day are built, and a Book says the places it is in and reads its taxes in force there (`/accounting/jurisdiction`, the page "Countries you are in"). Step 5, Classification, is done: schemes, editions, categories, their hierarchy, assignments, roll-ups and mappings are built, and a Book groups its own chart of accounts and reads each group's totals on a day (`/accounting/account-groups`, the page "Groups of accounts"). Step 6, Internationalisation, is built: languages are data, the app is in French, Portuguese and Spanish with a page to choose ("Language"), and an amount is written with every digit as the chosen language writes it, the same in the app as in the engine. The words inside each page are still English and move one page at a time. Step 7, Standards, is built: standards are held by reference with their editions, and a Book's balance sheet and income statement name the standard and edition they are prepared under (`/accounting/reporting-standard`, the page "The standard you report under"). Step 8, Contracts, is built: parties, the price, instalments, conditions, obligations, what was performed and revisions over time, and a Book writes down a sale paid in instalments and reads what falls due when, as the terms were known on any day (`/accounting/sale-terms`, the page "Sales paid over time"). Step 9, Economic events, is built: what happened is written down with its own identity in each Book, the day it happened and the day it became known, money and goods as separate legs, and corrections as new events, and a sale is recorded as an order, deliveries, acceptances and money received before anything is posted (`/accounting/economic-events`, the page "What happened, before it is posted"). What was left out of each and why is at the end of [JURISDICTION-DESIGN.md](../rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md) [CLASSIFICATION-DESIGN.md](../rust/crates/common/classification/CLASSIFICATION-DESIGN.md) [INTERNATIONALISATION-DESIGN.md](../rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md) [STANDARDS-DESIGN.md](../rust/crates/common/standards/STANDARDS-DESIGN.md) [CONTRACTS-DESIGN.md](../rust/crates/common/contracts/CONTRACTS-DESIGN.md) and [ECONOMIC-EVENTS-DESIGN.md](../rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md) |
| P17 | Ledger core | built and waiting for its user | The owner settled its three questions on 2027-01-01: six decimal places, whole reversals only, and format 1 of the commitment bytes for new entries. The first package is built: one door to posting that checks scope, repeats, double entry within six places and whole reversals, and gives a format 1 commitment linked to the entry before it in its Book; an unbalanced, changed or repeated entry is refused or caught (`rust/tests/financial-integrity/tests/posting_door.rs`, `rust/tests/scale/tests/long_chain.rs`). Accounting's new journal entries are stamped under format 1, which commits their Book, and a history that moves to it part-way verifies as one; three golden vectors worked out independently are reproduced exactly. Balances can be kept up to date: a snapshot of every account at a point in the history is moved forward by only the entries after it and checked against them (`balance_integrity`, tested over twenty thousand entries); keeping the snapshots is the database's part, P18. Checkpoints are checked: a history with its last entries removed, a rebuilt one, another Book's checkpoint or a signature over other bytes is caught, and a checkpoint the rebuilder made is never trusted (`rust/crates/kernel/ledger-core/src/integrity/checkpoints/tests.rs`); taking and signing them is still to come. Every entry Accounting writes goes through the ledger's door for stored entries, which checks its Book, its balance and that a reversal is the whole mirror of the entry it takes back, before it is stamped; repeats are still caught by Accounting's own receipts, and line identities wait for Accounting to store them. The owner chose on 2027-01-01 to finish the whole master design before P18: all 617 files are built in the waves of section 88.58, with 535 tests, and every invariant LC-001 to LC-050 is held or held in part (`rust/crates/kernel/ledger-core/docs/specifications/invariants/INVARIANT-CATALOGUE.md`). What waits for P18 and P19 is routing the database and Accounting through the commitment plan; see [LEDGER-DESIGN.md](../rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) |
| P18 | Database | built | Reading more than a fixed number of records and a label for people are built (2027-01-01): `rust/crates/adapters/database/tests/every_store_keeps_the_same_rules.rs` reads every record past the first page on memory, file, SQLite and Postgres, and `people_written_under_the_old_shared_label_are_moved_to_their_own` moves people on both databases. The move is built: it is taken up again after it stops, only against the same source, and its receipt compares every kind by count and digest, every record and each Book's trial balance before it lets the destination serve (`rust/apps/store-move/tests/verified.rs`, on SQLite and PostgreSQL). The proof holds: the conformance suite in `rust/crates/adapters/database/tests/conformance` passes on SQLite and PostgreSQL, and a full copy of three records of every kind with its edges is taken, written out, restored and compared between memory, file, SQLite and PostgreSQL in each direction (`a_full_copy_is_taken_restored_and_compared`, `..._between_sqlite_and_postgres`). Attachment files and a rehearsal on a real deployment are for the operator |
| P19 | Ledger services | built | The proof holds (2027-01-01): for 44 pairs of dates over three seeded years of trading, the trial balance, profit and loss and balance sheet agree with the entries and with each other (`rust/tests/financial-integrity/tests/statements_agree.rs`). Accounting's profit and loss now comes from `kernel/ledger-services`, and shows an account whose period ran against its usual side rather than leaving it out. A posting now finds its account or opens an ordinary one marked provisional, and a missing control, money or owners' account is refused naming the setting (ADR-015, `rust/tests/financial-integrity/tests/account_resolution.rs`, on SQLite and PostgreSQL). The owner chose on 2027-01-01 to build the whole ledger services design in this step, as for the ledger core: every one of its 704 source pages, 14 benches and 11 examples is built, each page ending with an "As built" note (`rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md`). Seven routes open it to a Book (`/accounting/ledger/checks`, `/diagnostics`, `/query`, `/accounts/{account}/statement`, `/as-known`, `/reconcile`, `/entries/{entry}/trace`; `rust/apps/api-server/tests/ledger_checks_http.rs`); a Book with a protected journal is refused them until they go through its protected reads. Most of the ledger core's and the services' modules are still reached by no route; by the owner's decision of 2027-01-02 they are handed to the steps whose features call them, and keep their place outside the dead-module ratio in `rust/xtask/tests/repository_rules.rs` until then | Code runs |
| P20 | Sign-in, permissions, security, offline | built | The proof holds (2027-01-02). A signed-up person who is not a member of a Book is refused at every one of the 1,312 published addresses that hold its records (`rust/apps/api-server/tests/every_address_refuses_a_stranger.rs`), and a viewer or auditor is refused every change while still reading and asking questions by POST. An ended session, a token from before a password change and a switched-off account are refused by the gateway of the on-device runtime and the sync server, which let all three through before (`rust/crates/adapters/gateway/tests/sessions.rs`). A device's offline work reaches its Book once after a lost answer, a resend with new work, eight sync cycles at the same moment and an id reused by another device, which is named as a conflict (`rust/apps/api-server/tests/offline_work_is_sent_once.rs`). The contract joining roles and attribute rules runs its acceptance cases against the security evaluator (`rust/crates/domains/security/tests/access_control_contract.rs`). The sync push routes five of the ledger core's offline contracts; its other offline contracts and its security and distributed contracts are reached by no P20 feature and, by the owner's decision of 2027-01-02, pass to the steps that call them. Still open: two API processes sharing one PostgreSQL store can number two different sync entries alike | Code runs |
| P21 | Accounting, businesses, Books | in progress | The proof passes. Every page of the Books design is built with its tests, and opening a Book takes one of the six Book types. The design's acceptance tests and benchmarks are built. One accounting engine now serves every kind of business, with all twenty business profiles passing through it, and accounting across devices and organisations is built. Every other accounting design page is built too, folder by folder, each with its tests. Policies are kept as editions, reports are prepared from the ledger with their policy and mappings pinned, an unmapped account blocks approval, and a translated report drills back to the same entries. The published export is built too. A checked fixture per claimed requirement and an independent reviewer's approval of the first reporting profile are still to do |
| P22 | Shared services | not started | Eight of eleven parts run |
| P23 | Everyday business | not started | Partly runs |
| P24 | Gate: first release | not started | |
| P25 | Other seven specialists | not started | |
| P26 | Finance, groups and advice | not started | Partly runs |
| P27 | Industries | not started | |
| P28 | People, insurance, public bodies | not started | |
| P29 | Intelligence and subscriptions | not started | |
| P30 | Programs complete | not started | All programs run |
| P31 | App complete | not started | The app runs |
| P32 | Regulation and operations | not started | |
| P33 | Gate: full release | not started | |

## H. Answers needed from the owner

The full list, with details, is in `docs/architecture/design-readiness-register.md` under "Open, for the owner". These hold up a phase:

| Before | Question |
| --- | --- |
| P23 | VAT and withholding tax rates, and who approves them for each country |
| P23 | What happens to an asset that never comes down to its final value |
| P24 | Whether to release after P23 or wait for P33, and who the first customers are |
| P26 | How a partnership shares a loss, and how a partner's loan is treated when the partner leaves |
| P26 | The fixed scores, limits and percentages in advice, valuation, treasury and hedging |

## I. Changing this plan

The order changes only by a commit that edits this page, gives the reason and has the owner's agreement. Nobody changes it by simply
building something else. A new part is added here before its first line of code. `cargo run -p xtask -- roadmap` fails when a crate or a master
design is missing from part two.

---

# Part one: the first plan (P0 to P14)

The plan this repository is worked to. It is ordered: each phase assumes the one before it, and a phase is only
finished when its exit criteria are met with evidence committed to the repository. Nothing here is scheduled by date,
because the work is sequential rather than calendar-driven. Progress is recorded in the status table at the end, which
is updated in the same commit that lands the work.

Scope: bring the repository in line with the target architecture in `docs/Vimbai_Design_Document_V1.5.md` and the
proposed repository tree, one verified step at a time.

Out of scope by decision:

- *Vimbai Pay.* Not built in this roadmap at all. The `domains/payments` crate stays as it is (POS till support) and no
  provider adapters, settlement, or reconciliation work happens. See ADR-005.
- *Developer platform.* Deferred, not built. See ADR-006, which records the trigger conditions that would reopen it.

---

## 1. Baseline

Verified at commit `8d41ae85` (2026-11-14). Everything below is measured, not assumed.

| Fact | Value |
| --- | --- |
| Python in the repository | 0 tracked files |
| Routed services | 144, all answered by the Rust engine |
| Rust workspace | ~421k lines, `rust/Cargo.toml` |
| Domain crates | 27 under `rust/crates/domains` |
| Calculation crates | 16 under `rust/crates/calculations` |
| Platform crates | 12 under `rust/crates/platform` |
| Apps | `api-server`, `local-runtime` |
| Test suite | `cargo test --workspace`, run by `./scripts/preflight.sh` |
| Repository gates | `rust/xtask/tests/repository_rules.rs` beside the gateway, catalogue, address and app-address gates |
| Canonical inventory | `catalog/services/catalog.yaml`, 39 domain files, generated by `cargo run -p xtask -- catalog` |
| Gateway | `gateway/go`, routes in `gateway/go/config/services.json` |
| Flutter app | `apps/flutter`, 221 dart files under `lib/`, feature-first; the five layer folders are empty and a gate keeps them so |

Known gaps this roadmap closes, in the order they appear below:

1. No `Organisation` or `Tenant` type exists anywhere in the workspace; `book_id` is a property the store stamps.
2. ledger-core's invariants are covered only by ordinary unit tests inside the crates that use them.
3. The automation crate has a scheduler and engine, and nothing runs it.
4. ~~No versioned API contracts; `contracts/` holds six flat domain YAMLs.~~ Closed in P6: `contracts/openapi/v1/`
   holds a generated specification per domain beside the six hand-written ones, and a gate holds every address in both
   directions. The 180 prefix groups no catalogue service claims are attributed from the code that answers them (see P6);
   nothing is left in `unattributed.yaml`, which is deleted. Nothing remains open here.
5. `docs/` is ten flat files; the proposed subtrees do not exist.
6. `data/` exists and is empty; there is no migration mechanism since the alembic tree was deleted.
7. `apps/sync-server` and `apps/worker` do not exist.
8. `infrastructure/` has one compose file and one flat `kubernetes/` directory.
9. `web-frontend/` (36 files) and two committed `.db` files remain tracked.

Deliberate divergences from the proposed tree, recorded once so they stop being re-litigated:

| Proposed | Reality | Why |
| --- | --- | --- |
| `crates/money`, `crates/identifiers`, `crates/errors` | `crates/common` holds money, ids, hashing, dates | One source of truth; splitting would duplicate `Money` |
| `crates/contracts` | `contracts/` at the root, loaded by the api-server | Contracts are a published artefact, not a library |
| `calculations/cost-accounting` (hyphenated) | `calculations/cost_accounting` | Renaming 16 paths changes no behaviour and no crate identity |
| `crates/domains/integrations` | lives at `crates/platform/integrations` | It is platform plumbing, not a business domain |
| `crates/domains/data` | stays | Existing ownership; revisit only if it grows a second responsibility |

---

## 2. Rules that apply to every phase

These are standing instructions. A phase that breaks one is not finished.

1. *Safe Rust only.* `#![forbid(unsafe_code)]` in every library and application crate. No `unsafe`, no exceptions.
2. *One source of truth.* Each calculator, route and shared helper is registered once. Duplicate implementations are
   deleted, not left to drift.
3. *No duplicate registrations.* `test_no_http_address_is_registered_twice` must keep passing. One handler answering two
   addresses is deliberate only for a retired service's published path.
4. *`./scripts/preflight.sh` before every push.* It is cargo-only: fmt, clippy with `-D warnings`, the whole workspace,
   and it builds `vimbai-local` first so the five offline tests run instead of skipping.
5. *Prove before deleting.* Nothing is retired until its replacement answers the same addresses with the same figures,
   pinned by a test.
6. *Ledger entries are immutable.* Corrections are reversing entries. ledger-core is the only authority for posting
   integrity, balance, immutability and the hash chain; no second ledger is built inside a domain.
7. *Exact money.* No floats in financial arithmetic. `Money` is `BigDecimal`; JSON carries it as a string.
8. *Base64 for binary.* Any binary or encrypted blob crossing JSON is base64 encoded.
9. *Gates get stricter, never looser.* A tolerated exception must be deleted, never added to, except with a written
   reason in the phase commit.
10. *Descriptions match reality.* Documentation states what exists and what is planned, separately and explicitly.

---

## 3. Sequence

Order matters because of these dependencies:

```
P0 documents and hygiene
 └── P1 dependency rules + gate
      └── P2 organisations and tenancy  ──┬── P6 contracts
           ├── P3 financial integrity      │    └── P7 Flutter feature-first
           ├── P4 worker                   │
           └── P5 domain documentation ────┘
                └── P8 data layer (decided: ADR-007)
                     └── P9 sync-server
                          └── P10 infrastructure
                               └── P11 close-out
```

P2 gates P6 and P7 because a contract or a client data layer written before the organisation boundary exists has to be
rewritten after it. P8 was the one phase waiting on you; it stopped waiting when ADR-007 was accepted.

---

### P0. Freeze the boundaries, tidy the root

Purpose: settle the arguments in writing before any structure moves, and remove the last legacy surface.

Tasks

- P0.1 `docs/decisions/ADR-001-language-policy.md` — Safe Rust backend, Go gateway, Flutter only.
- P0.2 `ADR-002-ledger-authority.md` — ledger-core sole posting authority; domains orchestrate, never post.
- P0.3 `ADR-003-modular-platform.md` — one crate per business domain; the deliberate divergences table from section 1.
- P0.4 `ADR-004-api-versioning.md` — versioning, error envelope, pagination, idempotency keys, Book scope header.
- P0.5 `ADR-005-vimbai-pay-not-built.md` — not built; what would have to be true to build it.
- P0.6 `ADR-006-developer-platform-deferred.md` — deferral with trigger conditions.
- P0.7 `ADR-007-data-storage.md` — recorded only after the decision in section 5, not before.
- P0.8 `ADR-008-directory-naming.md` — refuses cosmetic crate renames; records the reason.
- P0.9 `docs/README.md` as the index of the documentation set.
- P0.10 Fold `MIGRATION-MAP`, `MIGRATION-MANIFEST`, `RUST-MIGRATION-BACKLOG`, `SERVICE-CONSOLIDATION`,
  `RUST-CRATE-LAYOUT` and `DUPLICATION` into `docs/migration/` and `docs/architecture/`, marking each as a historical
  snapshot. No document may contradict another.
- P0.11 Root files: `CHANGELOG.md`, `VERSION`, `.editorconfig`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`,
  `CODE_OF_CONDUCT.md`, `Makefile` (thin wrapper over preflight and the xtask gates).
- P0.12 Untrack `web-frontend/` and `vimbai_personal_finance.db` and `vimbai_book_sync.db`. History keeps them
  recoverable; the working tree stops carrying them.

Exit criteria

- Every ADR merged except ADR-007, which waits on section 5.
- `git ls-files` contains no `web-frontend/` path and no `.db` file.
- No two documents in `docs/` describe the same thing differently.

---

### P1. Make the boundaries enforceable

Purpose: a rule with no gate behind it is a comment.

Tasks

- P1.1 `docs/architecture/system-boundaries.md`: what each layer owns, in one page.
- P1.2 `docs/architecture/dependency-rules.md`, phrased as checkable statements: `calculations` may not import
  `domains`; only `kernel/ledger-core` may post; `gateway/go` carries no financial logic; a domain reaches another
  domain only through its published surface, never its internals.
- P1.3 New gate in `rust/xtask/src/wiring.rs` (or a sibling): parse each crate's `Cargo.toml` and fail on a dependency
  the rules forbid. Assert the scan found crates, so an empty read cannot pass.

Exit criteria

- The gate fails when a forbidden dependency is added (prove it by adding one temporarily in a test fixture, not in the
  real tree).
- `cargo run -p xtask -- wiring` reports nothing outstanding and `cargo test -p xtask` is green.

---

### P2. Organisations and tenancy

Purpose: the boundary every later phase keys on, and the one thing currently missing from the code.

Tasks

- P2.1 `docs/domains/organisations.md`: the hierarchy organisation → book → legal entity → records; what owns what;
  which records are org-scoped, book-scoped, or both.
- P2.2 `rust/crates/domains/organisations` (or an extension of `platform/tenancy`, decided in P2.1): the
  `Organisation` entity, its commands and queries, and its relationship to Books.
- P2.3 Make the hierarchy real in the store: an organisation owns Books, a Book belongs to one organisation, records
  inherit both scopes. No record may be written without a resolvable owner.
- P2.4 Enforcement in one place: a single membership check used by the api-server and by `local-runtime`, replacing any
  second copy.
- P2.5 Tests: a user in two organisations sees only the active one's Books; a Book cannot be read across an organisation
  boundary (403, not an empty list); creating the first organisation for a user works with no prior context.

Exit criteria

- The five tests in P2.5 pass over HTTP.
- No code path writes a record with an unresolved organisation.
- `grep` finds no second implementation of the membership check.

---

### P3. Financial integrity, proven

Purpose: the invariants ledger-core owns must be provable without reading the crates that use them.

Tasks

- P3.1 Move the invariants into a dedicated suite `rust/tests/financial-integrity/` (or
  `rust/crates/kernel/ledger-core/tests/` if a workspace-level test crate proves awkward): an entry must balance, a
  posted entry is immutable, a reversal nets to zero against its original, the hash chain breaks if a posted line is
  altered, and no float ever enters the comparison path.
- P3.2 Property tests: random entry sets, of random sizes, with amounts of arbitrary precision, always balance after
  double entry is applied.
- P3.3 Parity fixtures under `rust/tests/fixtures/parity/`: the figures the retired Python services produced, kept as
  evidence the Rust engine reproduces them.
- P3.4 `docs/compliance/financial-integrity.md`: what is guaranteed, and by which test.

Exit criteria

- The suite fails if `#[forbid(unsafe_code)]` is removed from ledger-core, if a reversal is not a reversal, or if the
  hash chain is bypassed.
- Every claim in P3.4 names a test file and function.

---

### P4. A worker that actually runs the automation

Purpose: `domains/automation` schedules and executes, and nothing runs it.

Tasks

- P4.1 `rust/apps/worker`: consumes scheduled automations from the same store the engine uses, with the same
  `#![forbid(unsafe_code)]` attribute.
- P4.2 Idempotent execution: a run that crashes mid-flight does not double-post. A completed run is never repeated.
- P4.3 Scheduled notifications land in the inbox the notifications crate already exposes.
- P4.4 Tests: a rule due now fires once; a rule due later does not fire; a crash between claim and completion leaves the
  run claimable exactly once.

Exit criteria

- `cargo test -p vimbai_worker` green, including the crash case.
- The worker starts from the same store file the local runtime writes.

---

### P5. Domain documentation, as built

Purpose: 26 domain crates exist and are undocumented outside their code.

Tasks

- P5.1 `docs/domains/accounting.md`, `finance.md`, `banking.md`, `budgeting.md`, `costing.md`, `taxation.md`,
  `treasury.md`, `reporting.md`, `assets.md`, `equity.md`, `partnerships.md`, `audit.md`, `compliance.md`,
  `workflow.md`, `automation.md`, `analytics.md`. One to three pages each: what it owns, its published addresses, its
  commands and queries, its tests, and what it deliberately does not own.
- P5.2 Each document names the crate path and the addresses it serves, verified against
  `cargo run -p xtask -- gateway --addresses`.
- P5.3 `docs/domains/payments.md` is written only to state that POS support exists and Vimbai Pay does not.

Exit criteria

- Every routed service maps to exactly one document, and the mapping is checkable against `catalog/services/catalog.yaml`.

---

### P6. Contracts, versioned and tested

Purpose: an API that changes without a test is not an API.

Tasks

- P6.1 `contracts/openapi/v1/` with one specification per domain that has a public surface, generated from or checked
  against the actual routes.
- P6.2 `contracts/compatibility/api-compatibility-policy.md`, `event-compatibility-policy.md`,
  `deprecation-policy.md`.
- P6.3 A gate: every published address appears in a contract, and every contract path is answered. Both directions,
  because a contract nobody serves and a route nobody documented are the same defect.
- P6.4 The conventions from ADR-004 implemented rather than described: one error envelope, cursor pagination, idempotency
  keys on writes, `X-Book-Id` as the scope header.

Exit criteria

- Adding a route without a contract fails a test. Removing a route a contract names fails a test.
- The six existing flat YAMLs are replaced, not duplicated.

---

### P7. Flutter, feature first

Purpose: 58 dart files in five layer folders will not scale to 25 features.

Tasks

- P7.1 Prove the pattern on one feature. **Corrected while starting it:** there are no POS or payment screens in the Flutter
  app - `pos.rs` is the till on the engine side, and the client has no screen for it - so the first feature is
  `apps/flutter/lib/features/authentication`, which is also first in the P7.2 order and is small enough to finish: sign in,
  register, the account shape they produce. It holds `presentation/ data/ models/`; `application/` is where the sign-in
  orchestration will live and is not claimed until it holds a file, because an empty folder is not tracked by git.
- P7.2 Then migrate the remaining features in this order: authentication, organisations, books, accounting, reporting,
  and the rest. **Organisations was skipped:** the client has no organisation screen to move, so it is a feature to build,
  not a folder to move, once the organisation boundary in the engine has a screen. Behaviour-preserving moves, no
  redesigns in the same commit.
- P7.3 `lib/core/` for api client, auth session, local database, offline manager, errors and logging; `lib/app/` for
  router, bootstrap, config and theme.
- P7.4 `test/` and `integration_test/` populated as features move, so coverage follows rather than chases.
- P7.5 Platform folders (android, ios, web, windows, linux, macos) generated once the structure is stable.

Exit criteria

- No dart file remains in `lib/models`, `lib/pages`, `lib/services`, `lib/widgets` or `lib/local_db`.
- The app builds and the existing widget tests pass, unmodified except for import paths.

---

### P8. Data layer

**Decided in ADR-007**, and narrowed on 2026-11-25: Postgres is the system of record for a deployment and SQLite on a
device, Neo4j is frozen rather than extended, several stores in one deployment is deferred, and every provider Vimbai
offers has to pass one conformance suite (`tests/every_store_keeps_the_same_rules.rs`).

Tasks, in the order they were done:

- P8.1 **Done.** A record and its edge doors: `all_edges` and `create_edge` on the store trait, so a relationship is
  something the store is asked for rather than something a caller infers.
- P8.2 **Done.** `vimbai_store::dump` takes every record of every record kind, plus every edge, and restores them exactly as
  they were. Edges travel as data on purpose: a restore that re-derived relationships from fields would rebuild yesterday's
  data using today's rules, and a migration that quietly rewrites history is worse than one that fails.
- P8.3 **Done.** `vimbai-store-move <from> <to> [dump file]` with `file:<path>` and `neo4j` stores, comparing the arrival
  against the source and exiting 1 on anything it cannot prove. Nothing is removed from the source.
- P8.4 **Done.** A gate over the dump catalogue: `KINDS` is checked against the constants the crate declares, so a record
  kind cannot be added and silently never move.
- P8.5 **Done.** `Graph` now carries seventeen semantic doors - create a record in a Book, create one with the children it
  owns, read, list, replace fields, delete, look up by a token, walk an account's postings, and the platform-record
  equivalents - and `Records` and `PlatformRecords` both use them. A caller asks the store to do something instead of
  handing it a query. The Cypher those doors carry is a transition, not the design: it is the statement the old callers
  wrote, moved into the trait so the behaviour did not change while the shape did. A backend that refuses `run` outright
  and answers only the doors serves every caller, which is what the Postgres implementation has to be, and that is a test
  rather than a claim. A gate over the crate's own source fails if a caller goes back to writing statements.
- P8.9 **Done.** `vimbai-store-move` is a cutover verb with a receipt: `--plan` counts what would move by kind and says
  whether the destination is empty, a destination that already holds records is refused in words rather than allowed to mix
  two books (`--into-occupied` to mean it), `--receipt` writes what happened, and `--rehearse` marks a receipt so it cannot
  be read as a cutover. Four tests over a file store: the plan's counts, the occupied-destination refusal, a faithful
  receipt naming both stores, and a rehearsal that says so on its first line.
- P8.10 **Done.** `VIMBAI_SCHEMA_MODE=apply|verify` with one decision point, `migrations::decide`, used by both the device
  and the deployment store: apply brings a store up (the default), verify refuses a store that is behind, naming its
  version, the expected one and the way out, which is what a managed database whose credentials cannot create tables needs.
  Four tests pin it, including that a store written by a newer build is refused in either mode.
- P8.10 **Done.** Neo4j is read from and never written to. A deployment with no `VIMBAI_POSTGRES_URL` refuses to start and
  names the setting it wants instead of falling back to the frozen store, and the move tool refuses Neo4j as a
  destination while still lifting books out of one.
- P8.11 **Done.** The raw statement door takes a `Statement` only the store crate can mint, so the contract every service
  sees is operations and nothing else: no handler, service crate or script can send Cypher, because none of them can make
  the thing the door asks for. Stores implemented outside the crate still read what they are asked through
  `Statement::cypher` and `Statement::params`. A content gate fails if any `fn run` takes a bare Cypher string again or
  the token's fields become public. ADR-007 carries the reasoning in its 2026-11-25 amendment.
- P8.9 **Done.** A store states what it can do - its name, whether it keeps relationships, whether two writes can stand
  or fall together - and a store that says nothing is taken at the minimum. The move refuses a destination that cannot
  hold what the source carries before it writes anything, so detection advises and never decides. The conformance suite
  checks every store can hold a relationship, which is what a Book that can be dumped faithfully needs.
- P8.8 **Done.** One conformance suite, every store. `rust/crates/adapters/database/tests/conformance/mod.rs` holds the
  rules a provider must keep, and `tests/every_store_keeps_the_same_rules.rs` runs them against the memory graph, the file
  store, SQLite, and Postgres wherever a server is available. It pins, naming no dialect: a record reads back as written,
  another Book sees nothing and cannot reach a record by id, another kind holds nothing, an update changes only what it
  named, a figure survives to the last digit, a listing holds every record of the Book once, a page from a place holds
  exactly the rows after it in id order, a delete removes the record and a second delete is refused, and an edge written is
  an edge reported. Portability was a claim made by one trait; it is now a fact a provider has to pass. ADR-007 carries the
  amendment: Postgres and SQLite are the two targets, Neo4j is frozen rather than extended, and several stores in one
  deployment is deferred with the seam kept ready for it.
- P8.7 **Done.** SQLite is the device store, answering the semantic doors natively instead of through statements: a real
  schema with foreign keys and indexes, WAL so a reader never waits on a writer, and a migration that applies in numbered
  steps and rolls each one back, so a laptop that is upgraded can also be put back. A whole-file rewrite per change is what
  used to stand between a crash and a Book, and it is gone: an entry and its lines arrive in one transaction, a posting
  that is refused leaves no edge and no half entry, and two hundred writers on one store lose nothing. Shared rows -
  memberships, sync batches, organisation links - gained their own doors, because a Book written through a statement would
  still have failed on the device; they are implemented natively too, and the source gate now reads their file as well.
  The on-device runtime opens `store.db`, and a machine that already had `store.json` is carried into it once on first
  boot, with the old file renamed rather than deleted: an upgrade that ate its own source is the one migration nobody can
  check afterwards. Eleven device-store tests plus the five end-to-end ones, which now run against SQLite.
- P8.6 **Done.** Postgres, and tested against a real server rather than a fake: eleven tests run against Postgres 15,
  covering Book isolation, an entry and its lines in one transaction, a refused posting that leaves no edge and no half
  entry, an amount carried to thirty-nine digits exactly, shared rows, twenty-four concurrent writers losing nothing, four
  Books writing at once, and a Book carried from SQLite into Postgres and compared on arrival. Two things had to be right
  that a fake would never have shown. First, the client is synchronous and drives its own runtime, so a query issued
  inside the engine's async runtime panicked with "cannot start a runtime from within a runtime" - every operation now runs
  on a thread of its own, which also stops a slow query stalling other requests. Second, the record column is `jsonb`, so a
  parameter sent as text was refused; the record now travels as a value. The engine reads `VIMBAI_POSTGRES_URL` and prefers
  it to Neo4j, which stays reachable for anyone still running it, and preflight now starts a throwaway cluster when the
  server binaries are installed so these tests run instead of skipping.
  The engine itself is covered too, not only the store: `apps/api-server/tests/postgres_engine_http.rs` gives the router a
  Postgres store and writes, reads back, keeps two Books apart, and finds the record still there after the store is
  reopened, plus which store the engine picks when both Postgres and Neo4j are configured (Postgres, per ADR-007; the
  Neo4j address it is offered points at nothing, so choosing it would fail rather than quietly succeed).

Exit criteria

- *Met.* A Book written in one store arrives identical in another: every record, every edge, an amount carried to
  thirty-nine digits, and a book-scoped read that still works on the far side. Nine tests, and a swap between two
  different implementations rather than two instances of the same one.
- *Met.* A dump that is truncated or edited is refused rather than half loaded.
- Not yet met: a migration applied, rolled back and re-applied against a copy of a real store file. That needs the
  relational store, so it belongs with P8.6.

### P9. Offline and sync

Purpose: the app claims offline-first; `platform/offline-sync` exists and no server side does.

Tasks

- P9.1 `rust/apps/sync-server` implementing the contract the offline-sync crate already defines.
- P9.2 Conflict resolution: last-writer-wins only where provably safe; accounting records refuse conflicting writes
  rather than silently choosing.
- P9.3 Tests: a device that was offline syncs once, not twice, on reconnect; a conflicting edit is refused with a
  reason; a partially uploaded batch resumes rather than restarting.

Exit criteria

- The three scenarios in P9.3 pass against a real `vimbai-local` process, not a mock.

---

### P10. Infrastructure, consolidated

Purpose: one compose file and one flat kubernetes directory is not a deployment story.

Tasks

- P10.1 `infrastructure/docker/` with `Dockerfile.api`, `Dockerfile.gateway`, `Dockerfile.flutter-web`.
- P10.2 `infrastructure/compose/` with `compose.yaml`, `compose.dev.yaml`, `compose.test.yaml`,
  `compose.observability.yaml`, replacing the root file.
- P10.3 `infrastructure/kubernetes/` split into `base/` (namespace, api, gateway, network-policies) and `overlays/`
  for development, staging, production. **Divergence:** the Helm chart is deleted rather than kept. Its values still
  listed forty retired services and its templates still ranged over them, so installing it would have deployed pods for
  services that no longer exist; two mechanisms that disagree is how a cluster runs something nobody wrote. Kustomize is
  the one deployment story, and `iac-validate.yml` renders base and every overlay instead of linting a chart.
- P10.4 `infrastructure/security/` for network policies, secret references and supply-chain checks.
- P10.5 The manifest gate updated to the new layout and still asserting no per-service Deployment exists.

Exit criteria

- `docker compose -f infrastructure/compose/compose.yaml config` validates; the kubernetes gate passes against the new
  paths; nothing references the old root file.

---

### P11. Close-out

Purpose: leave a repository where every deviation is recorded once, and no gate is being lenient.

Tasks

- P11.1 Empty the exception baselines: `infrastructure/kubernetes/stripped-path-collisions.json`, the known method
  gaps, and any pinned tolerance list. Each entry is either fixed or written up as a permanent, reasoned exception.
  **Done:** the collisions file is empty, the method gaps list is gone (both are enforced, not pinned), and the one
  remaining tolerance - the kernel's reading half reading the store - is ADR-009, cited by the gate, with a test that
  refuses an exception citing an ADR that does not exist.
- P11.2 Rewrite `docs/architecture/overview.md` from the finished tree rather than the proposed one.
- P11.3 `docs/migration/migration-status.md` set to complete, with the three permanent divergences stated.
- P11.4 ADR-008 reviewed: are any of the naming refusals now cheap enough to reverse?
- P11.5 Final full `./scripts/preflight.sh`, final catalogue regeneration, `CHANGELOG.md` entry, `VERSION` bump.

Exit criteria

- Every gate reports zero tolerated exceptions, or the exception is an ADR with a reason.
- A new contributor can go from clone to a running local runtime using only `docs/README.md`.

---

## 4. Definition of done, per phase

Borrowed from the target architecture's completion gates. A phase is finished when:

1. The behaviour is covered by a test that fails without the change.
2. `./scripts/preflight.sh` is clean and the work is pushed.
3. No duplicate implementation of the same rule was left behind.
4. Any published address affected is answered at the same path, with the same figures.
5. `docs/` describes it accurately, in the right place, with no contradiction elsewhere.
6. Nothing was tolerated that could have been fixed, and anything tolerated says why.

---

## 5. Decisions needed from you

1. *Database direction.* **Answered in ADR-007:** Postgres as the system of record, SQLite on a device, Neo4j kept behind
   the trait rather than extended.
2. *Deployment target (shapes P10).* Kubernetes primary with Compose for development, or the reverse? Today both exist
   and neither is authoritative.
3. *Untracking `web-frontend/` (P0.12).* Confirmed reversible from history, but it is your data.

---

## 6. Status

Updated in the same commit that lands the work. `—` means not started.

| Phase | Work | State | Evidence |
| --- | --- | --- | --- |
| P0 | ADRs 001-008 | done | `docs/decisions/`; ADR-007 landed once the storage decision was made (P8) |
| P0 | Documentation index and migration fold | done | `docs/README.md`; six documents moved and marked historical |
| P0 | Root files and untracking | done | `VERSION`, `CHANGELOG.md`, `.editorconfig`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `CODE_OF_CONDUCT.md`, `Makefile`; `web-frontend/` and both `.db` files untracked |
| P1 | Boundary documents and dependency gate | done | `docs/architecture/system-boundaries.md`, `docs/architecture/dependency-rules.md`, `rust/xtask/src/boundaries.rs`, 11 tests in `rust/xtask/tests/dependency_rules.rs` |
| P2 | Organisations and tenancy | done | `rust/crates/platform/tenancy` (organisation, membership, `access::allows`); `docs/domains/organisations.md`; gate in `rust/apps/api-server/src/tenancy_gate.rs`; 15 tests |
| P3 | Financial integrity suite | done | `rust/tests/financial-integrity`: 7 invariants in `tests/invariants.rs`, 5 property tests in `tests/properties.rs` |
| P3 | Parity fixtures | done | `rust/tests/fixtures/parity/` (treasury analytics, absorption costing), asserted by `rust/tests/financial-integrity/tests/parity.rs` |
| P3 | Compliance record | done | `docs/compliance/financial-integrity.md`, every claim naming its test |
| P4 | Worker | done | `rust/apps/worker` (13 tests in `src/lib.rs`, 5 in `tests/offline.rs`); `docs/WORKER.md` |
| P5 | Domain documentation | done | 22 pages under `docs/domains/`, one per domain crate, each naming the services and gateway prefixes it owns and what it deliberately does not own; `cargo run -p xtask -- domains` fails on a routed service with no page, a page naming something absent, or a page omitting its own prefix; 5 tests |
| P6 | Contracts | done | `contracts/openapi/v1/` (6 hand-written + 31 generated); `openapi` / `openapi --check`; 5 tests; three policies + `contracts/compatibility/request-conventions.md`; all eight ADR-004 conventions implemented - idempotency keys (8 tests) and opt-in cursor pagination (8 tests). addresses the catalogue does not route are attributed from the handlers that answer them - read from the handler's own body, through multi-line and single-module imports, and from the page whose address table claims the prefix (`cargo run -p xtask -- owners`; `unattributed.yaml` deleted, 7 gate tests in `xtask/tests/openapi_owners.rs`); cursor pagination now seeks in the store (`store_list_after` on every backend, cursors carry the row they reached; `rust/apps/api-server/tests/paging_past_the_cap.rs` walks a 1,200-row Book past a 1,000-row listing) |
| P7 | Flutter feature-first | done | `cargo run -p xtask -- flutter` (6 tests): nothing may be added to a layer folder, the pinned `apps/flutter/migration-baseline.txt` must shrink as files move, every import must name a file the app has, and each feature reports only the parts that hold a file. **Done:** all 58 dart files moved - eleven features (`accounting`, `authentication`, `banking`, `books`, `budgeting`, `group_savings`, `household_finance`, `multimodal`, `npo`, `personal_finance`, `reporting`) plus `lib/core/` and `lib/app/`; `apps/flutter/migration-baseline.txt` is empty and the exit criterion holds as a test. `docs/flutter-structure.md` records the layout. **P7.4 done:** `apps/flutter/test/` holds the app's own tests - nine of them, run by `flutter test` and by `make flutter-test`, with the mobile workflow running them in CI and preflight running them wherever flutter is on PATH (and saying so where it is not). They answer through a replaced transport, so no server and no emulator: a read is retried and a write is not, a dead or silent network becomes a typed `OfflineException`, caller headers are sent as given, and what the engine sends survives the trip to JSON and back including missing fields. Two real defects fell out of writing them: `ApiClient` retried by re-awaiting the *same* failed future, so the retry never reached the wire, and a socket failure on an idle read was not retried at all. **P7.5 done:** the six platform folders are generated (`flutter create --org com.vimbai`) and committed with the generated `.gitignore`, so a clone can build for android, ios, web, linux, macos or windows |
| P8 | Data layer | done | P8.1-P8.7 done and green: decided (ADR-007), movable, the trait is semantic, the device runs on SQLite and a deployment on Postgres, all eleven deployment tests against a real server |
| P9 | Sync server | done | `rust/apps/sync-server` (`vimbai-sync`): the engine's own router behind a surface of `/health`, `/identity`, `/books`, everything else 404. Conflict rule in `crates/platform/offline-sync/src/conflict.rs` (refusal by default, six families may lose an update and say so, batch decided before it is written); push answers `accepted` / `already_stored` / `records`; the gateway rules moved to `crates/adapters/gateway` so the sync server and the on-device runtime share one copy. `docs/SYNC.md`; 5 process tests + 6 unit tests |
| P10 | Infrastructure | done | P10.3 diverges: the Helm chart is deleted, kustomize base + overlays is the one story |
| P11 | Close-out | done | one tolerated dependency, recorded in ADR-009; Helmless cluster; VERSION 1.0.0 |
| P12 | Autonomy recorded | done | ADRs 013, 014 and 015: the ledger is the truth and a report is a view over any window; nothing business-specific is code; a ledger is created when a posting needs it |
| P12 | Progress to any day | done | `crates/domains/accounting/src/progress.rs`, `GET /accounting/progress`: revenue, costs, profit, margin, cash held, owed each way, tax set aside and the count of unposted entries, over any window ending any day, compared like for like; 15 tests, no account, currency or industry named. The phone screen *How am I doing* reads the same door for the pace against the same days before, cash beside profit, what is owed each way, the tax set aside and unposted entries called provisional, and reads `GET /accounting/measures/` for the figures themselves: the screen shows the rows the Book holds, in the Book's order, leading with the rows the Book marks as leading, and shows a measure it could not read with the reason beside it rather than hiding the rest; 17 screen tests |
| P12 | A rule has hands | done | `rust/crates/application/automation-hands`: a step reaches the engine — `post_depreciation` writes off one month for every asset the Book still holds and `close_period` closes the month, both calling the same domain code the routes call; a step nothing can do stops the run naming the actions that exist rather than passing for done; both acts repeat safely because the ledger refuses a month already charged and answers a closed month as already closed. A month is a calendar month (`every: "month"` advances to the first of the next, not thirty days later) and `"period": "last_month"` says which month a month-end rule is about. An empty register answers zero rather than failing every month. 8 action tests, 13 worker tests |
| P12 | A Book starts with its clock work | done | `crates/application/automation-hands/src/standard.rs`: opening a Book installs two rules, both on — *Charge depreciation every month* and *Close the month* — because there is no screen to switch a rule on: automation runs in the background and the app reads its result (ADR-013, item 8), so a rule that shipped off would never run. A month closed by mistake is reopened by a recorded act, and the posting path's refusal names it. `POST /automation/standard-rules` gives them to a Book that predates this; installing twice adds nothing and never overwrites what a person changed. 3 tests, and the Book tests assert a freshly opened Book already has them See [ADR-013](decisions/ADR-013-autonomy.md). |
| P12 | A month is reopened by an act | done | `crates/domains/accounting/src/periods.rs`, `POST /accounting/closed-periods/reopen`: reopening a month records the day and the reason on the close record rather than writing a second one, so one record says the month was locked, by whom and when, and then unlocked, by whom, when and why; `closed_months` stops counting a month that carries a reopening, so the late entry posts; a month that was never closed, a day before the close, no day, no reason and a second reopening are each refused in words. 3 tests |
| P12 | Decision view on the phone | — | a screen that opens on today and reads as a decision rather than a report |
| P12 | Any day, week, month or period | done | "How am I doing" no longer reads only today: the day to report on is a chip that opens a date picker, and the window is a choice of that day, that week (asked for from its Monday, because the week a person means starts there), the month so far, that quarter, that year, or two days picked as a period. The engine already answered over any window and refused only a window that closes before it opens, so a single day is a reading like any other; a chosen window that would open after the day it closes falls back to that day rather than being refused by the engine. 20 screen tests |
| P12 | What I measure | done | `apps/flutter/lib/features/progress/presentation/what_i_measure_page.dart` reaches the two doors ADR-017 already served and the phone could not: `POST /accounting/measures` adds a row and `DELETE /accounting/measures/{name}` drops one. Each measure states what it counts, not only what it came to ("its revenue accounts moved over the period", "profit as a share of revenue"), because a person deciding what to take away needs to know what the row reads; the engine now carries the row's own definition (`reads`) beside its figure and the words stay on the screen. Adding asks for what it is called and what it counts, then derives the name (`Marketing spend` becomes `marketing_spend`), so a person types words rather than an identifier; a measure worked out from others offers only measures the Book already holds, and an empty name or a Book that measures nothing is refused before the engine is asked. Dropping says plainly that nothing it counted is changed. 9 screen tests and a wire test over a controlled transport |
| P12 | What the rules did | done | `apps/flutter/lib/features/automation/` reads the runs the Book made (`GET /automation/executions`) and puts each rule's own name beside them from `GET /automation/rules`, so a run whose rule was deleted still says what it did, filed under the id it was recorded with. A finished run states what it posted in a sentence ("Charged depreciation for 2026-11 on 3 assets", "Closed 2026-10", and "Ran, and had nothing to do" when it posted nothing); a run that stopped states the engine's own reason, and a run still going says so. Nothing on the screen operates automation: no switch, no schedule, no start, which the screen tests assert by finding no `Switch`, no `SwitchListTile` and no such words, per ADR-013 item 8. 8 screen tests and 4 wire tests over a controlled transport. The month's lock and the depreciation charge were already posted by the worker; this is the outcome read back |
| P12 | Facts posted, not accounts picked | done | `crates/domains/accounting/src/facts.rs`: `POST /accounting/facts` takes what a person states - "spent" money on something, "received" money for something - and derives the posting from the Book's own chart, matching the words used against account names, numbers and phrases ("rent for the shop" finds Rent, and a name said exactly is not made ambiguous by a longer name holding it), with money taken only from the cash and bank accounts the Book registered. A fact whose words match nothing, or more than one account, is refused naming what the Book holds; a Book keeping no money account is told to register one; a closed month, an amount of nothing and a kind the engine does not know are refused in words. `rehearse` answers the entry without posting it, so a screen can show it first, and the posting goes through the same ledger door every journal uses. 12 engine tests. The phone's posting screens are next |
| P12 | Measures as definitions | done | `crates/domains/accounting/src/measures.rs` (ADR-017): a measure is a `BookMeasure` record, built from six sources (`accounts`, `documents`, `tax`, `entries`, `difference`, `percent`) and checked against the Book's own chart, so a new measure is a row and never a branch; a Book opens with the nine every business reads, `POST /accounting/measures/standard` gives them back, and `GET`/`POST`/`DELETE /accounting/measures` add, read and take one away. A row naming a type, a number or a measure the Book does not keep is refused in the Book's own words; a row that cannot be read answers beside itself rather than hiding the others. 12 engine tests, 4 route tests |
| P12 | A statement is matched, not retyped | done | `crates/domains/accounting/src/bank_reconciliation.rs`, `POST /accounting/bank-reconciliation/match`: the statement's lines are matched one to one against the cash book's posted entries on the exact amount and the same side, preferring the same reference and then the same date, and each entry answers at most one line. The answer names what matched, what the statement carries and the books do not, and what the books hold and the statement does not, then proves the difference between the two balances is exactly those lines, naming what is left over rather than rounding it away. A negative amount, a line with no side, a malformed date, an account the Book does not keep and a statement with no `lines` are each refused in words naming the line. The phone answers at *Bank statement*: the account, the balance the statement ends on and its lines are typed, and the answer is read as a proof - both balances, the difference, and what is left of it once the lines each side holds alone are counted - with the matched lines naming the entry each is the same movement as. 13 engine tests, 3 route tests, 7 screen tests |
| P12 | Who is late, and what to send them | done | `crates/domains/accounting/src/aged_receivables.rs`, `GET /accounting/aged-receivables`: what each customer still owes after the money that actually arrived, measured from the day each invoice fell due and split into 1-30, 31-60, 61-90 and over 90 days late, with one plain sentence naming the oldest unpaid invoice, its amount, the day it fell due and how late it is. A receipt that names a document pays that document and what is left pays the customer's oldest debt; an invoice with no due date is aged from its own date and the item says so; a customer who has paid more than was invoiced is shown in credit rather than netted against someone else's debt; a document whose date cannot be read is counted and named as not aged. The day to age to is the one asked for, and with none asked for the newest date the Book holds is used and named. The phone answers the same question on *Who owes you*: each customer is one card led by the sentence that could be sent, with the bands behind the figure and the day it was measured from shown with the reason it was used. 14 engine tests, 2 route tests, 8 screen tests |
| P12 | One Book, walked end to end | done | `rust/apps/api-server/tests/accounting_end_to_end_http.rs`: a single Book is opened, trades, records a cost in plain words, buys and depreciates a thing it now owns, closes its month, and every report is read back and made to agree - revenue is the sale and only the sale, costs are what the month used up (stock bought is held as stock, not expensed), profit is the difference nobody typed, assets equal liabilities plus equity with the year's profit shown as *Profit so far this year*, the trial balance is balanced, the general ledger's own two totals agree, and a late entry into the closed month is refused in words saying the way back. Writing it found five real defects, all fixed: a receipt posted to hard-coded accounts 1000 and 4100 so it failed in any Book numbered differently; a receipt against an invoice credited revenue a second time instead of clearing the debt; a supplier payment charged the cost again instead of settling the payable; registering a money account left no ledger behind it, so the engine still said the Book kept no money account; and the balance sheet added accumulated depreciation to assets and left the year's profit out of equity, so the two sides disagreed by exactly the profit. Also fixed: a fact saying money was spent could only reach a cost, so buying something the business keeps was refused even though the chart holds it, and a phrase like "rent for the shop" answered to any account whose name happened to hold "for" |
| P12 | A fact that settles a debt | done | `crates/domains/accounting/src/facts.rs`: money arriving is one of two things and only the Book can say which. When the words name a customer who still owes money at that day, the fact is that debt being paid - the receipt is recorded and posted Dr money / Cr the Book's own receivable - instead of crediting revenue again and leaving the invoice looking unpaid. What is owed is read from the same ageing reader the phone shows, so what a fact settles and what the Book says is owed cannot disagree; the oldest unpaid invoice is the one it pays, which is the order the ledger applies it in. A rehearsal names the customer and the debt it would clear and posts nothing. 3 engine tests |
| P12 | What the business owes, and a fact that pays it | done | `crates/domains/accounting/src/aged_payables.rs` and `crates/domains/accounting/src/facts.rs`: the mirror of the receivables ageing. Each supplier's bills are aged from their own due date (or their own date, said as such) into 1-30, 31-60, 61-90 and over-90 bands, after the money that actually went out: a payment naming a bill pays that bill, an unmarked one pays the oldest first, overpayment is shown as credit rather than netted away, void bills are ignored and an unreadable date is counted not dropped. One reader (`open_bills`) serves both the report at `GET /accounting/aged-payables` and the fact engine, so what a fact pays and what the Book says is owed cannot disagree. Money going out that names a supplier who is still owed now settles their oldest bill - Dr the Book's own payable / Cr the money account, recorded as a disbursement so the ageing sees it - instead of charging the cost a second time. A rehearsal names the bill and pays nothing. 9 engine tests, 2 route tests |
| P12 | What you owe, on the phone | done | `apps/flutter/lib/features/aged_payables/`: the mirror of the debtors screen. The data layer carries the engine's answer unchanged - what each supplier is still owed after the money that actually went out, each bill with its days late, the band it sits in and what has been part-paid - and ages nothing itself, so a phone that decided its own bands could not disagree with the report. The screen leads with what is owed and how much of it is late, names the day the ageing speaks for and why, states documents with no readable date rather than dropping them, and leads each supplier with the sentence naming the bill to settle, which can be copied. Registered as *What you owe* beside *Who owes you* in the Book's services. 8 screen tests |
| P12 | An account is found by its purpose | done | `crates/domains/accounting/src/chart.rs`, `crates/domains/accounting/src/ledger_book.rs` and `crates/domains/accounting/src/subsidiary_journals.rs` (ADR-018): an account carries a `role` seeded with the opening chart and kept through renames, and every journal finds its account by that purpose rather than by an English name, so a Book that calls its sales account "Turnover", or keeps its books in another language, posts exactly as before. `ROLES` names the twenty-five purposes every set of accounts has; a purpose belongs to one account, and `update_account` refuses an unknown purpose or one another account already holds, naming the holder. A Book opened before roles existed still answers by name, so nothing has to be reconfigured to keep posting. 3 engine tests, 458 accounting tests, 85 route test binaries |
| P14 | The gate that keeps business words out of the engine | done | `rust/xtask/src/business_words.rs` holds ADR-014 over the code: every line that writes a four-digit account number outside a test is counted, because a number in the engine does not fail - it posts a business's money to whatever account carries that number and the entry still balances. The chart a Book opens with is the one file allowed to write one. The rest is a backlog of 16 files and 114 lines, chiefly the equity, partnership and assets journals posting to "3300" and "1000" as though every business numbered its chart that way, kept as a ratchet in `STILL_NUMBERED`: the test fails when a file is added, when a count rises, and when a count falls without its figure being lowered, so the backlog can only shrink. The foreign-exchange settlement was the first file cleared: it posted to "1010", "1100", "4800" and "5800" whenever the caller named nothing, and both of its entry points now ask the Book for its bank, its receivable or payable and its exchange gain and loss by purpose. The five trading journals went next: sales, purchases and both returns ask the Book for their accounts by purpose, and a vendor bill names the account it was for rather than posting its cost to a number. Three more cleared: a petty cash voucher's category table of numbers is gone (a voucher names its account), an expense still owed asks the Book for its payables account, and a closing-rate restatement asks for the Book's own exchange gain and loss. Two more cleared: approving a share reduction asks the Book which account holds its owners' capital and where profit goes, and a bank reconciliation adjustment moves an unexplained difference between the Book's own bank account and its suspense account rather than posting to receivables or tax. 114 lines over 16 files |
| P13 | One set of ageing rules for both sides of the Book | done | `rust/crates/domains/accounting/src/ageing.rs` holds what the receivables and payables readers must agree about - the four bands and where each begins, the words that void a document, the least of two amounts and whether a date can be aged from - because two copies of a boundary is one boundary too many: a change in one file would have reported the same debt at two different ages on the same day with nothing failing. Each reader keeps what is genuinely its own (which documents it reads, whose name it prints, the sentence a person would send), and the age columns of both answers are now built from the one band list, so a band cannot go missing from one side. Held by the gate `the_ageing_bands_are_declared_once` in `rust/xtask/src/single_source.rs`, which reports any file outside the module that names a band or draws its boundary. 463 accounting tests, 46 repository gates |
| P12 | The gate that keeps the engine wordless | done | `rust/xtask/src/vocabulary.rs` holds ADR-018 over the code rather than over a test Book: every purpose handed to `account_named` or `account_for_purpose` must be one of the roles the chart declares, read from `ROLES` itself so a new role needs no gate change, and any line that lets an account's name decide where a posting goes is reported unless it is one of the two places allowed to (the fallback that keeps a Book opened before roles posting, and the money-account lookup matching a Book's own money account to its own chart, each stating why). Writing it found six real name lookups: depreciation asked one word and told its cost from its wear by account type, the accrual and prepayment paths guessed "the expense account" instead of asking, a receipt's other income had no role, and a supplier payment without a bill charged whatever account was called "expense". All six now ask by purpose, `account_for_purpose` is the one lookup every journal, the suspense ledger and the money accounts go through, and an unnamed cost is refused with the accounts the Book keeps. 458 accounting tests, 45 repository gates |
| P12 | The gate that proves it | — | fails on a business word in the engine outside the defaults file, and on a measure that exists only as a handler branch |
| P12 | Ledgers created when needed | — | find-or-create-or-refuse in one shared function, banded numbering, provisional accounts, control accounts never invented (ADR-015) |
| P12 | Open question: does the phone keep posting buttons | — | owner's call; ADR-013 makes recording a fact the normal path |

Out of scope, recorded so they are not quietly resumed: Vimbai Pay (ADR-005), developer platform (ADR-006).
