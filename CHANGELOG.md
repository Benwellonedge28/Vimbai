# Changelog

Notable changes, newest first. Format follows Keep a Changelog; versions follow semantic versioning.

## [Unreleased]

### Security

- The on-device runtime and the sync server let a token through for as long as its signature held, even after its session
  was ended, its password changed or its account switched off. Their gateway now asks the identity door whether the
  session is still open before it names the caller, and refuses when it is not or cannot be checked.
- A viewer or auditor of a Book could change it: the gate asked only whether the caller was a member. It now refuses every
  change from a role that only reads, while searches, comparisons and sums asked by POST still answer.
- Two sync cycles from one phone starting together could store the same entry several times. A Book now takes one push at a
  time, each entry is stored once by its id, and a device's work reaches the Book once however often it is sent.
- A sync push now answers each entry with the Book's receipt (its place and that it is committed), and names an entry id
  reused with other content as a conflict instead of counting it as already stored. The app marks as sent only what has a
  receipt. This is the first route to the ledger kernel's offline contracts.

### Added

- Reports prepared from the ledger (`POST /ifrs-reporting/reports/prepare`): each line adds up the posted lines of the
  accounts mapped to it and keeps the entries behind it, the report pins the policy editions and mappings it used, an
  unmapped account is listed and blocks approval, approval names the exact revision reviewed, and a translated report
  drills back to the same functional entries (`GET /ifrs-reporting/reports/{id}/lines/{line}`).
- A prepared report's published export (`GET /ifrs-reporting/reports/{id}/export`) names its framework, policy editions,
  exclusions, the compliance run it is filed with and its approval, and states that coverage is not yet validated by a
  checked fixture.
- Accounting policies are kept as numbered editions: a new policy no longer deletes the old one, and the edition in force
  on a date can be read (`GET /accounting-standards/organizations/{id}/policies/{area}/editions`).
- The rest of the accounting design, built page by page (`rust/crates/domains/accounting/src`): principles, reporting,
  standards, continuous accounting, assets, consolidation, the chart, foreign currency, reconciliation, the cashbook,
  revenue recognition, periods and year end, the ledger book, accruals, tax, cost, queries, opening balances, inventory,
  policies, receivables, bookkeeping, equity, fund accounting, time, payroll, expenses, corrections, subsidiary journals,
  governance, the shared vocabulary, reliability, the public sector, ports, payables, migration, dimensions, contracts,
  suspense, measures, progress, ageing and the Accounting error type. Each page has a module with its own test, and its
  design page says where it was built.
- One accounting engine for every kind of business. A producer the engine has never heard of states its facts through one
  contract, and the treatment is chosen by what happened, the Book's scope, the policy in force and the evidence, never by
  who sent it. Treatments are versioned packages that can be pinned for replay and retired without losing history. All
  twenty business profiles in the design, from farms to telecoms, pass through it as test data, and a test checks that the
  engine itself names no industry.
- Accounting across devices, branches and organisations: a proposal made offline, a synchronised fact, a committed posting
  and a certified statement are kept apart; readings pin their snapshot; a group result with an entity missing says it is
  incomplete; a cut-off node cannot turn on a new policy; recovery after a crash finds the ledger's receipt and posts
  nothing twice.
- Business facts and provider ports: every fact kind and stage from the accounting design (recognition, measurement,
  classification, corrections, duplicates, submission) and the approved ports for framework, rule, treatment and report
  providers.
- The Books design's own acceptance tests (`rust/crates/platform/books/tests`, 13 suites) and benchmarks
  (`rust/crates/platform/books/benches`, run with `cargo bench -p vimbai_books`). Each benchmark checks its answer before
  it times anything.

- The Books design, built page by page (`rust/crates/platform/books/src`): errors, foundation, Book types and the type
  registry, compatibility with older Books, the contracts Books holds other owners to, capabilities, configuration,
  lifecycle, membership, ownership, organisation, policies, components, provisioning, relationships, navigation,
  snapshots, the Book container, collections, backup, restoration, concurrency, resources, migration, retention,
  portability, security, synchronisation, recovery and verification. Each of the 490 pages has its code and tests (465
  tests) and an "As built" note. Opening a Book takes one of the six Book types; an older app's tier still opens one,
  which stays unresolved until someone approves its type, and a Business is never made a Company on its own.

- P21's proof: a Book is opened, trades for a month, closes it and is reported on through the engine, and the trial balance,
  profit and loss, balance sheet, cash flow and general ledger each agree with the entries and with each other
  (`rust/apps/api-server/tests/a_book_trades_closes_and_reports.rs`).

- Every address that holds a Book's records was checked against a signed-up person who is not a member of the Book: none answers them (`rust/apps/api-server/tests/every_address_refuses_a_stranger.rs`).

- P19 is built. By the owner's decision of 2027-01-02, the ledger modules no route calls yet are handed to the steps whose features call them (P20 and P21), which take them out of the dead-module exception as they route them. The dead-module scan now follows a module's calls into its own children.

- The whole ledger services design is built (704 source pages, 14 benches, 11 examples): reconciliation that leaves ties for a person, fourteen integrity checks with a grade earned only from mandatory checks over the whole Book, queries and pages over the posted journal, the Book as known on a day, document lifecycles marked posted only with the ledger's receipt, traces, corrections judged by the kernel's mirror rule, restore checks, and the rest.
- Seven routes open the ledger services to a Book: `GET /accounting/ledger/checks`, `GET /accounting/ledger/diagnostics`, `POST /accounting/ledger/query`, `GET /accounting/ledger/accounts/{account}/statement`, `GET /accounting/ledger/as-known`, `POST /accounting/ledger/reconcile` and `GET /accounting/ledger/entries/{entry}/trace`.

- A posting that needs an ordinary account the Book does not have opens it, marked provisional, instead of asking for an account
  number; a fact stated in words that name nothing opens a cost or kind of trade by those words, and its preview says so.
  A missing receivables, payables, tax, suspense, inventory, money or owners' account is refused, naming the setting to make.
- A provisional account's balance can be moved to another account by a posted transfer (`POST /accounting/accounts/reclassify`).
- People have a label of their own in the store. They shared one with ledger accounts, so signing in read both and could stop finding an older person
  on a very large server. Stores move them when they are opened.
- Everything that adds up or searches records now reads all of them, not the newest few thousand, and a dump reads every record it counts or refuses.
- `vimbai-store-move --verified <note>` moves a store a batch at a time and can be run again to carry on after it stops. Its receipt counts and
  stamps every kind, compares every record and each Book's trial balance, and says whether the new store may serve. Receipts no longer show
  database passwords.
- Every store is checked by copying all of it, every kind of record and its links, into another and comparing them, between SQLite and
  PostgreSQL in both directions.
- The ledger kernel's whole design is built: exact money, validation in stages, journals and corrections, the hash chain, Merkle proofs,
  checkpoints, and the rules for concurrency, offline work, reconciliation, storage and recovery. A write is counted as committed only
  when the store's read-back matches what was planned, and half a write after a restart is reported as unknown. The database does not yet
  run through it.
- The ledger kernel checks a Book's history against a checkpoint: a history with its last entries removed, a rebuilt history, another
  Book's checkpoint, or a signature checked over other bytes is caught. A checkpoint is trusted only when it was kept apart from the
  ledger, signed, and signed with a key that was valid then; entries after it are reported as not covered.
- Every journal entry the Book writes now goes through the ledger kernel's door before it is stamped: an entry for another Book, an
  unbalanced entry, a line with both sides, an amount past six decimal places, or a reversal that is not the whole mirror of the entry it
  takes back is refused with the kernel's reason.
- The list of Books, its settings, personal finance, group savings, the note shown when something could not be read, and the pages for sales paid over time, what happened before it is posted, and the reporting standard, now show every word in French,
  Portuguese and Spanish, including sentences with dates and amounts in them.
- The ledger kernel has one door to posting. It refuses an entry for another Book, an unbalanced entry, a line with both a debit and a
  credit, and an amount with a digit past six decimal places, which is never rounded. The same operation sent twice is posted once, and
  other content under it is refused. An entry is reversed only whole, once. Each entry gets a commitment that covers its Book, currencies,
  dimensions and every line, linked to the one before it, so a change anywhere is found where it happened.
- New journal entries are stamped under the ledger's new format, which also vouches for the Book they belong to. Entries stamped before keep
  their stamps and still verify, and a journal that moves from one to the other part-way is checked as one history.
- The ledger can keep each account's balance at a point in its history and bring it up to date from the entries after that point alone,
  so a large Book need not read every entry again. A kept balance is always checked against the entries, and the entries win.
- What happened can be written down before anything is posted, in the app under "What happened, before it is posted" and at
  `/accounting/economic-events`: an order taken, goods delivered or accepted, money received or paid, with the day it happened, who it was
  with and the sale it belongs to. An amount nobody gave stays missing, never zero. A correction is written as a new event, and the events
  can be read as they were known on any day. Each order shows how much was delivered, accepted and is still to deliver. Nothing is posted.
- A sale paid in instalments over several months can be written down, in the app under "Sales paid over time" and at `/accounting/sale-terms`: who
  buys, what, the price, how many instalments and how far apart, the day the first falls due, and whose law governs it when the sale says.
  Each instalment's day and amount are worked out so they add back to the price exactly. A change from a day is a new revision, and the days
  before it keep the earlier terms; a sale can be read as it was known on any day. When some instalments already fell due, the person making
  the change chooses whether the rest catches up in the next instalment, is spread over what is left, or follows a new plan. What is due is shown apart from what was paid.
- A Book can say which accounting standard it reports under, in the app under "The standard you report under" and at `/accounting/reporting-standard`,
  or describe its own basis. The balance sheet and the income statement then name the standard and the edition that applies to their year, such as the
  IFRS for SMEs Accounting Standard, 2015 edition, and say when a later edition is coming or applied early. A Book that said nothing names no standard.
- The app can be used in French, Portuguese or Spanish as well as English, chosen under "Language". Until a person chooses, the phone's own language is
  used when the app has it. The home page and every service a Book offers are translated; the words inside each page follow. Amounts are written the way
  the language writes them, such as `1 234 567,50 USD` in French, and every digit is kept.
- A business can group its chart of accounts its own way, such as Current assets under Assets, in the app under "Groups of accounts" and at
  `/accounting/account-groups`. Each group holds from a day, so a rename or a move leaves earlier reports as they were. An account is in one group
  at a time, no group can sit under itself, and each group's total counts every account in it or under it once. Accounts in no group are listed apart.
- A business can say which countries it is in and why: where it is registered, where it works, where its records are kept and twelve more reasons, in the
  app under "Countries you are in" and at `/accounting/jurisdiction`. Each holds for the days given. Two letters mean the place they meant on the first
  day, so a business registered in Southern Rhodesia before 18 April 1980 and in Zimbabwe after keeps both. `/accounting/jurisdictions` lists every country
  and territory on a day by the name it had then. A business that said nothing is in no country, and none is guessed.
- A business can say where it is, in the app under "Where your business is" and at `/accounting/time-zone`. Its day starts, its month is closed and its
  rent is posted by the clock of that place. Until now this went by universal time, so a month in New York was closed five hours early.
- A day can be seen in ten other calendars, such as the Ethiopian and the Islamic one, at `/accounting/calendars/day` and in the app. A holiday can follow
  one of them. A holiday that follows the moon is shown as expected until its announced day is written down.
- What comes back by itself, such as the rent, is written down once and posted on its day, in the app under "What comes back by itself" and at
  `/accounting/repeating-entries`. It comes every so many days, weeks, months or years, can end, can move off a day of rest, can be left out once, and can be
  stopped. None is posted twice. What cannot be posted waits and says why, and a month is not closed by itself while one of its entries waits.
- Interest between two days at `/calc/interest-between-dates`, counted the way the contract says: actual/360, actual/365, 30/360 and nine others.
- A loan can say when it is first paid (`first_payment_date`), and its schedule then has a day for each payment.
- A business can say which days it works, which holidays it keeps and which days it opens all the same, in the app under "Working days and holidays" and at
  `/accounting/working-days`. A holiday can be the same date every year, a weekday of a month, so many days from Easter, or one day only, and can move when it
  falls on a day of rest. An invoice that is due on such a day says so and offers the next working day. No country's list is built in.
