# Public function inventory 113

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Four complete source reads. 26 public function declarations observed; not a compiler-generated API inventory.

Notation: graph-backed functions have prefix `<G: Graph + ?Sized>(graph: &G, scope: &BookScope, ...)`; payload/query are `&Value`, IDs `&str`, default result `Result<Value, StoreError>`. Pure payload functions total_of/net_flows/cumulative_flows have no graph prefix.

## balance_sheet.rs
Blob `5fcb0906191387b70830a61a4b7bcedce502d8b7`. Proposed destination `statements/financial_position.rs`.

- `totals(assets: &[Value], liabilities: &[Value], equity: &[Value]) -> Result<Totals, StoreError>`
- `generate(payload)`
- `history(company_id)`
- `latest_sheet(company_id)`
- `ratios(company_id)`

## cash_flow_schedule.rs
Blob `a72949d9a81225838ed6cc4fc8b383d80999034c`. Proposed destination `statements/cash_flows.rs`.

- `build_entries(inflows: &[Money], outflows: &[Money]) -> Vec<Value>`
- `pair(inflows: &[Money], outflows: &[Money]) -> (Vec<Money>, Vec<Money>)`
- `create(payload)`
- `total_of(payload: &Value, key: &str)`
- `net_flows(payload: &Value)`
- `cumulative_flows(payload: &Value)`
- `list()`
- `get(cash_flow_id)`
- `recorded_investment(cash_flow_id) -> Result<Money, StoreError>`

## fund_accounting.rs
Blob `afdd0ac5ca8f77311c256ca206e3696d047d07b0`. Proposed destination `perspectives/fund.rs`.

- `net_assets(balance: &Money, income: &Money, expenses: &Money) -> Money`
- `totals(transactions: &[Value]) -> Result<(Money, Money), StoreError>`
- `create_fund(payload)`
- `list_funds(company_id)`
- `record_transaction(payload)`
- `list_transactions(fund_id)`

## ifrs_reports.rs
Blob `8d871d6b026b1c41d8b7bef19c02a15997f175ee`. Proposed destination `statements/definitions.rs and statements/notes.rs`.

- `create_report(payload)`
- `list_reports(query)`
- `get_report(report_id)`
- `add_note(report_id, payload)`
- `list_notes(report_id)`
- `approve_report(report_id, payload)`

`recorded_investment` is module-public, not root-reexported. Preserve its exact Money return and distinguish missing evidence from zero. Caller discovery remains open. All legacy signatures remain until verified migration; no inferred callers.
