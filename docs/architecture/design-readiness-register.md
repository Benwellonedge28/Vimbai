# Design readiness register

**Verdict: the design set as a whole is not ready for implementation.** Measured on 2026-12-26 against
`ff290b295296e925c4f5a132b8335d0e56df04a1` plus the corrections listed below.

"Ready" here means the conditions in section 68 of `AGENTS.md`. A missing contract, an unresolved ownership decision or a
collision each keeps a crate out of that state. This page records facts and open decisions. It admits nothing.

## What was measured

| Measure | Result |
| --- | --- |
| Tracked files | 117,420, of which 115,451 are Markdown |
| Rust file specifications (`X.rs.md`) | 86,795; 1,198 sit beside a Rust file that exists |
| Rust files named in a master design's directory tree | 84,882 |
| Named files with no specification | about 5,540, including about 1,000 `mod.rs`. An earlier count of 2,454 on this page was too low |
| Specifications that mark their own tests `NotRun` | all but 96 |
| Module directories with neither a `mod.rs` nor a sibling specification | 494 |
| Specified crates with no `Cargo.toml` and no `Cargo.toml.md` | 44, plus `rust/tests/conformance` |
| Broken relative links | 0 |

Structure, paths, links, line citations and hashes were checked by script across the whole repository. The wording of the
specifications was sampled, not read in full: 96,153 of them share one ten-heading template, so their presence is not
evidence that the behaviour inside is complete.

## Decisions for the owner

**None is waiting.** [ADR-019](../decisions/ADR-019-specialist-common-crates.md) was accepted on 2026-12-26 and the boundary gate
enforces it. The sixteen specialist common crates keep their folders under `rust/crates/common/`, and `runtime` now lives in
`rust/crates/platform/runtime`. All seventeen may be created.

Settled from the designs' own text:

- **Identity.** `DOMAINS-IDENTITY-DESIGN.md` says it revises `IDENTITY-DESIGN.md`, so it governs. The earlier design is now its
  Part XXI. Capabilities only the earlier design covers, such as biometric evidence, fraud evidence, credentials, federation,
  monitoring, screening and sovereignty, are still required.
- **Alternative designs.** The seventeen common designs and the ledger-core design from `docs/reconciliation/` are now
  `RECONCILED-REQUIREMENTS.md` beside the designs they complete.
- **`common/contracts`** covers business agreements, not API contracts, so it does not conflict with ADR-003.

## Faults in running code

- **Fixed:** some amounts were written in a short form such as `1E+20`, and several places read an amount sent as a JSON number through a float,
  which changes the end of a whole number longer than about sixteen digits. Both are corrected in `rust/crates/common/src/money.rs` and its
  callers. Corrected on 2026-12-26, with tests. Amounts the app sends as text were always read exactly.
- **Fixed:** the app showed a wrong figure for a whole number above about 9.2 trillion sent as a JSON number, and `0.00` for a figure with more
  than six decimal places. On narrow screens a long amount ran off the edge. All are corrected, in `apps/flutter/lib/core/api/amount.dart` and
  `apps/flutter/lib/core/widgets/whole_amount.dart`. Corrected on 2026-12-26, with tests.
- **Fixed:** asset revaluation ignored a fair value sent as text and used the asset's cost instead, which gives a wrong gain. It now reads it, and
  refuses one it cannot read. Corrected on 2026-12-26, with tests.
- **Fixed:** a cash account's minimum balance and interest rate, when sent as text, were stored as nothing. Corrected on 2026-12-26, with a test.
  Accounts saved that way before then keep the nothing they were given and have to be entered again.
- **Fixed:** the calculators for capital projects, payment planning, disposals of a group company and audit samples read a whole number in a request
  through a float, which changes the end of one longer than about sixteen digits. Corrected on 2026-12-26 in `amount_of`, with a test. Since
  2026-12-27 they refuse a missing amount as well.
- **Fixed:** the stock valuation took a quantity sent as text, or one with a fraction, for zero. Text is read now, and a fraction is refused. Corrected
  on 2026-12-26, with a test.
- **Fixed:** the possible loss of a currency hedge and the scores of the balanced scorecard were 100 times too large. The hedge was wrong in three places
  (`performance_measures`, `treasury_fx` and the `treasury` service). A scorecard area without targets no longer pulls the overall score down.
  Corrected on 2026-12-26, tested.
- **Fixed:** the currency calculations in the same three places used exchange rates fixed in the program, one of them 1 for a pair it did not know. The caller
  sends the rate now, and a missing one is refused, as the owner decided on 2026-12-26. Tested.
- **Fixed:** a new Book started with fifteen exchange rates written in the program. It starts with the currencies and no rates now, and a conversion without a
  rate is refused. Books that have the old rates keep them, marked `default`. The GraphQL address uses the rates of the Book instead of its own table. As
  the owner decided on 2026-12-26, tested.
- **Open:** the app has no screen to enter exchange rates; they can only be sent to the address `/rates`. The app asks for a rate on each document.
- **Fixed:** a transaction in `treasury_fx/src/multi_currency.rs` was always booked in US dollars at 1 with a gain of 1%, and a hedge always had the price 1.10.
  Both are worked out from what the caller sends, and refused or null without it. Corrected on 2026-12-26, tested.
- **Fixed:** the audit checks in `assurance` read a figure sent as text as 0. It is read now, and an unreadable one is refused. Corrected on 2026-12-26, tested.
- **Fixed:** three answers in `assurance` said more than was checked: the going concern check always had the date 2024-06-30, the audit committee always
  passed, and a company to buy that sent no figures was called profitable. The date is today's or the caller's, and the other two say what was not
  checked or not sent. Corrected on 2026-12-26, tested.
- **Decided by the owner on 2026-12-26:** all design documents are approved. "Proposed" and "not approved" in a page now read "approved". Choices a page
  leaves open, and the points marked "Open, for the owner" here, still need an answer. The fifteen files for rates of change, matrices and finding the best
  answer (`common/src/numeric`) are built and tested; no calculator uses them yet.