- The financial year of a Book can start on any day of any month, such as 6 April or 31 October, in the app under "When your year starts" and at `/accounting/financial-year`. Closing the year, the
  balance sheet and "this year" in the app follow it. When it changes, the days left over are a short year or belong to the year before; closed years keep
  their days. Before, every year was taken to run from January to December. When a year starts on the 15th,
  the months of the Book are closed from the 15th to the 14th.
- The balance sheet tells the profit of this year from that of earlier years that are not closed yet.
- Stock can be kept by quantity at `/inventory`: bought by the carton, drum or bag and sold one by one, by the kilogram or in any unit that fits. Nobody
  can sell more than there is, a litre becomes a kilogram only when the business says what a litre weighs, and a mistake is taken back without erasing it.
  It keeps quantities only; it does not change the ledger yet, and there is no app screen yet.
- A newer list of currencies can be used without a new version of the program: a checked file named in `VIMBAI_CURRENCY_LIST`, made with the tool
  `currency-list`. A file that is wrong is refused and the built-in list stays. `GET /currencies/register` tells which list is in use.
- A group can keep a money of its own, such as vouchers, credit between members or hours of work. In the app: "Add a money of your own". The engine also
  takes digital money, told apart by its network and contract. None of them is given a value in other money until the Book states a rate.
- The list of currencies tells the sign of each, such as US$ or ZiG, and a currency is found by its sign, by names such as "Renminbi" or "eNaira", and by its
  French or Portuguese name.
- A receipt or payment in cash can say what cash changed hands when the total was rounded, as in Canada to five cents. The debt is cleared in full and the
  difference goes to a new account, "Cash Rounding Differences".
- A cash box or till is checked by counting the notes and coins; the app works out the total and says how much more or less there is than the books say.
- The list of currencies tells the notes and coins of seven of them, and where money that has ended, such as the Bulgarian lev, can still be exchanged.
- The list of currencies says in which countries each one is used today and, for many, who issues it. In the app a currency is found by the name of a
  country, such as "Namibia".
- A Book can change the money it keeps at any time, in the app and at `/accounting/book-currency`. What is recorded stays exactly as it was written; reports
  show it in the new money at the rate given. Assets, stock adjustments, budgets, petty cash and payroll
  follow it, and what was begun in the old money, such as a pay run or prepaid insurance, is finished in it. A Book with a protected journal cannot do this
  yet, and shares, costing, treasury and some other registers are not turned.
- A Book can be opened in the money it keeps. The app asks for it; until now the choice was ignored and every Book kept US dollars.
- A register of currencies with their decimal places, the day each began or ended, and what replaced it. It has the Caribbean guilder and Zimbabwe Gold,
  and says that the Bulgarian lev and the Antillean guilder have ended.

### Fixed

- A Book container's manifest read with a part missing or misnamed, such as its dependency list, as if that part were
  empty. The manifest now has to write back to exactly the bytes it was read from. The acceptance fuzzing found it.

- A compliance check counted every requirement nobody gave evidence for as passed, and deleted the runs before it. A
  requirement with no evidence is now not assessed, what a person states is marked as their attestation, and every run
  is kept with its own id and digest.
- A month a person reopened was closed again the next time the clock work ran. The clock now leaves it open and says why,
  a close decided before a reopening landed is refused by the database, and closing it again by hand starts a new close
  that keeps the old one and its reason. A year close still names a month reopened after it once that month is closed
  again.
- The cash flow statement refused a Book that had not registered a cash book, though its chart keeps cash and bank accounts.
  It now reads those accounts, found by their purpose, and says no cash book was compared.
- The cash flow statement put money from customers under investing and money to suppliers under financing. Money through
  receivables, stock, prepayments, payables, accruals, wages and tax owed is now operating, as IAS 7 has it.
- A receipt or a fact recorded twice with the same number was accepted; it is now refused.
- The profit and loss left out an account whose period ran against its usual side, such as a month whose refunds were more than its sales,
  so its profit could disagree with the entries. It now shows that account with a negative figure.
- The ledger no longer reads an amount written with an exponent, such as 2.5e1, or with a space around it, as a number. A stored entry or a sent amount written that way is refused, as an amount with more than six places already is.
- A reversal of an entry recorded in money the Book used to keep now says that money itself, so the two are plainly in the same money.
- A household bill of the 29th, 30th or 31st moved to the 28th after its first month and stayed there. It now keeps its own day and uses the last day of a
  shorter month only in that month. Bills that already moved have to be given their day again.
- A subscription ran for 30, 90 or 365 days, so it ended some days early or late. It now runs for a month, three months or a year, and a cycle that is not
  known is refused. An upgrade is charged for the days that month really has.
- The months left of a household debt left out the interest that is still to come, so the debt seemed to end too early.
- A period chosen under "How am I doing" started on the first of the month, whatever day was chosen. It now starts on that day.
- Till takings were always rounded to two decimals, and reports from Square and Stripe always divided by a hundred. Both now follow the Book's money, and
  **a report in another money is refused**.
- A petty cash fund could not be changed; every attempt was refused.
- Spending more than was committed from an appropriation did not lower what was left. It does now, and **releasing more than is committed or returning more
  than was spent is refused**.
- A budget sent without a currency was labelled as dollars. It is now in the Book's own money, and **a budget in a money the Book never kept is no longer
  compared one for one**; it is refused by name.
- Changing the reporting currency in a Book's settings made every old figure be read as the new money. **It now needs `exchange_rate`** or
  `old_units_for_one` once the Book holds figures.
- Invoices, foreign documents and journals are rounded to the places their currency has: none for yen, three for Kuwaiti dinars. It was always two.
  **An amount with a part the currency does not have, and an unknown currency, are refused.** Other parts of the engine still round to two.
- An invoice with a discount stayed unpaid after what was due had been paid, and what was due did not follow a new total.
- An entry in the cash book in another currency without a rate was counted one for one. It now needs the rate.
- Changing the symbol of a currency emptied its name and took its decimal places away.
- Changing a Book's settings without naming a currency turned it into a dollar Book, and a Book whose settings could not be read was taken for one.
- The sync server made the secret that signs its tokens from the clock, so it could be worked out. It is now random. A secret made the old way is replaced at
  the next start, and **people who use that server sign in again**. A secret the operator set is kept.
- New identifiers are made from the random numbers of the operating system. They were made from the clock. Existing ones do not change.
- Calculators for selling or buying a company, projects, budgets, tax, going concern, governance, operational losses and audit samples read a figure that was
  not sent as zero. They now refuse it by name, or answer null where a figure may be left out. **Callers that relied on this have to send the figure.**
- A customer or supplier transaction that moves money has to have an amount, and a memo no longer changes the balance it is stamped with.
- 31 February and other days the calendar does not have were read as days of the next month. They are no longer dates.
- In the app, an amount that was sent and could not be read was shown as 0.00. It now says "unreadable", every total it is part of says so too, and checks that
  use it say that nothing could be compared. A savings member is no longer added at nothing when the contribution was mistyped.
- The month's charge on a very large asset was shown as nothing.
- The GraphQL address answered sample rows for everybody and said that changes had succeeded without making them. It now reads and changes the caller's own
  Book, through the same addresses and checks the app uses, and refuses what it cannot do.
- Changing an account deleted it and made a new one with another id. It is now changed where it stands.
- A sign-in code by text message or email was never sent and was written into the audit record. It now goes to the person through a message gateway the
  operator sets up, and an engine without one says so. A password reset code goes the same way.
- A second factor could be replaced by anybody with an open session. It now has to be turned off first, with a code from it or a recovery code.
- Every amount, rate and percentage in the engine is now worked out in exact decimals, and percentages leave as text with two places. A check in the
  pipeline fails when a binary fraction comes back. Times in seconds are the only exception.
- Sharing a cost pool over departments kept nothing: a run deleted its own results. Runs are now kept, headcount and expenses are used when they are
  the basis, and nothing is shared while a figure is missing. A budget variance is budget less spending, and it was budget less revenue.
- An audit sample by value got smaller when more errors were expected; it now gets larger. Its report said 9500% confidence for 95%.
- An audit plan gave every company a materiality of 500,000. It now uses the company's figure and the auditor's percentages, or says what is missing.
- The ledger reports made up days to collect, days overdue, provision rates and interest. They use what is sent, or say what is missing.
- A company with no checks, obligations or requirements recorded no longer scores 100% or 0%; it has no score.

- A report left out entries of its first day when the app asked for it, because the app sends a day with a time and the engine compared the two as
  text. An entry saved with a time on the last day was left out too. Every report and list of a period now compares whole days. This changes the
  profit statement, the balance sheet, the general ledger, the cash books, the tax reports, expenses, petty cash and bank matching.
- The profit statement of a new year took last year's sales and costs off this year's, because the entry that closes a year is dated the first of
  January. That entry, and one that takes it back, no longer counts as trading. The balance sheet and the ledger still show it.
- The budget comparison in the app compared every line with nothing spent. It now reads the general ledger. A line the ledger has no figure for is
  named, and the page then gives no totals and does not say that everything is fine. More income than planned is shown as good.

### Added

- `docs/ROADMAP.md` now plans the work from today to the complete design, in phases P15 to P33, with the steps for every part, the proof that ends
  it, a gate for a first release and a gate for the full one. The first plan is kept below it. `cargo run -p xtask -- roadmap` fails when a crate or
  a master design is missing from the plan.

### Added

- A Book made by mistake can be taken away. Every other part of a Book is reversible - its name, its members, its roles, an
  entry through a reversal - and the Book itself was not, so somebody who made one by accident or picked the wrong tier kept it
  forever. `DELETE /books/{id}` removes it, and refuses once the Book means anything: a Book that has been posted into holds
  records that are never deleted, and a Book somebody else is still in is theirs as much as the owner's. Both refusals say which
  it is and what to do. Book settings offers "Delete this Book" to the owner, carrying the engine's own reason when it refuses.
- A member can leave a Book. Revoking was the owner's side of access ending, and the person whose access should end had no way
  to end it themselves - not much use when the reason for leaving is the owner. `POST /books/{id}/leave` marks their own
  membership revoked (the same fact the revoke door records, so the gate, the store and the Books list need nothing new), it
  shows in the Book's history as "member.left", and the phone drops the Book from its list while keeping the entries already
  pulled. The owner cannot leave their own Book: a Book with no owner has nobody to invite, revoke or hand it on.
- Book settings therefore offers "Leave this Book" to anybody in a Book they do not own.

### Added

- A shared Book can now say who changed it. The engine records every invitation, acceptance, role change, revocation, device and
  pushed batch against the person who did it, and nothing in the app surfaced it, so an owner looking at numbers they did not
  expect had no way to find out what moved them. Book settings has "What happened in this Book": each row names the person and
  says what they did in plain words, newest first. A read that fails says so rather than saying the Book has no history.

### Added

- Sharing is now reversible, which it was not: the engine could change a member's role or revoke them, and nothing in the app
  could reach either, so an owner who brought in the wrong person had no way to take them out. A member row in Book settings
  now offers the three roles and "take out of this Book"; a revocation is sent as a status rather than a role, so ending access
  never quietly demotes somebody who is still in the Book. The owner's own row is not offered, because the engine refuses to
  touch it and a Book must not be able to orphan itself. A walk proves a revoked member is refused both the read and the posting
  and that the statements are untouched by the refusal.

### Added

- A way out of a Book a phone joined but cannot read. Inviting somebody already in the Book used to be refused as a conflict and
  accepting a second time was refused as "not an invitation", so the advice the app gave - "ask whoever shared it to invite you
  again" - was impossible to follow and that person was stuck in a Book they could never open. An invitation for an existing
  member now re-issues the key instead of failing (keeping their role: a key is not a promotion), `GET /books/{id}/key` hands a
  member their own wrapped copy without needing a second acceptance, and the app collects it quietly on refresh when a joined
  Book has no key on the phone. A wrapper that does not open is not stored as though it were a key.

### Fixed

- A journal entry posted by an invited member was invisible to the Book's owner in every test, and the cause was in the test
  double rather than the engine: the in-memory store decided whether a read was Book-wide or personal from whether the
  parameters mentioned a person, and they always do, so a collected read (entries with their lines) answered the caller's own
  rows only. The real stores scope by Book and were already right. The walk now proves the other half of sharing - a bookkeeper
  posts into the shared Book, the owner's trial balance moves, and a stranger who names the Book is refused both the read and
  the posting, with nothing left behind by the refusal.
