# Public function inventory 121

Pinned commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Complete chunk reads of four Accounting modules; whitespace-normalized source declarations, not compiler-certified.

## tax.rs

Blob `62479f069a132fc60c5c02c1f303a3ba22b73c78`.

```rust
pub fn tax_due<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>
```

## bank_reconciliation.rs

Blob `eb83d71b98381be1e63e58aeea4a8fe6acb7a002`.

```rust
pub fn reconcile<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
```

## taxes.rs

Blob `d3f16760b78d8f5818cd7df7d0d7e31c1afd9f1d`.

```rust
pub fn tax_expense_account<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<String, StoreError>
pub fn list_taxes<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>
pub fn save_tax<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn retire_tax<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn seed_taxes<G: Graph + ?Sized>(graph: &G, scope: &BookScope, _payload: &Value) -> Result<Value, StoreError>
pub fn compute_tax<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
```

## bookkeeping.rs

Blob `983a9285e96cae8dc042f0d7b786034143fca058`.

```rust
pub fn create_petty_cash_fund(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn list_petty_cash_funds(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError>
pub fn create_petty_cash_entry(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn list_petty_cash_entries(graph: &(impl Graph + ?Sized), scope: &BookScope, query: &Value) -> Result<Value, StoreError>
pub fn create_bank_reconciliation(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn protected_bank_reconciliation(chart: &[Value], journals: &[Value], command: &Value) -> Result<Value, StoreError>
pub fn list_bank_reconciliations(graph: &(impl Graph + ?Sized), scope: &BookScope, query: &Value) -> Result<Value, StoreError>
pub fn latest_bank_reconciliation(graph: &(impl Graph + ?Sized), scope: &BookScope, account_number: &str) -> Result<Value, StoreError>
pub fn create_statement_of_affairs(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn list_statements_of_affairs(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError>
pub fn statement_of_affairs_on(graph: &(impl Graph + ?Sized), scope: &BookScope, as_of_date: &str) -> Result<Value, StoreError>
pub fn create_capital_calculation(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn list_capital_calculations(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError>
pub fn get_capital_calculation(graph: &(impl Graph + ?Sized), scope: &BookScope, calc_id: &str) -> Result<Value, StoreError>
pub fn create_control_account(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn list_control_accounts(graph: &(impl Graph + ?Sized), scope: &BookScope, query: &Value) -> Result<Value, StoreError>
pub fn create_receipts_payments(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn list_receipts_payments(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError>
pub fn create_single_entry_conversion(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn list_single_entry_conversions(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError>
pub fn create_profit_estimation(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn list_profit_estimations(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError>
```

Cumulative 190 source-derived public free-function declarations across 26 of 42 module files. Methods, macro exports and callers remain unverified.