- **Fixed:** the yearly budget always answered assets of 1,000,000, equity of 600,000 and a stock of 1,000 units. They are the caller's figures now, or
  null and named in `not_sent`. Corrected on 2026-12-26 as the owner decided, tested.
- **Fixed:** the cash budget counted the amount of a quarter in each of its three months. It is spread over them, to the cent. Same date, tested.
- **Fixed:** the tax calculator (`tax/src/service.rs`) charged 25% in a country it does not know, counted a year more than once when setting tax aside,
  swapped the two deferred tax balances, and always said `filed`. It asks for the rate, sets aside the tax on each period's own income, needs the type
  of a temporary difference, and says `filed` only with the date. Same date, tested. Programs that call these addresses have to send `tax_rate`,
  `type` and `filed_date`.
- **Fixed:** preparing a tax return (`returns.rs`) used 25% for every country, and the simple company tax (`statutory.rs`) when no rate was sent. Both ask
  for the rate. Corrected on 2026-12-26 as the owner decided, tested. Programs that call these addresses have to send `tax_rate`.
- **Open, for the owner:** VAT is 15%, and withholding tax 10% for Zimbabwe and 15% elsewhere, in `corporate.rs`. Nothing uses it yet.
- **Fixed:** the check of prices between related companies compared with 0 when there was nothing to compare with. It says so now. Same date, tested.
- **Fixed:** in the cash budget, an amount without a quarter was left out without a word. It is refused by name. The most to be borrowed is that of all
  months together, and no longer that of one month. Same date, tested.
- **Fixed:** market risk (`calculations/market_risk`). The daily loss of an option used the wrong point of the curve, and the wrong sign for a put. The
  range around a default rate was always that of 95% or 99%, whatever was asked. A risk indicator without a value was green, and an unreadable loss
  counted as 0. Corrected on 2026-12-26, tested. `treasury_fx/src/options.rs` had the first fault too, and uses the same calculator now.
- **Fixed:** treasury and currencies (`calculations/treasury_fx`). Many answers were invented or the wrong way round. A discount was taken when it was bad and
  left when it was good. The bank balance of a reconciliation was the book balance plus 500. Foreign stock and buildings were translated at the wrong rate.
  A swap that pays the fixed rate was valued as one that receives it. Rent was left out of the cash forecast. Every company had the same liquidity gap, a
  yield of 5% and a compliance rate of 0.95. The date of an exchange rate was not looked at. Each page has its own list. Corrected on 2026-12-26, tested.
- **Changed for outside callers:** these addresses need more figures now, and answer null or refuse without them. `treasury-analytics`:
  `investment_income`. `interest-rate-hedging-analyze`: `ebitda`. `cross-currency-swap-value`: the rate of each pair. `payment-optimization` can take
  `cost_of_money`. Twelve calculators that had no address have one, such as `cash-optimization`; each page names it.
- **Fixed:** payroll sums (`calculations/equity_payroll`). American taxes came off everyone's pay, and a rate nobody sent was filled in: PAYE 25%, NSSA 3%,
  pension 5%, and 7% and 3% from the employer. Corrected on 2026-12-26, tested.
- **Fixed:** partners (`domains/partnerships/src/changes.rs`). The entry of a leaver who was paid goodwill had unequal sides, and the goodwill a newcomer paid
  lowered the goodwill account. Both now move the partners' capitals. Corrected on 2026-12-26, tested. Changes saved before are not repaired.
- **Fixed:** a pension plan that earned more than expected showed a larger loss, and one that earned nothing was given the expected return. The rate of interest
  agreed for one partner was ignored. Share capital was always 1 a share. Corrected on 2026-12-26, tested.
- **Changed for outside callers:** `payroll-accounting-process` needs `paye_rate` or `paye`, `nassa_rate`, `pension_rate`, `employer_pension_rate` and
  `employer_nassa_rate`; sharing a profit needs `interest_rate_on_capital`; goodwill needs `rate` and `years`. `payroll-run` and `payroll-taxes` are new.
- **Moved:** seven files of `equity_payroll` were second copies. Partners' sums and pensions are in `group_accounting`, earnings per share in
  `ratios_statements`, partner changes in the partnerships domain and shares in the equity domain. The page of each file says where.
- **Fixed:** figures nobody had sent, in `ratios_statements`. A financial plan made up sales of 10,000,000 growing by a tenth with costs of 70%; a
  company without a market value was worth three times its equity; earlier cash returns were nine tenths of this year's; every industry had the
  same averages; every forecast was the last figure and 2%. Now the caller sends them, or the answer names them in `missing_figures`. 2026-12-26,
  tested.
- **Fixed:** in the same crate, other income was left out of the profit; what was paid back of a loan was added to the loan; options made a loss
  for each share smaller. In the app, the current ratio only counted accounts with the word "current" in their name, so it was mostly zero.
- **Changed for outside callers:** `financial-planning-plan`, `croic`, `eva`, `du-pont` and `asset-turnover` need the figures their pages name. Ten
  addresses are new: `income-statement-prepare`, four of `working-capital` and five of `comparative-statements`.
- **Moved:** `ratios.rs`, `trading_account.rs` and `ledger_controls.rs` of `ratios_statements` were second copies. Their pages say where the sums are.
- **Fixed:** what a company is worth, in `capital_valuation`. A way that gave no value counted as a value of nothing, so a company without similar
  ones was worth too little; valuing by dividends always took a return of 12% and a growth of 5%; cash was left out of the comparison. The tactical
  part of an investor who is not aggressive was a hundred times too low. Corrected on 2026-12-26 as the owner decided, tested.
- **Fixed:** in the same crate, the loans of a purchase left 15% of the debt in no line, and the rate of return was the nearest whole step, or no
  rate of return at all. There is one search for it now, `capital_valuation/src/irr.rs`. A loss was given as -0.50 at `/internal-rate-return`, and
  is -50.00 now. A capital budget kept no limit. Corrected on 2026-12-26, tested.