- The same walk now runs on the file store an on-device install boots, and reopens the file afterwards, so sharing is proven
  where a phone keeps its Books rather than only in the in-memory double. Beside it, `shared_rows_on_disk` covers the rows a
  Book holds on that store: read back by the name they carry, bounded to their own Book, found across Books for "the Books I
  belong to", and still there after the store is written out.

### Added

- Recovery codes for a second factor, because a lost phone must not be a locked-out account. Turning the factor on hands over
  ten codes once, shown on the settings screen with a word about keeping them elsewhere; each finishes a sign-in in place of a
  code from the app and dies the moment it is used. The engine keeps only hashes, bound to the person, so the list is shown
  once and a stolen store cannot be used to sign in. `vimbai_sso::recovery` holds the rule - Crockford base32 without the
  letters read as digits, ten characters in two groups, dashed, typed back with any case or spacing - and there is one place
  that issues, one that hashes and one that finds and spends, so a second recovery path cannot drift from the first. The
  sign-in code screen takes either kind: a field that accepted only digits could not be given a recovery code, which would have
  left the whole path unreachable in the app. Turning the factor off drops the hashes too, so "off" leaves nothing of the
  mechanism behind, and a code from a closed factor cannot open the account afterwards.

### Fixed

- The second-factor test failed once in thirty CI runs, and the fault was in the test rather than the engine. It asked for
  the code thirty-one seconds on from "now", which crosses two thirty-second steps when the start lands late in one, and two
  steps is past the drift a real authenticator is allowed. It now names the next step boundary, which is exactly one step
  ahead whenever it is asked.

- An invitation waiting on the engine could not be accepted on the phone. The engine names a membership that has not been
  accepted `pending`, and every screen in the app compared against `invited`, so an invitation arrived as an ordinary Book:
  no Accept button, nothing to explain why opening it failed, and the invitation real and unreachable at the same time. Both
  names are one state now, decided in one place on the model, and a test drives a pending Book through to accepted and joined
  with its key held.

- A Book shared with somebody read empty to them. The store held every row under the person who wrote it, so the member who
  had just accepted an invitation was a member of a Book whose chart, entries and reports all came back blank while the owner
  saw them. Rows are held under the Book now and answered to every member of it, and the membership rule that says who a
  Book's members are is the one already standing in front of every book-scoped path - so a shared Book reads the same to both
  people, and a stranger who names somebody else's Book is still refused rather than shown nothing.

- Feature switches, configuration, feature requests and the audit trail stopped being personal. They were only ever private
  to the person who set them because the store hid rows the caller had not written; with a Book's rows now readable by every
  member, one person turning a feature off turned it off for the whole Book and every request on it became everybody's to
  read and review. Those four are settings and correspondence about a person, not bookkeeping, so they now say whose they are
  and are answered to their owner alone.

- The first-run walk was proving a router nobody serves. Its tests built the record routes on their own, without the
  membership gate the binary, the on-device runtime and the cluster all pass through, so a person who never joined a Book
  naming its id was answered with that Book's accounts. The walk now runs against the app that is actually served, and it
  holds both halves: the invited member reads the same chart as the owner, and a third person is refused.

- A second person could not have an account on the same engine. Sign-up stores the username a client sends, and a phone's
  sign-up screen asks for an address and a password rather than a name, so the account was stored nameless - and the
  *second* such sign-up collided with the first on the empty name and was refused with "Username already taken". An account
  with no name chosen is now named after its address, numbered when that name is taken, so everyone who arrives has a name.

- Signing in ignored the `identifier` field a client may send. The door read the username and the email and nothing else, so
  a correct password sent under `identifier` answered "Invalid credentials" - the answer for a wrong password, which cannot
  be told apart from a request that was never read. All three names are read now.

- Accepting an invitation required the Book to be named in a header. A person accepting a Book is not in it yet, so their
  phone's active Book is a different one or none at all, and the accept was refused before it began. The accept route takes
  the Book from its own path and the person from the header.

- A note taken on the phone could never reach the inbox. The capture service asked the engine for `/multimodal/tasks/`,
  and a trailing slash is a different address from the one a parameter route answers, so the queue and the list both came
  back empty; it also demanded a `201` from a create the engine answers with `200`, so a capture that had in fact been
  kept threw on the way back. Both addresses are the engine's own now, and either success code is accepted.

- The inbox and the capture screen parsed the engine's capture under camelCase names while the engine keeps them in its
  own (`input_type`, `input_raw_text`, `created_at`) and stamps no user, so every row threw rather than rendering. The
  model maps those names onto the ones it reads and leaves a payload already in camelCase alone, so a capture queued on
  the phone and a capture read back from the engine both load.

- A Book could not be shared with another person, and the invitation said it could: the wrapped key posted was the text
  `wrapped:<user id>`, so the engine accepted the invitation, the person joined, and every entry they pulled failed to
  decrypt. There was also nowhere to publish a public key or fetch one, so nothing could have wrapped correctly. The engine
  now keeps one public key per person (`PUT /identity/users/me/public-key`, `GET /identity/users/{id}/public-key`, readable
  by any signed-in caller because that half is what an inviter needs, refusing a modulus under 128 bytes), the phone
  publishes its own key when a Book is created, and an invitation fetches the invitee's key and wraps the real Book key for
  it. Inviting someone who never opened the app says so instead of posting something they could not open. Two engine tests
  and two app tests hold it, the app pair proven to fail on the placeholder.
- Inviting someone still needed their internal account id typed by hand, which nobody knows. The engine now answers an exact
  lookup by username or email (`GET /identity/users/lookup?username=`, signed in only, inactive accounts reported as absent
  so a Book is never offered to someone who cannot accept it), and both invite dialogs ask for a username or email instead,
  resolving it before anything is wrapped: a name that matches nobody posts nothing. One engine test and one app test.
- Sharing was proven in halves and never together: the inviter wraps for a published key, the invitee opens whatever
  arrives, and nothing checked that the two agree. An app test now publishes this phone's key, wraps a Book key for exactly
  that key, serves it as the accept answer and asserts the key stored afterwards is the one wrapped - the failure that would
  have a member join and read nothing. It fails if accept stores the sealed text instead of opening it, and its engine
  payload uses the listing's real names (`your_role`, `membership_status`). Four sharing tests in that file.
- The second factor was unusable by a real person: the engine raised six digits and had nowhere to send them -
  they existed only in an audit record - so an account that asked for a code could never be opened. It is now an
  authenticator app (RFC 6238, SHA-1, six digits, thirty seconds, the parameters every app agrees on), via a new
  `vimbai_sso::totp` module that also reproduces the RFC's own test vectors. Enrolment hands over the key once as text
  and as an `otpauth://` address, the account only starts asking for codes after one made from that key comes back, and
  a code is spent by its step so a second use inside its half minute is refused. Turning the factor off asks for a code
  too, because an unlocked phone is not proof of anything. The phone gains a shield button on Home; codes the engine
  raised are still accepted for the other methods.
- There was no way to change your own password on the phone, though the engine has answered
  `users/{id}/change-password` all along. Home now has a lock button: current password, new password twice, and the
  engine's own reasons for a wrong current password or a missed rule. A completed change ends the session on purpose -
  the engine retires every refresh token the person holds, this phone's included - so it returns to sign-in with that
  said plainly instead of failing quietly an hour later. Five app tests, one of which fails without the change.
- Forgetting a password was a dead end on a phone: the engine has answered `password/reset` and
  `password/reset/confirm` all along, and the app had nothing, so the only way back in was another client. Sign-in now
  offers "Forgot your password?", which asks the engine for a link and then takes the code from it with a new password.
  The request step shows the engine's conditional wording as it stands ("If the email exists...") rather than claiming a
  letter was sent, so the door cannot be used to discover which addresses have accounts; a pasted link is accepted whole
  and the code inside it is used. Six app tests, two of which fail without the change.
- Accepting an invitation the phone could not open used to end in silence: the membership became active on the server,
  the Book key would not unwrap, and the row stayed "invited" as if another tap would help. Accepting now separates the
  two outcomes that matter - the server refused, or you are in but this device cannot read it - and says the one that
  fixes the second ("ask whoever shared it to send the invitation again"). The row is recorded as joined-and-unreadable
  instead of looking acceptable, and no unopenable key is stored as if it had opened. Two app tests, both failing on the
  old code.
- An account with a second factor was a dead end on a phone: the app said it could not do this and sent the person to
  another client, though the engine has always accepted the code. There is now a second-step screen: the password opens
  it, the code finishes the sign-in, and the session is kept through the same one path a password-only sign-in uses
  (tokens, expiry, refresh, profile). The challenge token the engine hands back is a way in waiting to be spent, so it
  lives in memory only and is dropped the moment a code is refused - a spent challenge is not retried, the person signs
  in again for a new one. Six app tests, two of which drive the two screens and fail without the change.
- Registering on a phone said "Registration failed. Please try again." for every cause, including the one a stranger
  actually meets: the username or email is already taken. It now shows the engine's own reason (taken, or which password
  rule was missed), says plainly when no account could be created because the engine was unreachable, and repeats the
  engine's wait when there were too many attempts. A successful registration also no longer leaves a stored profile
  behind with no token to back it - a half-signed-in state, and the same cached-profile idea that once let a refused
  password open a used device. Five app tests, one driving the register screen and failing without the change.
- A refused sign-in said one thing whatever the cause: "check your username and password, and that the accounting engine
  is running". So a person with the right password retyped it, while the real fact - the account wants a second factor,
  the engine is not running, too many wrong guesses with the engine's own wait, an account that is not active - was
  printed where nobody on a phone can see it. The service now states the reason in words a person can act on, the page
  shows it, and a good sign-in clears it. Eight app tests, one of which drives the page itself and fails when the page
  falls back to the old sentence.
- A session the engine had ended left the person sitting on a home page whose every screen failed. The app now returns to
  the sign-in screen when the engine refuses the refresh token, once however many calls noticed it; the stored session
  was already cleared, so this is the visible half of the same fact. One app test holds it, failing with the notice
  removed.
- A signed-in phone died an hour after sign-in. The engine's access token lasts an hour, the app threw the refresh token
  away, and nothing renewed it - so the next morning every screen wore the same "could not load" failure while the app
  still answered "signed in". Sign-in now keeps the refresh token and its expiry, every request tops the session up first
  (once, even when several calls arrive together, because each refresh spends the token it was given), and a refresh
  token the engine refuses clears the session so the person is asked to sign in rather than left with dead screens. Five
  app tests hold it, four of which fail with renewal switched off.
- Only a phone that had created a Book had published a key, so a brand-new person could never be invited into anybody's
  Book: invitations are wrapped for a published key and there was none. Opening the Book list now publishes it once per
  visit (best effort - an unreachable engine still lists your Books, and the next visit tries again). One app test covers a
  first visit with no Book of its own, the once-only behaviour, and a publish that fails.
- The local stores had no seam for tests: both lived in one shared directory, so two test files running at once opened
  the same database and fought over its locks (the Flutter job failed at Test on the key-wrapping commit). The service
  takes a database directory from the caller now, and each test file opens its own temp directory and removes it.
- A Book key left the phone in a form the server could read: the app sent `self:` followed by the key base64-encoded,
  which is the key itself, so anyone able to read the store could read every Book. The device now keeps its own 2048-bit
  RSA key pair in the local registry (schema v3) and wraps the Book key for its own public key with RSA-OAEP, and an
  invitation's wrapped key is opened on arrival instead of being stored sealed. A key wrapped the old way still opens, so
  Books created before the device had a key pair keep working. Four tests hold it: wrap and unwrap returning the key, the
  wrapped form carrying neither the key nor the old mark, two wraps of one key differing, and an old wrapped key opening.
- Book payloads were sealed under a GCM nonce that never changed: every payload a Book ever held used twelve zero bytes,
  so two entries under one key shared a keystream and the tag became forgeable. Each payload now carries a fresh random
  nonce in front of the ciphertext under a four-byte mark, an unmarked payload is read the old way so existing Books still
  open, and the AES core is the constant-time one rather than the deprecated table-driven engine. Five tests hold it: a
  round trip, the same data sealed twice giving two ciphertexts (it failed on the old code), an old payload still opening,
  a tampered payload refused, and a payload sealed under another Book key refused.
