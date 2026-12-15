# Public API preservation

Full src/lib.rs read confirms forbid(unsafe_code), 42 public modules and one private ageing module. Preserve public module paths and reexports until callers and compatibility tests are reconciled. Existing reexport families: balance_sheet, cash_flow_schedule, cashbook, company_accounting, departments, fund_accounting, ifrs_reports, intercompany, ledger_book, revenue_recognition, standards.

Priority review: ledger_book exports create/update/delete account and entry, account_balance, general_ledger, trial_balance, statements and verify_chain. Names alone do not establish mutation of committed records; inspect bodies and ledger contracts. Company and department APIs include operational-looking registration and allocation functions; review authoritative domain ownership before moving anything. Revenue recognition exports allocate_price; compare shared calculation implementations before migration.

Acceptance: compile all callers, preserve behavior through compatibility adapters where appropriate, verify no committed ledger mutation outside authority, test unknown consumer integration, and document any deliberate breaking change. No implementation or test execution in this batch.