- **Changed for outside callers:** `capital_valuation` answers amounts and rates as text, and so do `/npv` and `/irr`. The dividends need
  `required_return` and `dividend_growth_rate`; financing a purchase needs `tax_rate` and `target_ebitda`; a merger needs `exit_values`; a portfolio needs
  the `returns` of its assets. What is not sent is named in `missing_figures`. Ten addresses are new: `capital-budgeting-analyze`,
  `risk-return-analyze` and eight of `time-value`.
- **Moved:** `dcf.rs` and `payback.rs` of `capital_valuation` were second copies of `domains/finance`, and its disposal one of
  `group_accounting::divestiture`. The list `queued.rs` was done. Their pages say where the sums are.
- **Open, for the owner:** fixed figures in `capital_valuation`: the weights 4, 4 and 2 and the range of a value; the parts of an investor's profile, and
  the tactical part, which comes to 105 or 95 hundredths; the second loan of a purchase, 25 parts to 60 and 3% dearer; 4,000 points
  for each point of strategy, and a million of worth for each point of the financial score, whatever the currency; joining costs a tenth higher and gains
  worth three quarters. A gain that comes back every year counts for one year.
- **Fixed:** three rules in `cost_accounting`. The fixed costs an order adds were left out of the advice, so an order that lost 1,800 was accepted. First
  in, first out, the money spent on goods begun before was lost. What is sold below its cost was a low risk. Corrected on 2026-12-27 as the owner
  decided, tested.
- **Fixed:** in the same crate, a product that loses money was put in the production plan; the cost of one unit by activities was a number of times;
  items called `material` or `labor` were left out of the prime cost without a word; the rate for the cost over a lifetime was not used; and the
  shares of an overhead could miss a cent. Corrected on 2026-12-27, tested.
- **Changed for outside callers:** `cost_accounting` answers amounts as text, and refuses a question without a figure it needs, where it took zero.
  The margin of a job is text. `throughput-accounting-analyze` needs its minutes and `order-acceptance-one-time-order` needs `has_spare_capacity`.
  Eighteen addresses are new: fourteen in `cost_accounting` and four in `variance`.
- **Moved:** `absorption.rs`, `labour_variance.rs`, `overhead.rs` and `target_costing.rs` of `cost_accounting` were second copies, and `wire.rs` was
  taken apart. Their pages say where the sums are.
- **Open, for the owner:** a target cost is feasible when no more than 30 hundredths of the cost has to go, and the margin of safety is a low risk
  from 20 hundredths and a medium one from 10. Making and buying at the same cost gives the advice to buy.
- **Open, for the owner:** the score of `ratio-analysis-ratios` and the health of `financial-statements-prepare` are made of fixed weights that come
  from no standard.
- **Open, for the owner:** when an invoice is sold, `net_to_company` takes off the fee and not the discount, which is only in the cost.
- **Open, for the owner:** when a partnership makes a loss, the design says not to charge it to the partners. Their capitals are then too high by
  `loss_not_shared`. Most partnerships share a loss as they share a profit.
- **Open, for the owner:** a buyout adds `loan_to_partner` to what the leaver is owed. A loan the partner took from the business would have to come off.
- **Fixed:** the accounting standards (`calculations/ifrs`). Every lease payment was 30% interest with 100000 left; the value of a staff option did not
  have its price; a contract measured by delivery was half done unless its name had "units" in it; a derivative stayed at cost; every fair value had gone
  up by 2%; every charge for staff shares was two years; every contract had a chance of 0.95 to be paid; and the interim report was the same for every
  company. Corrected on 2026-12-26, tested; the page of each file has the whole list. The two saved answers of the old service that changed say so in
  `corrected`.
- **Changed for outside callers:** `ifrs` answers amounts as text. A lease payment needs `lease_liability`, `discount_rate` and `payment_frequency`; a grant
  its `grant_date`; a doubtful debt `lifetime_pd` or `maturity_date`; an asset at fair value its `fair_value`; an age of what customers owe its loss
  rate; a changed contract `remaining_goods_distinct`; and a right to buy later `years_to_exercise`. A provision nobody judged is not booked. Leases in full
  and the interim report have addresses, six in all.
- **Moved:** the report on segments and the interim figures from `ratios_statements` to `ifrs`, with the same addresses, so each has one place.
- **Open, for the owner:** a hedge is taken to work above 0.8 and to work well above 0.9; the standard has no fixed limits.
- **Fixed:** the reports (`calculations/reporting`). Every hour of a project cost 75, every company had the same rating of three agencies, and every forecast
  was 92.5% right. A cost above its budget was favourable, a company without interest had broken its loan conditions, a large exposure nobody sent was
  within its limit, a price that could not be read was billed at nothing, and an annual report was due before its year had ended. Corrected on 2026-12-26,
  tested. The four saved answers of the old service that changed say so in `corrected`, with the old figures.
- **Changed for outside callers:** `reporting` answers amounts as text. `labor_rate`, `available_hours`, `markup`, `spent`, `agency_ratings`,
  `revenue_forecast` and `industry_benchmark` are needed for the figures that use them, and an XBRL concept needs its value. Six reports that had no
  address have one.
- **Open, for the owner:** the filings on related parties, money laundering and foreign money are only checked for having any figures.
- **Fixed:** the advisers (`calculations/advisory`). Every fund earned 8%, the disclosure of directors' pay was compared with itself, and an unreadable amount
  of a household counted as zero. The app sends how often an income comes, and it was not looked at: the income of a year counted in each month. A company
  with a loss met the conditions of its loan, a control nobody tested was effective, and a contract without an estimate was taken as finished. Each page has
  its own list. Corrected on 2026-12-26, tested.
- **Changed for outside callers:** `advisory` answers amounts as text. `fund_return`, `tracking_error`, the `duration` of each item and `employee_count` are
  needed for the figures that use them, and `sample_size` for a test of an account. Thirteen calculators that had no address have one.