- Opening the first Book while the engine could not be reached failed as a raw socket error: Book calls ran on their own
  private connection instead of the app's shared client, so an unreachable engine never became the app's offline failure
  and none of the shared timeout or retry rules applied to them. They go through the shared client now, and a test opens
  a Book with no engine to prove it reads as offline, plus one holding the engine's own answer including the device
  registration that follows.
- The inbox said "No incomplete records. Capture anything..." beside its own "could not load inbox" banner, because a
  failed read leaves the list empty exactly as an empty Book does. It keeps quiet now while a read has failed, matching
  the rule the organisation page already follows, and a local count that cannot be read no longer stops the inbox from
  loading at all. The screen takes its service, its pending count and whether to follow the live socket from its caller,
  so it can finally be driven in a test: two now hold it, one refusing every read and one holding a capture stamped in
  epoch seconds, and the first fails on the old code by finding "No incomplete records" under the error.

- A capture taken on the phone was refused by the engine. The service wrote it in the app's camelCase
  (`inputType`, `inputRawText`) while the engine reads `input_type`, so the kind of input arrived empty and the engine
  answered "input_type must be one of: document, audio, image, text, video (got )" - an inbox could not fill because
  nothing could be put in it. A capture and an update to one are both written the engine's way now, from one table of
  names shared with the reader so the two cannot drift.

- A capture listed in the inbox still threw, one layer down: the engine stamps a time as epoch seconds
  (`1763300000.5`) and the parser read an ISO string, so every row failed on its first date field. A time is translated
  on the way in, and a payload already written as an ISO string is left alone.

- Deleting a capture from the phone always failed. The app demanded an empty `204` from a delete the engine answers with
  `200` and a confirmation body, so the row stayed and the screen reported a failure that had not happened.

- A correction was sent in the app's names and read back in them too. The engine records a correction as `field_name`,
  `original_value`, `corrected_value` and `reason`, so what arrived had an empty field and a null value, and the row it
  answered could not be parsed at all. Both directions use the engine's names now, and the kind of correction is kept as
  the app's own.

### Changed

- The audit that holds the app's addresses against the engine reads the whole app now. Two holes hid the capture break:
  a base declared on the line below its name (`final String _baseUrl =` then the route on the next line) was skipped, so
  every address built from it was invisible, and the retired-service doors the app actually calls through (`/multimodal`
  forwards into the engine's `/tasks`, `/inbox`) were not walked, so what was visible through them looked unanswered.
  Both are read now, and the address is compared as written, because shaping it would trim the trailing slash that is the
  defect being looked for.

- The tests that hold an app screen's address against the engine now hold its shape too: the chart of accounts, the cash
  flow page and the three report screens each assert the exact keys their models read, after posting a real entry.

### Added

- The app job now builds an APK as well as testing, so the app is proven to compile for a phone rather than only to pass
  its tests. Compiling Dart and running the widget tests never asks the questions a device asks about plugins, the
  manifest or Gradle; `flutter build apk --debug` does. It runs in the same job because the Dart toolchain is installed in
  exactly one place, so its pin cannot drift, with the Gradle caches kept between runs.

- The first-run walk ends at the organisation now, not at the Book. A Book opened before an organisation exists belongs to
  nobody and can never be shared, so `a_stranger_sets_up_an_organisation_and_their_book_lands_inside_it` registers, signs
  in, opens a Book, opens an organisation, moves the Book inside, and posts the first sale afterwards to show the
  bookkeeping still answers. Writing it exposed a gap in the walk itself: it sent the person's id and never their session,
  which the record routes accept and the identity surface does not, so the walk now carries the token a client keeps.

### Fixed

- The ledger screen no longer says "Type: unknown" above the rows. `LedgerAccountBalance.accountType` defaults to
  `unknown` because `GET /ledgers/{number}` never answered an `account_type`; it now answers the account's own type, and a
  test walks a stranger through register, Book, posted sale and the account's ledger, holding every key the screen prints.
  The journal list and detail screens are pinned the same way: the list is a bare array the app casts directly, and each row
  carries the id, date, description, source module and decimal-string money the screens parse.

- The catalogue gate passed, and the next one up failed on a clean checkout: `docs/ROADMAP.md` cites `web-frontend/` and the
  two `.db` files as evidence for P0, and a clone does not have them because they were untracked, not deleted - they were on
  this disk, which is why the check passed here. Evidence is now accepted when git's own ignore rules exclude the path, so
  "untracked" is cited as the fact it is rather than softened into "deleted". Verified in a fresh clone, where all the
  repository rules pass.
- `Calculation Library CI` reached its test step for the first time and the catalogue gate failed: 25 services reported as
  Python and their addresses missing. The checkout was depth 1, and part of what the catalogue reports - each retired
  service's last published addresses - is read from the commit before its deletion, so a shallow clone generated a smaller
  catalogue instead of failing. That job now checks out full history, and the shallow case refuses rather than writes: the
  catalogue command says what to change, and a test names the requirement so the failure reads as "fetch history" rather
  than "the catalogue is stale", which is the one wrong fix. Proven in a depth-1 clone, where the guard fires, and a full
  one, where the eight catalogue tests pass.
- `docker-publish` then failed all three Rust images at the runtime stage, copying `/src/target/release/<bin>`, because the
  build now happens in `/src/rust`. The copy follows.
- `docker-publish` built two of its three Rust images and failed the sync server, which is the first time the workflow has
  run at all. The sync server depends on `vimbai_gateway`, which compiles in `gateway/go/config/services.json`, and the build
  context was `rust/`, which cannot see that file. The context is now the repository root with a `.dockerignore` keeping the
  build's inputs small, so the one routing manifest is still the one file and no copy of it exists. Compose follows.
- Noticed on the same run: the newer stable compiler's `clippy::useless_borrows_in_formatting` rejected three `format!` calls
  in the equity crate. Fixed there rather than allowed, and the local toolchain was brought to the pipeline's version so
  preflight sees the lints CI sees instead of discovering them one push at a time.
- `Calculation Library CI` failed at its safe-Rust check with nothing unsafe in the tree. The step grepped for the word and
  matched the gate's own source, where the rule is stated inside a string literal. It now runs the repository's safety gate
  (`cargo run -p xtask -- safety`), which reads code past comments and strings and also holds every crate root to
  `#![forbid(unsafe_code)]` and the repository to no Python.
- `docker-publish` failed at startup with no job ever running, so nothing has been published since it was written. A
  job-level `if` asked `matrix.image` whether it was the one requested, and a job-level condition may only read `github`,
  `inputs`, `needs` and `vars`; GitHub rejected the whole file. A `plan` job now decides which images to build and hands the
  matrix to the build job through `fromJSON`, refusing a name it does not know. The image gate reads that list too, so the
  comparison against what the cluster pulls still holds.
- The organisations page always showed zero Books. Each organisation the engine lists now carries a `book_count` of the
  Books whose `organisation_id` is that organisation, so a Book put in it is counted straight away. A test signs in,
  registers an organisation, moves the Book in and reads the count back as one.
- Connecting a bank from the phone was refused twice over: the app sends a bank name and account number with no
  `provider`, and the engine answered "Unknown provider ", then "account_name is required". A connection added by hand is
  the `manual` feed, so an unnamed provider now means manual and the bank's name stands in for an unnamed account. A test
  connects, imports a transaction and lists it back.
- A bank feed row could not be read by the screen: rows carry the connection under `bank_connection_id` and the day under
  `date`, while the model required `connection_id` and `transaction_date`, so the first row threw. The model reads the
  feed's names, and takes reconciled from `reconciled_at` or a `reconciled` status.
- The group savings page could not list anything. The engine wraps each list under its own name - `groups`, `members`,
  `contributions`, `payouts` - while the service cast every reply straight to an array, so the first read threw. Either
  shape is read now, and a test creates a group through the page's own call and lists it back under the name it reads.
- The personal finance screens could not read a single list: the engine answers debts, recurring items and
  holdings as bare arrays while the service decoded every reply as an object, so the page threw before showing a
  row. The service now reads either shape, and the page finds its holdings under `investments`.
- Opening a debt from the phone was refused with "term_months must be a whole number" because the engine only
  accepted the term as a string while the app posts a number. Both spellings are accepted now, and a test opens a
  debt with the phone's own payload and lists it back.
- The trial balance screen read its rows from `entries`, but the engine answers them under `accounts`, so the report would
  have shown nothing on a Book that had posted an entry. The model reads the name the engine writes. A test now fetches the
  trial balance, the income statement and the balance sheet after posting and holds each frame against the keys the screens
  read, so a renamed key blanks a test instead of a screen.
- An entry the engine answered could not be read even once its money parsed: `JournalLine` read `accountNumber` while the
  engine and the local `journal_lines` table both write `account_number`, so every posted entry, every listed entry and the
  offline copy threw on the first line. The model now carries the wire name, which fixes the engine path and the local path
  together, and a test parses both forms.
- Money read in the app now takes the engine's form everywhere it arrives, not only in accounting: the cash flow section,
  a bank-feed transaction's amount and balance, the budget variance report and the NPO revenue band all declared `double`
  and cast the string the engine sends, which throws instead of parsing. All of them use `amountFromJson`.
- The journal form could post an entry and then throw while reading its own success. The engine answers money as a decimal
  string (`"250.000000"`) because an exact decimal does not survive a JSON number, and the app's models declared those
  fields `double`, so `JournalEntry.fromJson`, the trial balance, the income statement, the balance sheet and the cash flow
  statement all failed to parse the reply. One reader, `amountFromJson`, now takes either form, and the accounting models use
  it for every money field.
- A test posts the journal form's own payload at the address the form posts to and reads the answer back the way the form
  does, so the two halves are held together rather than each looking right on its own.
- `docs/routes-snapshot.json` published 903 addresses that answer 404, and the trailing slash the app itself called was one of
  them: `/accounting/accounts/` was listed as live while the engine only matched `/accounting/accounts`. The snapshot repeated
  each retired service's own paths, and the matcher that was supposed to hold it to the engine let an empty trailing segment
  pass as a parameter, so a 404 read as answered. Parameter names are now written the way the engine writes them, an empty
  segment is never a parameter, and an address nothing answers is not published: 1,184 addresses across the 143 routed
  services, every one of them asked of the engine that answers it.
- The answer check reads each entry's strip mode from the manifest. A stripping door's client address (`/admin/audit-logs`) is
  not the engine's (`/audit-logs`), and comparing the client form alone made 26 working doors look dead.
- The scanner that attributes a route to a mount compared method names case-sensitively while the snapshot writes them in
  capitals, so `GET /audit-logs` read as unanswered.
- `cargo run -p xtask -- routes` reported the engine's route count while writing the snapshot's, so the two figures it named had
  never met.
- The accounting screens were calling addresses the engine does not answer. `/accounting/accounts/`, `/accounting/journal-entries/`,
  `/accounting/income-statement/` and `/accounting/balance-sheet/` all carry a trailing slash the engine never matched, so the
  chart of accounts, the journal, the income statement and the balance sheet each came back 404 on a fresh Book - the bookkeeping
  loop was unreachable while the seeded chart of accounts sat there waiting. Every one now asks the address the engine answers, and
  trial balance sends `as_of_date` as a query instead of splicing it into the path.
- The banking screens had no working address at all: they called `/banking-integration/connect`, `/connections`, `/sync/{id}` and
  `/transactions/{id}`, which were the retired service's paths. They now call `/bank-feed`, and the two steps that surface was
  missing are answered: the feed listed for one connection, and a line reconciled against an entry.
- A new gate reads every address the app builds and fails the build when the engine does not answer it. The prefix check could not
  see this class of defect - the prefix existed, the address did not - so the scan follows the app's own constants (`AppConfig.accountingRoute`,
  a file's `_baseUrl`, `_kBaseUrl`), treats an interpolated segment as one wildcard, and refuses to let a trailing slash pass as one.
  It named all fifteen broken addresses, with file and line, on its first run.

### Added

- The app can set up an organisation, which is what makes a Book shareable. The engine has answered `/identity/organizations`
  all along, but nothing in the app could reach it, so a person who registered on a phone had an account and a Book that
  belonged to nobody and no way to hand it to an accountant or a partner. There is now a service (list what you belong to,
  open one, put a Book inside it, list its Books), a setup page reachable from the home screen, and the engine's own
  refusal wording kept so a member who cannot move a Book is told why rather than shown a status number.
- A Book can be taken back out of an organisation and made private again. Moving one in existed with no way back, which
  made sharing a one-way door: an offer that can only be accepted is not an offer. The engine gains
  `DELETE /identity/organizations/{id}/books/{book_id}`, needing the same two halves as moving one in and refusing a Book
  that is in a different organisation, and the offer sheet shows "Keep this Book private" only for a Book that is actually
  in one.
- A Book's own settings now say whether it is shared. The Sharing row names the organisation it is inside, says plainly when
  it is in none ("only you can see this Book"), and opens the same offer sheet to change it - so a decision made in the wizard
  can be revisited. When the server cannot be asked the row says nothing at all, because "private" and "unknown" are not the
  same thing and only one of them is true.
- A Book that has just been made offers to go into an organisation straight away, which is the moment it would otherwise
  become a private dead end. Only organisations the person can actually put a Book into are listed (offering a refusal as an
  option is a lie), even a single organisation is asked rather than assumed, and the whole offer is best-effort: offline, the
  Book still exists, and nothing is written about a server that did not answer.
- From the organisation page a person can put a Book that is on their device into an organisation, which is the step that
  actually makes it shareable. The Books already inside are left out of the offer, both lists are asked for at the moment of
  the tap (a Book may be newer than the page), and the engine's refusal is shown rather than retried.
- The organisation page tells "you have none yet" apart from "the call failed". A failed read leaves the list as empty as a
  real one, and a page that says you own nothing because the server did not answer sends people off to open a second
  organisation they already have. Twenty-eight app tests cover the service, the three states of the page, putting a Book in, and the share offer shown when a Book is made.
- Passwords follow NIST SP 800-63B instead of a length limit and nothing else. Eight characters minimum counted as
  characters rather than bytes, so a password written in Amharic or Devanagari is not refused for being shorter than it
  looks; no composition rules and no expiry, because those push people towards `Password1!` and `Autumn2024!`; the
  commonly tried passwords refused; a single repeated character refused; and the account's own username or email refused as
  its password. One module (`vimbai_sso::password`) holds the rules, and registration, password change and password reset
  all go through it, so there is one answer to "what may a password be" rather than three.
- Unicode is normalised (NFKC) before hashing, so the same password typed on a phone keyboard and a laptop is one password.
  Checking tries the stored form first and the normalised form second, so every hash made before this still verifies.
- bcrypt now runs at cost 12 with `needs_rehash`, and a hash made at an older cost is replaced on the next successful
  sign-in. That is the only moment a password is in the clear, so it is the only moment the upgrade is free; nobody is
  forced to change anything and no account is locked out.
- Sign-in is throttled. Five wrong guesses put that identifier aside for fifteen minutes, answering 429 with `retry_after`
  and a stated wait, and a correct password clears the count. It is counted whether or not the account exists, so the
  throttle cannot be used to find out which usernames do.
- A weak password is refused with the reason in the person's own words ("Use at least 8 characters", "That password is one
  of the most commonly used") rather than "requirements not met", which leaves them guessing which requirement.

### Fixed

- A wrong password opened the app. Two fallbacks stood between the engine's refusal and the person: the sign-in page turned
  any failed sign-in into a session whenever a profile was already cached on the phone, and the auth service, when the
  phone reported no connection, admitted any username whose profile was there. Registration had the same shape - with no
  connection it invented a local account that existed nowhere else and returned success, so the person believed they had
  registered and could never sign in from another machine. All three are gone: the engine checks the password on every
  sign-in and creates every account, which it can do on a device because the engine runs locally, and an engine that cannot
  be reached now says so instead of admitting anyone. Cached data on the phone is for reading what is already there, not
  for deciding who somebody is.
- The app's shared HTTP client did not recognise a refused connection. `package:http` reports that as its own
  `ClientException`, not as a `SocketException`, so every page that handles being offline got an unhandled error instead -
  which is the shape a dead engine takes on a phone. It now maps to the offline answer like the other two, and a test
  covers it.

### Added

- `cargo run -p xtask -- flutter` now fails when a file under the authentication feature reads `connectivity_plus`. Who
  somebody is, is the engine's answer; a phone's connection state says nothing about a password.

- A Book full of posted entries reported nothing. The on-device file store and the in-memory store each returned a listed
  entry one level down, so trial balance, income statement and balance sheet read a record's outer wrapper and counted
  zero: a posted sale of 250 read as 0 debit and 0 credit. Both now read the entry itself, and the sale reads 250 and 250,
  balanced. Postgres was already correct, which is why this only appeared on a device.
- A new Book could not be written in. A journal entry may only name accounts its Book owns, so the first person to post
  after opening a Book was told the account they named did not exist and had to build a chart before recording a sale.
  Opening a Book now seeds a standard chart from the accounting domain, chosen by the Book's tier (business, personal,
  household, group, nonprofit, and the core chart for a tier the engine does not know). Seeding never renames an account
  somebody has already edited and never adds a number the Book already holds, so running it twice adds nothing.
- Books and accounts came back undated. `created_at` and `updated_at` were whatever the caller sent, which was usually
  nothing, so a listing ordered by `created_at` had nothing to order by. Both are now stamped in one place, in the store's
  record funnel, and only when the caller states no moment: a caller that names a time still keeps it.

### Added

- `rust/apps/api-server/tests/first_run_http.rs` walks the path a stranger walks - register, sign in, open a Book, post an
  entry, read the balance - against the real engine, and pins that a draft entry is kept but moves nothing.

- The roadmap's Evidence column was unchecked: it cited `tests/parity.rs` and `request-conventions.md` without the folders they
  sit in, claimed 11 tests in the worker's `src/lib.rs` where there are 12, and named a deleted file as evidence. The roadmap
  check now reads the evidence column too - a cited path has to resolve, from the repository root, from one of the trees the
  document names, or from a path cited earlier in the same cell, and a stated test count has to be the number of `#[test]`
  functions in the file it names. Four citations were corrected; a line recording a removal is still allowed to name what was
  removed. A test runs the check over a table written to be wrong, so the gate cannot pass by scanning nothing.

- The roadmap's status table carried figures nobody checked, and had drifted: it said 139 routed services while the catalogue
  held 143, and 2,910 tests long after the suite had grown past it. `cargo run -p xtask -- roadmap` compares every figure the
  tree can answer for - routed services, domain, calculation and platform crates, Python files, catalogue domain files, dart
  files under `lib/` - and fails on a disagreement, and it fails if the table is rewritten so those seven facts are no longer
  there to check. The two figures only a run can produce (the test count and the gate-test count) are gone from the table rather
  than stated from memory. The Python count asks `safety`, which already answers that question for the safe-Rust rule, instead
  of scanning the tree a second time.

- A prefix group answered by more than one crate - `/records` is answered by seven - was filed under the crate that answered
  most of its addresses, with a tie going to whichever the scan reached first, so the same repository could file the same prefix
  differently on another machine. The choice is a function of its own now, ties are settled by name, and a test pins all three
  answers: most addresses wins, a tie goes to the smaller name, and a group nothing answers is filed nowhere instead of being
  guessed at. About 180 prefix groups that had no owner at all are already attributed, so this is the last gap in the filing.

- Four surfaces were published on addresses no client asks for. `/invoices`, `/customers`, `/reports` and `/tasks` are what the
  app and its callers are written against, but the catalogue carried no row for any of them: the retired services are published
  through wildcard doors (`/invoicing`, `/reporting`, `/multimodal`) that only reach them by repeating a prefix the caller did not
  ask for. Each is a catalogue entry now, named on its domain page, with contracts and owners generated from the code that answers
  it; the routed surface goes from 139 to 143 and the wildcard doors stay, because they publish a retired service's whole surface
  and the address audit reads them against it. Two gates were leaning on figures that could go stale: the routes snapshot asserted
  a hand-written 139 while the catalogue had already grown past it, and it now reads the catalogue's own count, so the check fails
  on staleness instead of on growth.

- The gateway had two routing tables. One was `config/services.json`, which the engine, the on-device runtime and the audit all
  read; the other was twenty-two routes written in Go beside it, each with its own `*_SERVICE_URL` in the manifest, each pointing
  at a service retired into the engine. Clients calling `/accounts`, `/budgets`, `/customers` or `/banks` reached hosts that do not
  resolve, while `/accounting/accounts` reached the engine that answers the same surface. No check could see it: the address audit
  reads the manifest, and those routes were not in the manifest. The table is now one route, `/identity`, because signing in is how
  a caller becomes somebody and cannot require a token. `cargo run -p xtask -- gateway` reports any self-declared route the engine
  does not answer, so a door to nothing fails the build, and the gateway README now documents the addresses that exist instead of
  the retired services' shapes.
- The complement of the audit's question is now asked too. The audit reads a stripping entry - one that forwards `/prefix/rest` to
  the engine's `/rest` - against the endpoints its retired service last published, so it covers the shape whose target is decided
  per request. Nothing covered the other shape: an entry that forwards unstripped has to be an address the engine answers itself, and
  that is now asserted for every such entry. (The first draft of this reported twenty-six broken prefixes. They were all stripping
  entries, judged by a rule that could not see them: the check mis-filing a shape, not a defect. Both shapes are covered now, and the
  test says which one it is judging so the mistake is not made twice.)

- A manifest could configure something nothing reads, and every file involved looked right. Three of them were live: the sync
  server was handed `VIMBAI_SYNC_ADDR` and ignored it, so the pod bound `127.0.0.1:8100` while declaring container port 8099 -
  a sync endpoint no client in the cluster could reach; the engine was handed `OTEL_EXPORTER_OTLP_ENDPOINT` with no
  OpenTelemetry exporter linked into any binary, while `compose.observability.yaml` said tracing came on with no rebuild, so the
  collector received nothing; and a set of service URLs pointed at services that no longer exist. A new gate (`make settings`)
  fails when a manifest or compose file sets a name no source file reads, with a named excuse - and the image that reads it - for
  the variables belonging to images this repository pulls rather than builds. The excuse list is checked too: an entry that
  stops being configured, or that hides a name our own code reads, fails the build. `VIMBAI_SYNC_ADDR` is now read the way the
  engine reads `VIMBAI_API_ADDR`, an empty value treated as none, and the tracing claim is written as what the binaries do.

- The engine and the sync server signed tokens with different secrets. The engine read `VIMBAI_JWT_SECRET` then `JWT_SECRET`;
  the sync server ignored both, minted a secret on first boot and kept it in a file beside its data. A deployment that set the
  variable therefore had two components issuing and checking the same tokens against two keys, so a token minted on one side was
  refused on the other - and the on-device runtime, which sets neither, never showed it. One rule now lives in `vimbai_common`
  (`secret_from_environment`), both components call it, and a machine with nothing configured keeps the file it needs to start.
  A test starts the real sync server with the variable set and verifies the token it signs against that secret and against a
  different one, so the answer cannot come from a written or generated value.

- The estate pointed at a database it did not have. `calculation-api` read `NEO4J_URI` from a ConfigMap, the kustomization generated
  the same ConfigMap name with a different host (`neo4j` against `neo4j-service`), no manifest declared a Neo4j at all, and the
  worker read `neo4j-password` from a Secret that declares `NEO4J_PASSWORD`. Each file looked right; together they were a cluster
  that starts, mounts its record routes, and fails at the first query - with a green deploy. Per ADR-007 the deployment store is
  PostgreSQL, so the engine and the worker now read `VIMBAI_POSTGRES_URL` from `vimbai-secrets`, the hand-written ConfigMap is gone
  (the generator was already declaring the same name), the sync server reads the `JWT_SECRET` the Secret actually declares, and the
  Neo4j backup CronJob, its volume and its network policies are removed - they maintained and protected a database the estate never
  ran. Compose keeps its Neo4j, because compose declares one.
- `cargo run -p xtask -- manifests` now compares both directions: a Secret key a container reads has to be declared by that Secret,
  and a store address written into a manifest has to name a Service the estate serves. A placeholder containing `CHANGE_ME` is
  skipped, so the DSN an operator replaces does not have to name a Service the repository cannot provide.