- **Open, for the owner:** in `advisory`, all dealings with a subsidiary count as revenue, a loan as well; an account is qualified from a tenth of the
  threshold; and a dealing matters from 1,000,000, whatever the size of the company.
- **Open, for the owner:** fixed figures in `treasury_fx`: a hedge costs 10% of the swing, or 15% for goods; new debt costs 5% plus the slope; money costs 20%
  unless sent; the funding ratio of a bank takes 95% of its debts and half of its assets.
- **Fixed:** four rules in market risk. Operational capital is no longer multiplied by 12.5; that figure is answered as risk-weighted assets. Value at
  risk uses the correlation that is sent. CET1 needs its own figure, `cet1_capital`. The return on a loan needs its `margin`, and is null without it.
  Corrected on 2026-12-26 as the owner decided, tested.
- **Decided by the owner on 2026-12-26:** where many small pages describe one job, they are built as one program file. Every rule is kept, no page is
  deleted, and each page says where it was built.
- **Open:** `rolling_forecast` (`budgeting/src/budget.rs`) starts from sales of 1,000,000 whatever the company; nothing uses it yet.
- **Fixed:** a figure sent as text was put in an XBRL filing as 0. It is read now, and an unreadable one is refused. Corrected on 2026-12-26, with a test.
- **Open:** many calculators still work in floats, so an answer longer than about fifteen digits can be wrong at the end. They are
  spread over `domains` and the kernel. Assets, budgeting and treasury in `domains` were finished on 2026-12-27. The asset register, the sales and
  purchases reconciliations, expenses, the revaluation reserve and the check that an entry balances were moved to decimals on 2026-12-26. So were all of
  `group_accounting`, `performance_measures`, `tax_reporting`, `variance`, `assurance`, `budgeting`, `tax`, `market_risk`, `treasury_fx`, `advisory`, `reporting`, `ifrs`, `equity_payroll`,
  `ratios_statements`, `capital_valuation` and `cost_accounting`, so all of `calculations` that works with money; these answer amounts as text. The
  rest move one file at a time, as step 6 of the build order in `rust/crates/common/COMMON-DESIGN.md`.
- **Fixed:** customer and supplier balances were added up from the newest 2,000 transactions of a Book only, and from a part of them when the request
  followed a page cursor. With 2,005 invoices of 1.00 the balance was 2,000.00. Both ledgers now read every transaction, through `Records::every`.
  Corrected on 2026-12-26, with tests.
- **Fixed:** both ledgers took the newest transaction for the oldest. A customer's last ten transactions were the first ten, a supplier was named from
  their oldest transaction, and transactions of one day were shown in reverse. Corrected on 2026-12-26, with tests.
- **Fixed:** an amount that cannot be read counted as zero in these balances. The answer is now an error that names the transaction, for that customer or
  supplier and for the totals. Others can still be opened. A transaction recorded without any amount still counts as zero, because both ledgers accept one.
- **Fixed:** a provision for doubtful debts made without entries was recorded as 0.00, whatever had been worked out. Two customers owing 1,250.00, long
  overdue, now give 937.50. Provisions recorded this way before 2026-12-26 are still 0.00 in the Book and have to be made again. Tested.
- **Fixed:** these also added up a part of the records only, and now read all of them: what customers and suppliers owe by age, the ledgers of customers,
  suppliers and assets, both provisions, bad debts, petty cash, the summaries of assets, disposals and control account errors, and the cash book when a
  bank statement is matched. In the same places an amount that cannot be read is an error now; it counted as zero. Tested, except where a page says not.
- **Fixed:** two bank amounts that could not be read were both zero, and so matched each other. Now an error. Tested.
- **Changed for outside callers:** the summary of expense claims counted 100 claims unless told otherwise. It now counts all of them; with a `limit` it
  counts that page, as before.
- **Fixed:** the general ledger was read from the newest 4,000 entries of a Book only. The trial balance, the statements, the tax reports, the exchange
  report and account balances were wrong for a larger Book: 4,005 entries of 1.00 gave 4,000.00. An account used only by older entries could be deleted.
  Every entry is read now. Tested on the store the app uses. The test store ignored the limit, which is why no test had shown this; it obeys it now.
- **Fixed:** the comparison of a bank statement with the ledger (`accounting/src/bookkeeping.rs`) read entries without their lines, so the balance in the
  books was always 0.00. Comparisons saved before 2026-12-26 keep the wrong figures and have to be made again. Tested.
- **Fixed:** the audit report and the check on changed events saw the newest 500 events only. Tested.
- **Fixed:** some 30 more functions that add up read every record now, among them the cash book, tax due, equity, personal money and the till.
- **Open:** a report on a Book with very many entries takes longer, because everything is read each time. Balances kept up to date would solve that; that
  belongs to `ledger-core`, the next part.
- **Fixed:** alerts, events and notifications counted, or sent to, the newest 500 or 1,000 only. Marking all notifications as read left older ones
  unread. All are read now. Tested.
- **Fixed:** 227 places in `rust/crates` and `rust/apps` read a fixed number of records and then searched them or added them up, among them the chart
  ledger services reads, costing, compliance, equity, the worker's rules and checking that an organization's name is free. They read every record now.
  Corrected on 2027-01-01. Listings that a person reads a page at a time keep their page, and a cursor still walks past it.
- **Fixed:** an unreadable amount counted as zero in budgeting, personal money, investments, trade finance, partnerships, tax returns, leave, donors and
  cost splitting. It is an error now. A tax band with an unreadable limit was taken for the top band, and a discount with an unreadable minimum
  was given on every invoice. Corrected on 2026-12-26, partly tested; each page says which.
- **Fixed:** the stock valuation calculator took an amount sent as text, such as `"12.50"`, for zero. Corrected on 2026-12-26, with a test.
- **Open:** on purpose or for want of a rule, an unreadable figure still counts as zero in the size band of a non-profit organisation. In budget scenarios
  (`scenario_modeling.rs`) a word counts for nothing, and digits that cannot be read are refused since 2026-12-27.
- **Fixed:** double-declining depreciation charged the first year's amount every year, up to twice the cost. It is worked out on what is left now, and a list
  of assets, one asset and the live calculator use the same rules. A written-off asset still took its yearly amount in `fixed-assets`, and only the first ten
  assets had a line. Corrected on 2026-12-27, tested.
- **Fixed:** investment property. How far a value can be relied on was guessed from its size; gains went to other comprehensive income in place of profit or
  loss; by cost, every property was two years old and sold for a tenth above its cost. Corrected on 2026-12-27, tested.
- **Fixed:** animals and crops had invented prices, 5,000 for a mature animal, and their growth was left out of the profit. The price and the cost of selling have to
  be sent now. Same date, tested.
- **Fixed:** budgets. In a scenario costs moved by a tenth whatever the business. An account without an actual was taken to have spent 95 percent. More sales than
  planned was unfavourable. Spending without a budget was on track. Every company had the same two causes for a variance. A forecast started from all periods
  added together, and the rolling forecast from sales of a million. Other income was left out of the profit. Same date, tested.
- **Fixed:** a loan schedule could be a cent out in the end, and a treasury that had never been checked had a perfect score. Same date, tested.
- **Changed for outside callers:** these addresses need more figures now, and answer amounts as text. Investment property: `fair_value_level`,
  `accumulated_depreciation`, `disposal_proceeds` when sold, `operating_expenses_annual`. Animals and crops: `market_price_per_unit`,
  `costs_to_sell_percentage`, `adjustment_factor`. `scenario-budget`: `worst_case_expense_multiplier` and `best_case_expense_multiplier`. `profit-loss`:
  `tax_rate`. Forecasts: `growth_rates.default`; the rolling one `base_revenue`, `base_expenses`, `revenue_growth`, `expense_growth`, `revenue_change` and
  `expense_change`. Goodwill: the value its test method uses.
- **Moved:** the stock calculator in `domains/assets` was a second copy that nothing used. The other one, in `performance_measures`, stays.
- **Open, for the owner:** a cost pool that names no basis is shared in equal parts. Pools saved before 2026-12-27 as `headcount` were shared in equal parts by
  mistake; run again, they now need the headcount of every department, and until then nothing is shared.
- **Known limit:** cost pools run before 2026-12-27 have no saved results, because each run deleted its own. The pools are still there and can be run again.
- **Open, for the owner:** an audit sample by value never has fewer than thirty items, a fixed figure from the earlier service.
- **Open, for the owner:** an asset by declining balance that never comes down to its salvage value within its life keeps the rest on the books, here and in the
  register. Some companies change to straight line for the last years.
- **Open, for the owner:** fixed figures that stay: `fixed-assets` takes a tenth of the cost for replacement, three tenths of the budget for growth and 70 percent
  written off as the line for renewal; a forecast has a band of a tenth either way; a budget is on track within 5 percent; the scenario risk is never high.
- **Fixed:** the group accounts made up figures: the parent's own accounts, anything a company did not send, the cash flow, the split into long and
  short term, goodwill on a purchase, and the currency adjustment; and its validation always said passed. Every figure comes from the caller now. A
  missing one is `null` and named in `missing_figures`. There were two copies; there is one now, in `group_accounting`. Corrected on 2026-12-26, with
  tests. Programs outside this repository that call these addresses must send the parent's figures and read amounts as text.
- **Fixed:** the outside owners' share in the group accounts was too small: an average percentage of a profit already reduced to the group's share. Each
  company's outside owners now have their own percentage of its whole profit and equity, as the owner decided on 2026-12-26. Reported figures change.
  Percentages that do not add up to 100 are refused. Tested.
- **Fixed:** in the group accounts only the group's share of a company's revenue counted, while its assets counted in full. All of it counts now, as the owner
  decided on 2026-12-26. Tested.
- **Fixed:** a refund to a customer lowered what they owe; it now raises it, as the owner decided on 2026-12-26. Balances of customers with a refund
  change. The control accounts of customers and suppliers leave refunds out no longer, so the reconciliations agree. Tested.
- **Fixed:** a refund from a supplier lowered what is owed to them; it now raises it, as the owner decided on 2026-12-26. After paying 120 on a bill of 100
  the balance is -20, and getting 20 back gives 0. The payment plan opens a bill again when its payment is refunded. Balances with such a refund change.
  The app refused such a refund; it accepts it now. Tested.
- **Changed for outside callers:** the till summary, the till metrics and the GraphQL `convert_currency` answer now send amounts as text, such
  as `"150.50"`, where they sent a JSON number. A JSON number cannot be relied on to keep a long amount. The app does not read these answers.
- **Fixed:** `Money::allocate` in `rust/crates/common/src/money.rs` never returned for ordinary amounts such as 200.00 over twelve months.
  Prepayments, exchange settlement, cost apportionment and revenue all call it. Corrected on 2026-12-26, with tests.
- **Fixed:** when a foreign-currency bill was paid in parts, the cleared parts could differ from the bill by a cent. The engine now takes each
  part as the fall in what is still owed, from one calculation in `domains/accounting/src/fx_balances.rs`, and the app sends what was already paid.
  Corrected on 2026-12-26, with tests. Entries posted before then are not changed. A caller that leaves out `units_already_paid` can still be a
  cent out.
- **Fixed:** `rust/crates/platform/identity/src/mfa.rs`, behind `/mfa` and `/mfa-auth`, took any six digits as a valid code. It now accepts only
  what the person's authenticator app shows, once each, by the server's clock, and stops for 15 minutes after five wrong codes. The same file
  also mixed up the members of a shared Book and drew secrets from the clock; both are corrected. Corrected on 2026-12-26, with tests. Anyone
  enrolled through those addresses before then must enrol again. The app's own sign-in uses `/identity` and already checked codes properly.