- Both deploy workflows restarted one Deployment by name - `api-gateway` - and waited for that one. Every image carries
  `:latest`, so `kubectl apply -k` on an unchanged spec starts no rollout: the engine, the sync server and the worker were applied
  on every release and kept serving the previous image until a pod happened to die. A green log cannot tell a restart of one
  Deployment from a restart of the set. Deploys now go through `scripts/deploy.sh`, which applies the overlay, reads the Deployments
  from the cluster and restarts and waits for every one of them, so a fourth Deployment rolls out because it exists rather than
  because someone remembered a list.
- `cargo run -p xtask -- deploy` (`make deploy`) refuses a workflow that restarts a named Deployment or applies an overlay without
  the script, and refuses a script that has gone back to naming its deployments instead of asking for them.

### Added

- `docker-publish.yml` had never published an image. It found "changed services" by looking for a top-level directory holding a
  Dockerfile - the shape the Python microservices had - and no such directory exists here, so every matrix entry set
  `exists=false` and skipped itself: a green job, beside four Deployments asking ghcr.io for images nobody had pushed. The engine
  image was built by a second workflow, `calculation-api.yml`, which is why nobody noticed the first one doing nothing. There is now
  one workflow publishing the four images the cluster pulls, from the three Dockerfiles that exist, with the Dockerfile named in the
  matrix so a missing one fails the build instead of being skipped past; `calculation-api.yml` is deleted rather than left racing it
  to push `:latest`. The gateway's manifest asked for `vimbai/api-gateway` on Docker Hub, which no credential here can push to, and
  now asks for the same ghcr path as the other three.
- `cargo run -p xtask -- images` (`make images`) keeps the two halves comparing: every image a manifest or compose file pulls has to
  be published by a workflow, every image published has to be pulled by something, and every Dockerfile a build step names has to
  exist. A third-party image is recognised by its registry rather than listed, so a new `postgres:16` needs no edit.
- A `needs:` that names a job that no longer exists is answered by GitHub rejecting the whole workflow file: no run at all, no
  error anyone reads, the pipeline simply stops existing. That is how `ci.yml` died - three jobs still needing `lint-python` and
  `test-python-services` after the Python jobs were deleted - and nothing local caught it, because nothing local reads
  `.github/workflows`. `cargo run -p xtask -- workflows` (`make workflows`) now resolves every `needs:` against the jobs declared in
  its own file, keeps every local `uses:` path existing, and fails a file that declares no jobs at all, which is the second way a
  workflow goes silent.
- A crate the workspace does not list is invisible, and nothing was watching for one. `cargo test --workspace` would never build
  it, clippy would never read it, and `make safety` would hold it to nothing; it compiles only if someone remembers to cd into it.
  `cargo run -p xtask -- workspace` (`make workspace`) compares the manifest against the crates on disk in both directions: every
  `rust/**/Cargo.toml` is a member or in `exclude`, and every member is there. A crate declaring its own `[workspace]` is allowed
  only when it says so in `exclude`, because that is the one case where not building it from here is deliberate. Today the two
  lists agree exactly: 70 members, 70 crates.
- A clean preflight now means a green pipeline, and it did not. `ci-main.yml`'s app job has run `dart format
  --set-exit-if-changed` and `flutter analyze --no-fatal-infos` since it was written; `scripts/preflight.sh` ran `flutter test`
  alone, so an unformatted or unanalysed change passed preflight and failed the pipeline at the first step. Preflight now runs all
  four of that job's steps, and `cargo run -p xtask -- preflight` (`make preflight-check`) fails when a pipeline runs a
  verdict-reaching command - `cargo`/`go`/`dart`/`flutter` with `test`, `clippy`, `vet`, `analyze`, `fmt` or `format` - that the
  script does not. Preparing a toolchain (`flutter pub get`, `go mod download`) is not a verdict and is not demanded of it.
- The two standing rules nothing was checking are now a command and a test. Safe Rust only, and no Python, were enforced by the
  deleted pytest suite; both are true today, which is the state a rule stops being true in - a new integration test crate without
  `#![forbid(unsafe_code)]` builds, passes its own tests and quietly brings back the ability to write `unsafe` in that file.
  `cargo run -p xtask -- safety` (`make safety`) checks every crate root - library, binary, build script, and each integration
  target, because an integration test is a crate of its own - then reads every `.rs` for a real `unsafe` block and every file for
  Python by extension or project name. Reading only what can be governed keeps prose out: `unsafe {` inside a string literal is a
  gate stating its own rule, not a use of one, and the string stripper is now shared with the crate scan rather than copied. The
  tree walk it needs became `repository::files`, replacing the two private copies.
- The proofs a page names have to exist. `docs/compliance/financial-integrity.md` opens by promising that "every claim names the
  test that fails if the claim stops being true", and until now nothing checked the names: renaming one of those tests would have
  left the promise standing with nothing behind it. `documentation::named_tests_exist` reads every `tests/<file>.rs::<test>`
  reference under `docs/` and requires the file and the function, which is decidable because Rust defines a test by `fn`. Writing
  it found `tests/parity.rs` is not one file - the engine and the integrity suite each have one - so a name is satisfied if a file
  of that name defines it. The test pins both directions and refuses to pass over an empty set: it counts the named tests in the
  integrity record and fails if it finds fewer than it should be reading.
- The scripts are held to the same reference rule as the pages, and `scripts/preflight.sh` was the reason. It told every reader
  that where flutter is not on `PATH` the app's tests "run in the mobile workflow" - a workflow deleted when `mobile-analyze.yml`
  was folded into `test-flutter`, so the line named a job that no longer runs. It now names the `test-flutter` job and
  `ci-main.yml`. `documentation::stale_references` also reads `scripts/*.sh`, where a file name is written without backticks, and
  a shell comment is prose worth checking - a markdown `#` is a heading, a shell `#` is a sentence.
- A dead reference in the documentation fails a build. `docs/ROADMAP.md`, the working plan, cited
  `docs/decisions/ADR-005-vimbai-pay-deferred.md` for as long as it took anyone to notice the decision had been recorded as
  `ADR-005-vimbai-pay-not-built.md`; the reader following it got nothing, in the one document that says what to build next.
  `documentation::stale_references` now checks every page under `docs/`, plus the front page: a decision cited by its file name
  has to be a file under `docs/decisions/`, and a workflow named by file has to exist somewhere in the repository. A line that
  records a removal is exempt, because naming what was deleted is how a reader learns it is gone - `flutter-structure.md` keeps
  saying `mobile-analyze.yml` is not there any more.
- The Makefile is checked like the documentation is. `flutter-test` was never declared `.PHONY`, so a path of that name would
  have made the target silently do nothing, and `make help` - the file's only index - described eight targets while the
  repository's gates had grown to eleven commands, so the gates a reader could not see looked like ones that did not exist.
  Both are fixed, `make help` now lists every target, and the gates gained `make docs`, `make readme`, `make makefile`,
  `make routes`, `make openapi`, `make owners`, `make domains` and `make manifests`. `makefile::makefile_claims`
  (`cargo run -p xtask -- makefile`) fails on a target that is not `.PHONY`, a target `make help` omits, a help line for a
  target that does not exist, or an `xtask` command the binary does not implement - and it knows `xtask --manifest-path` is a
  cargo flag rather than a command.
- The documentation index is checked instead of trusted. `docs/README.md` said it existed so nobody had to guess "which of
  ten documents is current" while there were eight, called the domain pages twenty-two while `docs/domains/` held 24, left
  `SYNC.md`, `flutter-structure.md`, `architecture/DUPLICATION.md` and `compliance/financial-integrity.md` out entirely, and
  pointed at `MIGRATION-MANIFEST.md` and `RUST-MIGRATION-BACKLOG.md` in the wrong directory. `documentation::documentation_index`
  (`cargo run -p xtask -- docs`) now holds it to four things: every document under `docs/` is named (a page inside a folder the
  index documents is accounted for by the folder), every path it names exists, every `cargo run -p xtask -- <command>` it tells
  a reader to run is an arm of the binary's own dispatch, and a figure printed beside the domain pages is the number of pages
  there are.
- The front page stopped claiming things the repository decided against. `README.md` described "a decoupled microservices
  architecture", "a Graph Database (Neo4j Community Edition)" used for native traversal, and integration with "payment
  gateways". The platform is one Rust engine behind one Go gateway with 139 routed surfaces and a catalogue that proves it;
  the store is Postgres for a deployment and SQLite for a device, with Neo4j still working behind the same trait and
  deliberately not extended (ADR-007); and Vimbai Pay was decided out of scope before it was written (ADR-005), so POS
  integration ships and a card gateway does not. New gate, `readme::readme_claims` (`cargo run -p xtask -- readme`): a figure
  printed beside "routed surfaces" has to be the catalogue's own count, and every `ADR-0NN` the front page cites has to be a
  decision that exists.
- `ci.yml` is deleted, and it had not been running anything. Three of its jobs still listed `lint-python` and
  `test-python-services` under `needs` after those jobs were deleted with the Python services, so GitHub rejected the whole
  file and its CodeQL, Trivy, Grype, ZAP, SBOM and failure-notifier jobs had not executed since. Every job it had also carried
  `continue-on-error: true`. What was worth keeping moved to `security-scan.yml`: `cargo audit` over the lock file the engine
  ships, and CodeQL over the gateway (retargeted from `python, javascript, typescript` to `go`). What it duplicated is covered
  elsewhere: Go build and test by `ci-main.yml`, image builds by `docker-publish.yml` and `calculation-api.yml`, deploys by
  `cd-production.yml`. Its ZAP job scanned `https://www.example.com` and its Grype job scanned the same filesystem Trivy
  already covers, so neither is missed. The deploy job it carried is the one thing not restored anywhere: it applied the
  production overlay on every push to `main`, a second untagged door into production beside the release workflow.
- The pipeline index describes the pipelines that exist. `.github/workflows/README.md` still described a Python matrix over
  300+ microservices, `ruff` and `bandit`, Codecov, Helm and Terraform - none of which is how this repository works - so the one
  page that says what gates a change was telling readers about gates that do not exist. It now names each workflow, when it
  starts, and what it decides, including the split between `library-ci.yml` (Rust), `ci-main.yml` (Go and the app) and the
  legacy all-in-one `ci.yml`. New gate: `workflows::documented_workflows` fails when a workflow is not named in the index, or
  when the index names one that has been deleted.
- `iac-validate.yml` no longer carries a Terraform job. There is no Terraform in the repository, and the job ran
  `terraform fmt -check ... || true` behind an `if [ -d infrastructure ]`, so it could not fail and did not check anything.
- The gateway's tests can fail the build now. Both places that ran them wrote `go test ./... || echo "No tests found"`, so a
  failing test printed a line and the job went green: the Go half of the platform had a suite that had never decided anything.
  The `|| echo` is gone from `ci.yml` and `ci-main.yml`, the gateway's two test files pass as they stand, and preflight runs
  `go vet` and `go test` where a Go toolchain is installed (saying so where it is not). A gate,
  `workflows::swallowed_test_failures`, reads every workflow for a step that runs `go test`, `cargo test`, `flutter test`,
  `dart test` or `npm test` and then swallows the verdict with `|| true`, `|| echo` or `|| :`.
- The deployment-store tests now run in CI instead of skipping there. They answer against Postgres or they skip, and a skip
  reads exactly like a pass: `library-ci.yml` had the variable's tests and no server. It starts a `postgres:16` service with a
  readiness check and names it in `VIMBAI_TEST_POSTGRES`, the same shape preflight gives them on a laptop. A gate,
  `workflows::postgres_test_problems`, reads which test files look for that variable and fails when the pipeline that runs the
  workspace suite neither provides it nor starts a server to reach - and fails when nothing looks for it at all, so the scan
  cannot pass over an empty set.
- One Flutter gate instead of two. `mobile-analyze.yml` ran the same four steps (`pub get`, format, analyze, `flutter test`) on
  the same pinned version as `test-flutter` in `ci-main.yml`, path-filtered so it fired on the pushes that already ran the
  other: two copies of one gate is two places for it to drift, so the core pipeline is the one place. The toolchain gate
  still holds the remaining workflow to a pinned version and to running the app's tests, and now reports a second workflow that
  installs the toolchain at all - one gate in two files is two places for it to drift.
- The gap that deleting the duplicate exposed: `ci-main.yml` declared `paths:` covering Python, Go, Dockerfiles, the gateway and
  `shared/`, and not the app, so `test-flutter` could never start for an app change - a job that is green in the history and
  unreachable from the code it tests. `apps/flutter/**` is in both triggers now, and the gate reads the trigger block itself and
  fails when the workflow that installs the toolchain is filtered away from the app.
- The app's addresses are checked against the platform's. Every screen builds its URL from one constant, and nothing checked
  that the prefix after it was one the gateway routes, so `/budget` sat in the app after the budget surfaces moved to
  `/budgeting` - reachable on a device only because the local runtime forwards what it does not recognise. `xtask
  app-addresses` reads the app's own Dart sources for `${AppConfig.apiUrl}/...` and fails when a prefix is not routed and is not
  one of the two open doors. It found two more, and both are now answered rather than tolerated: the ratios the budget screen
  works out are posted to `/calc/ratio-analysis-ratios`, the calculator that already takes exactly that payload, and the
  household analysis - ported but never registered, so nothing could reach it - is `household-finance-analyze` behind the same
  door. `/budgeting` gained the gateway entry the whole budgeting surface was missing. 139 services.
- ADR-007: Postgres is the system of record for a deployment, SQLite on a device, and Neo4j stays behind the store trait
  as a working backend rather than being extended. It closes the decision P8 was waiting on.
- Moving the data between stores: `vimbai_store::dump` carries every record of every kind and every edge, and
  `vimbai-store-move` puts them into another store and compares the arrival against the source. Edges travel as data, so a
  restore cannot rebuild yesterday's relationships with today's rules. Nine tests, including a move between two different
  implementations and an amount carried intact at thirty-nine digits.
- Two semantic doors on the store trait (`all_edges`, `create_edge`): a relationship is now something the store is asked
  for rather than something a caller infers from fields.
- The catalogue and the published snapshot now say what each service *answers*, not only what the gateway routes.
  `docs/routes-snapshot.json` was written once from a scan of the Python services and had been drifting ever since; it is
  generated now, by `cargo run -p xtask -- routes`, from the engine's own routes plus each service's last published list read
  out of git - the only place a prefix-stripping entry's client-facing addresses survive. 138 services, 1,786 addresses, and
  a test that the committed snapshot is what the engine answers.
- Three real routing defects the address work surfaced, all of the same kind: a door in the manifest that answered
  nothing. `/calcs` was an entry for a service that never had a `main.py`, forwarded to the engine at a path the engine never
  mounted, and the calculator surface it was meant to front - `POST /calc/name` and the catalogue at `GET /calculators` - was
  routed by nothing at all. Both are published properly now.
- Fifteen more entries still forwarded their prefix to the container port their retired service used to listen on, so the
  engine answered the address and the gateway sent the call to a dead socket: a 502 from a door the manifest says is open.
  All fifteen are repointed. Two of them needed the routing fixed as well, and the two needed opposite fixes. `admin-service`
  published bare paths - `/features`, `/audit-logs`, `/dashboard/stats` - that the engine already answers under its own
  registry, so its entry strips the prefix and nothing new is registered. `bank-feed-service` published `/rules`,
  `/transactions` and `/connections`, which alerts, sales-ledger-control and banking-integration already claim as bare paths:
  stripping it would have handed a caller of one service the other's answer, which the stripped-collision gate caught the
  moment it was tried. So its entry keeps the prefix and the engine mounts those routes under `/bank-feed`, once, with three
  HTTP tests over the addresses a client calls. There is no tolerated exception left in the gateway audit: any prefix the
  engine answers that forwards elsewhere fails the build.
- A gate fails if any routed service answers no address, which is the check that would have caught all of the above the day
  the Python service behind each one went away.
- The on-device profile is now what the machine does, not a label on the health door. `vimbai-local` used to mount every
  prefix the manifest routes whichever profile it was told to run, while `/health` reported five members for `core` - so a
  core install answered `/bank-feed` and said it was not serving it. A profile now names the prefixes it serves,
  `addresses::mounts_for`/`mounts_without` split the manifest by that list, and the gateway refuses an address outside the
  profile with a 404 that names the prefix, after the caller has proved who they are. `/health` reports the members actually
  served, which for `full` is all 138 rather than a constant. `identity` came off the core list while doing this: `/identity`
  is an open door in the gateway rather than a routed prefix - a profile that refused to authenticate a caller could not
  serve anything - so it answers on both profiles and was never a member either could withhold. Two tests start the real binary on both profiles: the core one
  answers accounting and refuses the bank feed; the full one answers both.
- The app can tell which machine it is talking to. `/health` now names the prefixes a profile serves rather than only counting
  them, and the app reads that door when it opens: a core install shows one line saying the bank feed, budgets, the cash flow
  statement, document input and live updates are not on this machine, instead of letting a caller tap into a screen that comes
  back 404. A machine that cannot be asked is treated as serving everything - hiding a working feature behind an unanswered
  health check would be worse than offering one that is refused in words.
- The manifest no longer says two things about one address. Fourteen entries stated the container port their retired service
  used while their url forwarded to the engine; `gateway::port_drift` reports any entry whose stated port is not the port its
  address names, and the fourteen are corrected.
- An operator's runbook (`docs/operations/RUNBOOK.md`): the startup line to look for, a bind failure, a worker that exits
  for want of a store, which setting chooses which store, how to test reachability and schema without starting the engine,
  the migration refusal with what to do about it (upgrade - ADR-011 says why), which layer each status code came from, the
  three door settings, and why scheduled rules do not fire. New gate `xtask::runbook` reads the settings the source
  actually asks for and fails if the page names one nothing reads, with a scratch-estate test proving it fails on a
  fabricated name rather than only ever passing.
- The Dart toolchain is in the pipeline that gates a merge, pinned to one Flutter version everywhere (3.50.0): `ci-main.yml`
  now runs `flutter pub get`, a formatting check, `flutter analyze` and `flutter test` on every push, `mobile-analyze.yml`
  runs the same four pinned to the same version, and a new gate (`workflows::dart_toolchain_problems`) fails the build if a
  workflow floats on `latest`, if two workflows pin different versions, or if the gating pipeline installs a toolchain and
  never runs the app's tests. The app's 60 Dart files are formatted, so the formatting check starts green.
- The deployment store's schema is now a numbered step list with a recorded version, the same discipline the device store
  already had (ADR-011). One function decides, for both backends, whether to run the missing steps, run nothing, or refuse
  a store written by a newer build - and refusing is what it does, because downgrading would write the next step against a
  schema the build cannot see. A test compares both stores' steps in order, so a change made in one backend and not the
  other is a failure rather than a surprise; three tests against a real Postgres prove the version is recorded, a record
  written before a second open survives it, a database claiming schema 99 is refused, and every step can be undone and
  re-applied over records that already exist.
- An organisation is the tenant, a Book belongs to one organisation, and one rule decides who may open a Book (ADR-010).
- Every address the engine answers is filed under an owner that can be checked. Three defects in the attribution tooling,
  found by reading what it produced: a handler was attributed from its own line to the end of a 17,000-line file, so
  `/cache-stats` belonged to workflow because the workflow definitions are written below it; a multi-line
  `use budgeting_services::{` and a single-module `use invoicing_services::invoices;` resolved to no crate, leaving
  thirty-four addresses - every budgeting calculation among them - reported as unattributed; and a domain page's address
  table was never read, so a page's own claim counted for less than a crate's. The unattributed bucket is empty and its file
  is deleted, `/calculators` belongs to the calculators page that claims it, and four gate tests pin the rules.
- The worker runs the rules a Postgres deployment holds. It knew a store file and Neo4j, while the engine had already moved
  to preferring Postgres (ADR-007), so beside a Postgres engine the worker started with no store at all and ran nobody's
  schedules - a deployment where the automations quietly stop. "Which store" lives in one place now (`store::choose`), asked
  by every binary that opens one, and a gate fails if a second copy grows back anywhere outside the store crate. The worker's
  half is proven over a real Postgres with Neo4j pointed at a dead address, so a passing run cannot be Neo4j's doing: one
  overdue rule is claimed, run and recorded, and a second pass finds it done instead of posting twice.
- A walk through a Book's list returns each record once, whoever is listing. The first page of a walk was windowed from the
  handler's own order while every page after it was seeked in id order, so when the two orders disagreed the continuation
  either repeated a row it had already sent or stepped over one it never had - intermittent by nature, because it depended
  on the ids that run happened to make. The first page is now a position like the rest (`!`, which sorts before any id),
  which costs one header and makes the whole walk agree. Found while chasing a paging test that failed twice under the full
  suite and passed every time on its own; the test now reads five records two at a time and insists on five distinct ids in
  the store's order.
- The Flutter app has tests, and the toolchain that runs them. `apps/flutter/test/` answers through a replaced transport, so
  the offline rules the whole app leans on are proven without a server or an emulator: a read is retried, a write is not, a
  dead or silent network becomes a typed `OfflineException`, caller headers are sent as given, and a person or a Book
  survives the trip to JSON and back including the fields the engine leaves out. Writing them paid for itself twice:
  `ApiClient` retried by re-awaiting the *same* failed future, so the retry existed in the code and never reached the wire,
  and a socket failure on a read was not retried at all. `make flutter-test`, the mobile workflow and `preflight.sh` (where
  flutter is on PATH, and it says so where it is not) all run them. The six platform folders are generated and committed, so
  a clone can build for android, ios, web, linux, macos or windows.
- Every address the engine answers is filed under the domain that answers it. The catalogue describes what the gateway
  *routes*, and retiring a service moved its addresses onto the engine without moving them in the gateway, so 180 prefix
  groups were answered by nothing the catalogue knew about and the contract generator put them all in one bucket called
  `unattributed`. Ownership is not missing, it was written in another place: the route names its handler, the handler names
  the crate it delegates to, the crate is documented by a domain page. The new `xtask/src/owners.rs` reads exactly that, so
  a new address is attributed by being written like every other address and a handler that stops delegating stops being
  attributed; `cargo run -p xtask -- owners` prints the table and reports a prefix two domains answer instead of settling it
  quietly. `unattributed.yaml` is gone, every published address now sits in a domain specification, and four gate tests hold
  it: no address unattributed, every owner a real crate answering real addresses, a known door pinned to the crate its code
  calls, and a split prefix reported rather than guessed.
- Cursor paging no longer stops at a handler's cap. A cursor used to be an offset into the answer the engine had already
  built, so a Book holding more records than one listing was willing to produce could not be walked past that cap. A cursor now
  also names the row it reached (`v1:{offset}:{id}`, and the old `v1:{offset}` still decodes), the paging layer puts that place
  on the request it forwards, and the store seeks: every backend answers `store_list_after` in id order - memory by filtering
  what it holds, SQLite and Postgres by asking the database, the device file store through the memory graph - so the cap bounds
  one answer instead of the whole walk. A handler that does not list through the store is detected (its rows include ids at or
  below the cursor) and windowed by count as before, so nothing that worked stopped working. Proved by writing 1,200 rules into
  a Book whose listing answers at most 1,000 and walking every page: all 1,200 reached, none of them twice.
- Every server this repository ships now serves behind the same door: the engine (`governed_router`), the on-device
  runtime and the sync server all take `api::governed`, which reads `VIMBAI_API_MAX_IN_FLIGHT` and `VIMBAI_API_TIMEOUT_MS`
  in one place rather than each binary having its own idea of the numbers. A new gate (`cargo run -p xtask -- boundaries`'s
  sibling `xtask/src/servers.rs`) fails when a `main.rs` that calls `axum::serve` has not wrapped its router in it, and it
  asserts it actually found the servers rather than passing over none. A test sends thirty-two callers at an on-device
  runtime at once and every one is answered, so the layer is in the path rather than in a comment.
- Safe Rust is now enforced across the whole repository, not only at crate roots. The sweep checks both `src/lib.rs`
  and `src/main.rs` of every crate (a crate that ships a binary and a library is two crates to the compiler, so an
  attribute on one says nothing about the other), gives all 83 integration test crates their own
  `#![forbid(unsafe_code)]` since each compiles separately, and scans every `.rs` file for an actual `unsafe` block while
  ignoring the string literals a gate uses to state its own rule. Zero files use unsafe; the gate now keeps it that way.