- **Fixed:** automatic monthly depreciation never reached the accounts, and the month was then closed over it, so profit was overstated. The rule now
  posts the charge, and automatic closing waits for it. Corrected on 2026-12-26, with tests. Months already closed this way are not repaired: the
  owner reopens the month, posts its depreciation and closes it again.
- **Fixed:** the sign-in route `/identity/users/login/verify-mfa` did not count wrong codes, so someone who already had a person's password could keep
  guessing. Five wrong codes now stop the checking for 15 minutes. A sent code works once, not three times. Corrected on 2026-12-26, with tests.
- **Fixed:** a Book that is not a business had no accounts for depreciation, so it could not be posted. The first posting now opens the two accounts
  and marks them provisional. Corrected on 2026-12-26, with tests.
- **Fixed:** when the worker was off for more than a month, the months between were neither charged nor closed. They are now made up in order.
  Corrected on 2026-12-26, with tests.
- **Fixed:** a crash between lowering an asset's value and recording the charge could charge that month twice. Both are now one write, and so is a
  disposal. Corrected on 2026-12-26, with tests.
- **Fixed:** moving a store, or restoring its dump, reported success but left out about 60 kinds of record, among them Books, leave balances, benefit
  plans and documents. A move now carries every kind or refuses and names what it does not know. Corrected on 2026-12-26, with tests. A move made
  earlier is not repaired: what it left out is still in the old store, or in `store.json.migrated` on a device.
- **Fixed:** leave entered twice with the same date, or with none, carried the first balance forward and not the last. Corrected on 2026-12-26 in
  `rust/crates/domains/payroll/src/benefits.rs`, with tests.
- **Fixed:** a person's account and a ledger account were stored under one label, `Account`, and signing in read the newest 100,000 of both together,
  so on a server with very many Books an older person could stop being found. A person is a `Person` now, moved there when the store opens, and signing
  in and registering read every person. Corrected on 2027-01-01, with tests on every store.
- **Fixed:** the app's payroll screen took tax and contributions off at rates nobody chose: PAYE 25%, NSSA 3% and pension 5%, and 7% and 3% from the
  employer. It now uses the pay runs, which take off only what was entered. Corrected on 2026-12-26, with tests. Months posted earlier keep those
  rates and are not changed.
- **Fixed:** the calculator behind `/calc/payroll-accounting-process` filled those rates in too. It asks for them now. Corrected on 2026-12-26, with tests.
- **Fixed:** the stores used in tests listed records in another order than the databases, which hid these faults. Two discounts on one invoice came off
  in the reverse of the order they were declared, so the total could differ. The profit margin came out blank. The newest reports, delivery logs and
  benchmark results were left off long lists, and a company's last appropriation was its first. Corrected on 2026-12-26, with tests. Invoices already
  raised are not changed.
- **Fixed:** a short amount such as `1e-8000000` was accepted, and adding one to it kept the engine busy for seconds; a larger exponent could stop
  it. An exponent may now add at most 100,000 zeros. Digits written out in full are not limited. Corrected on 2026-12-26 in
  `rust/crates/common/src/money.rs`, with tests.
- **Fixed:** dates were compared as text, so a period sent as `2026-11-01T00:00:00.000` left out the entries of the first of November, and an entry
  with a time on the last day was left out as well. `on_or_after` and `on_or_before` in `rust/crates/common/src/dates.rs` compare whole days, and the
  filters of accounting, banking, treasury, non-profits and documents use them. Corrected on 2026-12-27, with tests.
- **Fixed:** the entry that closes a year is dated in the next year, and that year's profit statement counted it as trading. Corrected on 2026-12-27,
  with tests. The closing taken back before that date was saved as a manual entry and still counts.
- **Fixed:** the app's budget comparison sent nothing spent for every line. Corrected on 2026-12-27, with tests.
- **Fixed:** a sign-in code by text message or email was sent to nobody and written into the audit record. It now goes through a message gateway the operator
  sets up, and is in no record. Corrected on 2026-12-27, with tests.
- **Fixed:** a session alone could replace a second factor without a code from it. It has to be turned off first. Corrected on 2026-12-27, with tests.
- **Fixed:** many calculators read a figure that was not sent as zero, so a company sold without a price was a loss. They refuse it by name now. Governance took
  five years for a tenure nobody sent, and going concern took 0.5 for cash over a debt that was not there; both are null. Corrected on 2026-12-27, with tests.
- **Fixed:** 31 February was read as 3 March, and a clock such as `09:xx` as nine o'clock. Corrected on 2026-12-27, with tests.
- **Decided from the design:** the older names in `common`, such as `sha256_hex` and `day_of`, stay as short forms (`COMMON-DESIGN.md`, 43.1). What was wrong
  behind them is corrected, and a test holds each to its successor. This closes step 6 of the build order.
- **Decided by the owner on 2026-12-27:** new identifiers use the random numbers of the operating system, through the library `getrandom`. A stored
  record's id still begins with the time and a count, because the ledger puts entries of one second in order by it. Identifiers that exist stay.
- **Fixed:** the sync server made the secret that signs its tokens from the clock, so it could be worked out. It is now random, and a secret made the old
  way is replaced at the next start; everybody then signs in again. A secret the owner set is never replaced. Corrected on 2026-12-27, with a test.
- **Fixed:** the app showed an amount it could not read as 0.00, and added such an amount into totals as nothing. It is now "unreadable" everywhere, and no
  comparison is made with it. Corrected on 2026-12-27, with tests.
- **Fixed:** the GraphQL address answered sample rows and changed nothing. It now works on the caller's Book. Corrected on 2026-12-27, with tests.
- **Open, for the owner:** GraphQL `create_transaction` is refused, because the engine keeps no record of that kind. It described a transfer between two people
  with a fraud score. It can be removed, or built when payments between people are.
- **Open, for the owner:** which phone and mail provider the message gateway uses. Until one is set up only an authenticator app works, and a password reset code
  is still written to the audit record.

## The two halves of a design

Eighteen parts have a `RECONCILED-REQUIREMENTS.md` beside their master design. Putting both in one place lost nothing, but did not prove
that they agree.

| Part | State |
| --- | --- |
| [ledger-core](../../rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) | Harmonised 2026-12-26. One layout of 589 Rust files, each with a specification |
| [common](../../rust/crates/common/COMMON-DESIGN.md) | Harmonised 2026-12-26, including the rules shared by all specialists |
| The sixteen specialists under `rust/crates/common/` | Harmonised 2026-12-26. Every requirement has a home. Most of their file specifications are still the shared template, so check each one before building from it |
| [identity](../../rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md), two designs | Harmonised 2026-12-26. All 444 files that only the earlier design named have a home. Its JSON schemas still need their fields |

In a harmonised design the last section, "How the two halves fit together", settles every difference found and lists what is open. The
comparison covered layouts, decisions, interfaces and controlling rules. The long traceability registers were matched by script, not read
line by line. The 300 OVL findings in the [reconciliation register](MASTER-ARCHITECTURAL-RECONCILIATION.md) are still marked pending.

Of the 119 file and directory contracts merged from the design overlay, only 32 describe source that has not changed since. Check
what the others say about existing behaviour against the code before relying on it.

## Missing file specifications

| Area | Named files with no specification |
| --- | --- |
| `rust/crates/domains/payroll` | 1,144 |
| `rust/xtask` | 1,127 |
| `rust/apps/worker` | 732 |
| `rust/tests` | 707 |
| `rust/apps/store-move` | 558 |
| `rust/crates/platform/access-control` | 266 |
| `rust/crates/kernel/ledger-services` | 70 |
| 43 other areas | 943 |

`rust/crates/application` had 1,283 and now has none. 84 pages specify 1,220 files, `mod.rs` files included; 41 overlapping files and 22 from an early sketch are mapped
to the file that does their job. The list is at the end of `APPLICATION-DESIGN.md`.

The first count skipped directory trees that start at a module folder instead of `src/`, which hid 4,880 files. The new figure is still
approximate, because masters draw their trees in different ways.

These were left as gaps. `AGENTS.md` forbids manufacturing documents to raise a completion percentage.

In the other direction, about 2,370 specifications describe a file that no master tree names, chiefly in trade (1,208) and
ledger-services (709). All of ledger-core's are named; the earlier figure of 502 came from the same counting fault. For trade, the part of the tree sampled lists directories without their files.

## Conventions an implementer needs

- **One page may specify several files.** A page with a "Files" or "File" table covers every file in it, and those files have no page of their
  own. `AGENTS.md` section 16 allows this when the files form one piece of work. Look in the folder's `mod.rs.md` first.
- **"Do not create this Rust file"** at the top of a specification means another file does the job. The page links to it.
- **`module-requirements.rs.md` specifies `requirements.rs`.** The safety gate rejects any file whose name starts with
  `requirements` and does not end in `.rs`, so 45 specifications carry a prefix. Create the Rust file under the name the
  master gives. Do not rename the specification.
- **`foo.rs` becoming `foo/mod.rs`.** 157 specifications sit beside an existing `foo.rs` and cite the master's
  `foo/mod.rs`. Move the file; never keep both, because Rust rejects the pair.
- **A `mod.rs` with no specification** declares exactly the files its master lists in that directory and holds no logic. This covers
  the `mod.rs` files without one. A `mod.rs` that needs logic needs a specification first.
- **`Verified commit` lines are history.** They name the commit an author read, not the current state.

## Corrected in this pass

- 196 specifications cited a master line that declares something else. They now cite the right line.
- 809 specifications sat under a module their master does not give them to. They moved to the master's path, and the
  module lists they left were updated. A few still use the old module's name in prose; the path and master are correct.
- Six monetization specifications described a second copy of an existing target. Each now points to the authoritative one.
- Crate-root specifications were written for `public_finance` and `internationalisation`.
- The two `reassessment` specifications in domain identity, which Rust could not have built side by side, are now one.
- The Compose design states that ADR-007 governs its database, and `REPORT.md` is marked historical.
- `docs/reconciliation/`, `docs/design/` and `docs/trust-ci/` no longer exist. Their 600 files were moved or merged to one place per part;
  [the move table](../../rust/crates/common/docs/MOVED-FILES.md) lists every one, and the merge was checked line by line.
- Chat-tool residue was removed from 97 designs and 290 tracking parameters were removed from links.

## Known and left alone

- **Two decimals in other domains.** About a hundred places in finance, assets, costing, treasury, taxation, budgeting, payments and nonprofit still round
  to two decimals, and several take a record without a currency for dollars. They are wrong for a Book in yen or dinars. Each is corrected in the
  roadmap phase of its domain.
- **Changing the currency of a Book that has entries: decided by the owner on 2026-12-27.** It is allowed at any time and the original entries do not
  change. Built in `rust/crates/domains/accounting/src/foreign_currency/functional_currency.rs`. Assets, stock adjustments, budgets, pay runs,
  petty cash and prepaid months follow it too (`rust/crates/platform/books/src/configuration/figures.rs`). Not covered yet: records in the other
  parts that hold an amount without a currency (shares, receivables and payables registers, costing, treasury, taxation, partnerships, non-profit) are
  still read as the present money; forecasts and scenario models do not say whether a figure is money; what a customer or supplier owes in the
  old money is turned once and is not revalued as foreign money afterwards; Books with a protected journal cannot change their money.
- **Decided by the owner on 2026-12-27:** when a total is rounded because it is paid in cash, as in Canada to five cents, the difference goes to the account
  "Cash Rounding Differences". The app has no field for it yet.