- A deployment engine written to at once: sixty-four callers write through the real binary against a real Postgres, with
  the door admitting four and the pool holding two, while eight readers keep asking for the Book. Every write lands with
  its own id and nothing is lost. The store's own concurrency tests could not show that path; this one does.
- The engine now has a door: it admits a bounded number of requests at once and gives each a deadline, both settings
  (`VIMBAI_API_MAX_IN_FLIGHT`, default 256, and `VIMBAI_API_TIMEOUT_MS`, default 30s) read from the environment. A burst
  queues for a slot instead of piling onto the store's small pool, and a call that cannot start or cannot finish in time
  gets a named answer (503 with the reason, 504 with the deadline) rather than an open connection. Worker threads are a
  setting too (`VIMBAI_API_WORKERS`, default one per core).
- A page can be read one record at a time: `Accept: application/x-ndjson` answers a collection as one JSON record per
  line, written as the engine hands each row over, with the paging facts in headers (`x-total-count`, `x-page-count`,
  `x-has-more`, `x-next-cursor`). Asking for JSON gets exactly what it got before - the convention is opt-in, as ADR-004
  requires.
- The engine on Postgres, proven rather than configured: three tests hand the router a Postgres store and write, read
  back, keep two Books apart, and find the record after the store is reopened, then check which store is chosen when both
  Postgres and Neo4j are configured.
- A deployment store now closes its pool on a thread of its own. Its client's destructor drives a runtime, so dropping one
  inside the engine's runtime aborted the process rather than unwinding - the difference between a clean shutdown and a
  crash at exit.
- Both local binaries report the port they actually bound, and their tests read it back instead of reserving a port and
  hoping nothing takes it in between. That race, not a defect in either server, is what failed one on-device test while the
  whole workspace was running beside it.
- Postgres as the deployment store, behind the same semantic doors. Eleven tests against a real Postgres 15: Book
  isolation, an entry and its lines in one transaction, a refused posting leaving nothing behind, a thirty-nine digit
  amount exact, shared rows, twenty-four concurrent writers losing nothing, four Books at once, and a Book carried from
  SQLite into Postgres and compared on arrival. The engine prefers `VIMBAI_POSTGRES_URL` to Neo4j, which stays reachable
  for anyone still running it. Two defects the fake could not have shown were fixed on the way: the synchronous client
  panicked inside the engine's async runtime ("cannot start a runtime from within a runtime"), so each operation now runs
  on its own thread, and a `jsonb` parameter sent as text was refused, so the record travels as a value. `store-move`
  learned `sqlite:` and `postgres:`, and preflight starts a throwaway Postgres when the server binaries are installed.
- SQLite as the device store, replacing the JSON file. It answers the semantic doors natively, with a real schema, WAL
  and numbered migrations that each roll back; an entry and its lines arrive in one transaction, a refused posting leaves
  nothing behind, and two hundred concurrent writers lose nothing. Shared rows (memberships, sync batches, organisation
  links) gained their own doors and are native too. The on-device runtime opens `store.db`, and an existing `store.json`
  is carried across once on first boot and kept, renamed, beside it. Eleven device-store tests and the five end-to-end
  ones, now running on SQLite.
- The store trait is semantic: seventeen doors for the operations the platform performs, and `Records` and
  `PlatformRecords` use them, so no caller hands the store a query any more. A backend that refuses `run` and answers only
  the doors serves every caller, which is held by a test rather than asserted, and a gate fails if a caller goes back to
  writing statements.

## [1.0.0] - 2026-11-14

The roadmap in `docs/ROADMAP.md` is complete: every phase has landed, and the two things deliberately out of scope -
Vimbai Pay and the developer platform - are decisions with ADRs rather than gaps.

### Added

- The scale suite (`rust/tests/scale`, `vimbai_scale`): what the platform does at magnitudes and concurrency it was not
  written against. Forty-digit amounts stored and read back unchanged; twenty thousand thirty-digit addends totalling
  identically in either order; a thirty-digit amount allocated across a thousand parts adding back to the whole to the
  last minor unit; sixteen and then a hundred writers on one Book losing nothing, with exact totals, Book-wide, and large
  amounts intact under contention. Its helpers are library functions, not test-local code, so a later suite hammers the
  store the same way rather than writing a second summing rule.
- ADR-009 records the one tolerated dependency: the kernel's reading half reads the store, while the posting authority
  stays store-free. The gate cites it, and a test refuses an exception citing an ADR that does not exist.
- `docs/architecture/overview.md` rewritten from the finished tree, and `docs/migration/migration-status.md` set to
  complete with the five permanent outcomes stated.
- Infrastructure is one story per environment: `infrastructure/docker` holds one Dockerfile for the three Rust
  binaries (engine, worker, sync) plus the gateway and the Flutter web app; `infrastructure/compose` is the estate with
  dev / test / observability layered on top of it rather than repeated; `infrastructure/kubernetes` is `base/` plus
  overlays for development, staging and production. The Helm chart is deleted: its values still listed forty retired
  services and its templates ranged over them, so kustomize is now the only deployment path. `cargo run -p xtask --
  manifests` holds the cluster, the compose estate and the images to the repository, refusing a compose build that names
  a package or binary the workspace lacks, a kustomization naming a file that is not there, a manifest loose at the top
  of the cluster tree, and an image built by nothing.
- Organisations are a real tenant boundary: `rust/crates/platform/tenancy` owns the organisation, its members and the one
  rule that decides whether a caller may open a Book. A Book may belong to an organisation, its members reach it without
  a membership row of their own, and the engine applies the rule itself (`tenancy_gate`) rather than leaving it to the
  gateway. See `docs/domains/organisations.md`.
- A financial-integrity suite in `rust/tests/financial-integrity`: the ledger's invariants proven from outside the kernel
  and the domains, twelve tests including seeded property tests over random entry sets, plus parity fixtures recording
  the figures two retired Python services answered. `docs/compliance/financial-integrity.md` states each guarantee
  against the test that fails when it stops holding.
- A sync server exists: `rust/apps/sync-server` serves the Book surface - sign in, push, pull, devices, membership - from
  the engine's own handlers behind a door that answers 404 to everything else. It applies the cluster gateway's rules
  itself, which meant moving those rules into `crates/adapters/gateway` so the on-device runtime and the sync server share
  one copy rather than two.
- Conflicting writes are refused rather than silently resolved: an entry may declare the record and version it was made
  against, the whole batch is decided before it is written, and a moved ledger record is answered 409 with the record's
  name and both versions while a note or draft goes last-write-wins and says so. A refused batch stores nothing, so a
  device is never left half-synced. Pushing twice is still free: the answer now reports `already_stored` too.
- A paged answer keeps the handler's own fields beside its rows. Paging a Book's entries had dropped `book_seq`, which is
  the high-water mark a syncing device quotes back.
- The Flutter migration finished. All 58 dart files left `lib/models`, `lib/pages`, `lib/services`, `lib/widgets` and
  `lib/local_db`: eleven feature folders under `lib/features/`, plus `lib/core/` for the api client, local database, sync
  queue and event socket and `lib/app/` for the shell. Every import was rewritten and the gate proves each one still names a
  file the app has. `apps/flutter/migration-baseline.txt` is empty, and `docs/flutter-structure.md` records the layout.
- The dart build cache (`apps/flutter/.dart_tool`) is no longer tracked; it is build output, and a tracked build cache is
  a merge conflict waiting to happen.
- The Flutter feature-first migration started. Authentication - sign in, register, its service and the account it produces -
  moved from `lib/pages`, `lib/services` and `lib/models` into `lib/features/authentication/` with every import rewritten.
  A new gate (`cargo run -p xtask -- flutter`, six tests) fails if a dart file is added to one of the five layer folders
  P7 empties, if the pinned baseline names a file that has since moved, or if any import names a file the app does not have
  - which matters because there is no dart toolchain in CI to notice.
- Opt-in cursor pagination. A list request carrying `limit` or `cursor` answers `items`, `has_more`, `next_cursor`,
  `count` and `total`, keeping the handler's own key for the rows when it had one; a request carrying neither answers the
  same shape it always did, so no client broke. A cursor the engine did not issue, or a nonsensical limit, answers 422.
- Idempotency keys. A write may carry `Idempotency-Key`; the first request with a key is claimed, run and answered, and a
  repeat replays that answer instead of doing the work again - including when the answer was a refusal. A reused key with a
  different request answers 422, a repeat while the first is still running answers 409, and a write with no key is
  untouched. Claims live in the store as platform records and the worker removes the ones older than a day.
- Contracts for every published address. Six hand-written contracts were moved to `contracts/openapi/v1/services/` and
  keep their schemas and prose; `cargo run -p xtask -- openapi` generates one specification per domain in
  `contracts/openapi/v1/domains/` for every address no service contract documents, stating only what the generator can
  know - path, methods, prefix group, shared components - and never inventing a response schema.
  `openapi --check` fails in both directions: an address with no contract, a contract naming an address nothing answers,
  an address documented twice, or a committed file that is not what the generator writes.
  `contracts/compatibility/` states what a client may rely on: the API compatibility policy, the event compatibility
  policy, and the deprecation policy.
- Twenty-two domain pages under `docs/domains/`, one per domain, saying what each crate owns, the services and gateway
  prefixes it answers on, and what it deliberately does not own. The mapping is a gate, not a convention: a routed
  service with no page, a page naming a service or crate the catalogue does not have, or a page leaving out one of its own
  prefixes all fail `cargo run -p xtask -- domains`.
- A worker that actually runs the automations: `rust/apps/worker` claims a due rule from the same store the engine writes
  and runs it exactly once. A run's identity is the rule and the instant it was due, so a crash between claim and
  completion leaves the run to be finished, never started a second time. Completed and failed runs land in the owner's
  inbox and are recorded under `/automation/executions`. `docs/WORKER.md` states the schedule a rule carries.
- The dependency gate gained a `Suite` family (R9): a suite may depend on any crate, and nothing may depend on a suite.
- `cargo run -p xtask -- boundaries`: the crate dependency rules as a gate, with the graph discovered from the
  manifests, one recorded tolerance, and a test that fails if a tolerance goes stale.
- `docs/architecture/system-boundaries.md` and `docs/architecture/dependency-rules.md`.
- `docs/ROADMAP.md`: the ordered plan this repository is worked to, with a measured baseline and per-phase exit criteria.
- `docs/decisions/`: ADR-001 language policy, ADR-002 ledger authority, ADR-003 modular platform, ADR-004 API versioning,
  ADR-005 Vimbai Pay not built, ADR-006 developer platform deferred, ADR-008 directory naming.
- `docs/architecture/` and `docs/migration/` receive the existing layout and migration documents as historical snapshots.
- Repository gates in `rust/xtask`: catalogue generation, gateway address audit, module reachability, plus the
  repository-rules suite.

### Changed

- The thirty-third and last layering defect closed: `vimbai_cost_accounting` reached into the costing domain for one
  function, and `vimbai_advisory` depended on the database adapter to read a string out of a JSON payload. The
  settlement arithmetic now lives in the calculation crate that other code calls, and the payload reader in `common`.
- Documentation index established in `docs/README.md`; contributing guide rewritten for Safe Rust, Go and Dart.

## [0.1.0] - 2026-11-14

### Added

- Rust engine serving all 137 routed services; Go gateway in `gateway/go`; Flutter application in `apps/flutter`.
- `rust/apps/local-runtime`: the on-device runtime, one binary and one data directory, with a file-backed store that
  survives a restart and the gateway's three rules enforced in process.
- `catalog/services/catalog.yaml`: canonical inventory generated from the gateway route table and ownership.
- `rust/xtask`: catalogue, gateway address audit, reachability and repository rules as Rust gates.

### Removed

- All Python: 141 service directories, the pytest suite, the PyO3 extension and its wheel, `scripts/` helpers,
  `vimbai_local/`, `data/migrations`, SDK generation, and every requirements, pytest and lint configuration file.
- Per-service Kubernetes deployments, the 132-image build matrix, and the workflow jobs that ran them.

### Changed

- Ledger integrity decided by `crates/kernel/ledger-core` with exact `Money`; the float tolerance path is gone.
- Journal lines stored as records joined to their entry, linked to their account by edges, with the wire shape unchanged.