- **Decided by the owner on 2026-12-27:** a financial year may start on any day of a month, not only on the 1st.
- **Known limits of time zones and calendars, 2026-12-27:** the zone decides "today" in the accounting services, the automatic rules and the days the
  engine works out itself. Pages of the app that send a day themselves still send the day of the device. Rules that repeat after a number of seconds go by
  universal time. The Saudi calendar is known until May 2029, because two sources disagree after that. Chinese and other calendars that need published
  tables are not there.
- **Open, for the owner:** whether a new Book has to say its time zone when it is opened. Today it may leave it out, and then has universal time.
- **Known limits of working days, 2026-12-27:** half days and opening hours are not kept. A holiday that is taken away is gone from past years
  as well; to stop one, give it a last year, which the engine takes and the app does not ask yet. Only the due date of an invoice uses working days so far; pay days,
  bills and reminders do not.
- **Known limits of what comes back by itself, 2026-12-27:** only entries in the journal come back, not invoices to customers or bills from suppliers.
  The form in the app takes one amount and two accounts. A Book with a protected journal cannot have them yet. An amount that changes, such as rent that
  goes up, is stopped and written down again.
- **Known limits of counting days, 2026-12-27:** debentures, bank deposits and household debts keep their own way of counting and do not ask for one yet.
  The calculator for interest has no page in the app. A year of 252 working days is in the calendar, and the calculator does not offer it.
- **Open, for the owner:** which official lists of public holidays Vimbai should offer, if any. Until then each business writes down its own.
- **Known limits of the financial year, 2026-12-27:** years of whole weeks cannot be chosen yet. Charges for a month, such as depreciation, pay and prepaid
  costs, stay with calendar months and are dated on the last day of the month, also when the Book's own months run from the 15th to the 14th. The longest year a country allows is not checked. The settings `fiscal_year_end` (accounting standards) and
  `financial_year_end` (company accounting) are free text and are not connected to the Book's financial year yet.
- **Found on 2026-12-27, for phase Audit:** an audit plan (`plan_audit` in `rust/crates/domains/audit/src/compliance.rs`) answers with entities, places, staff,
  hours and dates that nobody entered, such as "Entity_1" and a start on 1 January. They have to come from the Book or be shown as missing.
- **Open, for the owner:** who may sign a newer list of currencies for every installation. Until then a list is a file that whoever runs the engine puts there.
- **Open, for the owner:** whether to ask for permission to use the official ISO 4217 list. Until then Vimbai keeps its own table.
- **Open, for the owner:** which source of country, territory and subdivision data Vimbai uses, and its licence. Until then Jurisdiction keeps Vimbai's own
  table of 244 places and the changes its users meet, and holds no authorities, unions or subdivisions.
- **Known limits of the places a Book is in, 2026-12-28:** taxes do not yet say which place they are for, so a Book's taxes in force are shown beside its
  places, not matched to them. Nothing else in the engine reads the places yet.
- **Open, for the owner:** which Unicode and CLDR version and library Vimbai uses for languages. Until then Internationalisation keeps its own table
  of English, French, Portuguese and Spanish, and the translations were written without a native speaker's review.
- **Known limits of the app's languages, 2026-12-28:** the home page and the list of services are translated; the words inside each page, the engine's own
  messages and dates are still English. Amounts written through `context.amount` keep every digit; pages that write amounts themselves have not moved to it yet.
- **Open, for the owner:** which accounting standards and editions Vimbai ships, and which country adopted which, from which source. Only the IFRS for
  SMEs Accounting Standard is held, by reference. The older catalogue of fourteen standards at `/standards` has dates nobody has checked and is kept apart
  until it is.
- **Known limits of the standard on a report, 2026-12-29:** the reports served from a published snapshot do not carry it yet, and the cash flow statement
  does not name it.
- **Decided by the owner, 2026-12-29:** after a sale paid in instalments come leases, loans, employment and insurance, in that order; and when
  the terms change part-way, the person making the change chooses how the remaining instalments are reshaped. The choice is built.
- **Decided by the owner, 2027-01-01:** the ledger keeps six decimal places and refuses more, reverses an entry only whole, and uses format 1
  of the commitment bytes for new entries while the legacy formats stay verifiable.
- **Known limits of the ledger's new door, 2027-01-01:** Accounting stamps new entries under format 1 but keeps its own checks rather than
  posting through the door, because it does not store line identities, currencies per line or dimensions yet. Lines in the Book's own money
  are committed with no currency code. Checkpoints, proofs and the legacy chain's move into `integrity` are not built.
- **Known limits of what happened before it is posted, 2026-12-30:** nothing is posted from an event yet, and an event's counterparty is the name the
  Book writes. Kinds of event are a fixed list of six. A quantity in another unit than its order's is refused rather than converted.
- **Known limits of sales paid over time, 2026-12-29:** a sale's buyer is the name the Book writes, not yet a customer from "Everyone you bill"; nothing is
  invoiced or posted from the schedule, and what was paid is not matched to the instalments.
- **Open, for the owner:** which published classification schemes Vimbai may ship, such as ISIC or NACE, and from which source. Many are sold under
  licence, so none is bundled until the owner says so.
- **Known limits of a Book's groups of accounts, 2026-12-28:** the balance sheet and the profit and loss statement do not read the groups yet; they are
  read at `/accounting/account-groups`. A group's total is debits less credits, whatever kind of account it holds. A group cannot yet be changed from the app,
  only made, filled and removed; a rename or a move is at `/accounting/account-groups/change`.
- Sixteen masters still open with a "Worked for" line. Their SHA-256 is recorded by other
  files, so editing them would invalidate those records.
- 24 of the 227 hashes in `rust/crates/calculations/DESIGN-MANIFEST.json` no longer match. It is a data file, outside a
  documentation-only change.
- `regulatory/SHA256SUMS` does not match `IMPLEMENTATION-HANDOFF.md` or `REGULATORY-DESIGN.md`. It did not match before this work either.
- `infrastructure/compose/compose.yaml` still starts Neo4j, against ADR-007. That is a configuration change.
