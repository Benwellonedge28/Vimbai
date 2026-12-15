# Public function inventory 116

Pinned commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Complete source chunks retrieved through MRM. Normalised signatures, not compiler certification.

## company_accounting.rs

Blob `f56f0f93defb59bef11e718227414676a5c76279`.

```rust
pub fn create_company<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>;
pub fn list_companies<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>;
pub fn get_company<G: Graph + ?Sized>(graph: &G, scope: &BookScope, company_id: &str) -> Result<Value, StoreError>;
pub fn update_company<G: Graph + ?Sized>(graph: &G, scope: &BookScope, company_id: &str, payload: &Value) -> Result<Value, StoreError>;
pub fn register_shareholder<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>;
pub fn list_shareholders<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>;
pub fn create_share_capital<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>;
pub fn list_share_capital<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>;
pub fn record_capital_transaction<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>;
pub fn list_capital_transactions<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>;
pub fn declare_dividend<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>;
pub fn list_dividends<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>;
pub fn pay_dividend<G: Graph + ?Sized>(graph: &G, scope: &BookScope, dividend_id: &str, payload: &Value) -> Result<Value, StoreError>;
pub fn dividend_payments<G: Graph + ?Sized>(graph: &G, scope: &BookScope, dividend_id: &str) -> Result<Value, StoreError>;
pub fn record_retained_earnings<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>;
pub fn retained_earnings<G: Graph + ?Sized>(graph: &G, scope: &BookScope, company_id: &str) -> Result<Value, StoreError>;
pub fn create_reserve<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>;
pub fn reserves<G: Graph + ?Sized>(graph: &G, scope: &BookScope, company_id: &str) -> Result<Value, StoreError>;
pub fn equity_statement<G: Graph + ?Sized>(graph: &G, scope: &BookScope, company_id: &str, query: &Value) -> Result<Value, StoreError>;
pub fn shareholder_register<G: Graph + ?Sized>(graph: &G, scope: &BookScope, company_id: &str) -> Result<Value, StoreError>;
pub fn dividend_history<G: Graph + ?Sized>(graph: &G, scope: &BookScope, company_id: &str) -> Result<Value, StoreError>;
```

## departments.rs

Blob `2a63eb1888a7938d9a2ace7de585a711fdcc91dc`.

```rust
pub fn create_department<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>;
pub fn list_departments<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>;
pub fn get_department<G: Graph + ?Sized>(graph: &G, scope: &BookScope, department_id: &str) -> Result<Value, StoreError>;
pub fn update_department<G: Graph + ?Sized>(graph: &G, scope: &BookScope, department_id: &str, payload: &Value) -> Result<Value, StoreError>;
pub fn department_hierarchy<G: Graph + ?Sized>(graph: &G, scope: &BookScope, department_id: &str) -> Result<Value, StoreError>;
pub fn create_allocation_rule<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>;
pub fn list_allocation_rules<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>;
pub fn deactivate_allocation_rule<G: Graph + ?Sized>(graph: &G, scope: &BookScope, rule_id: &str) -> Result<Value, StoreError>;
pub fn create_cost_pool<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>;
pub fn list_cost_pools<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>;
pub fn get_cost_pool<G: Graph + ?Sized>(graph: &G, scope: &BookScope, pool_id: &str) -> Result<Value, StoreError>;
pub fn run_allocation<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>;
pub fn allocation_results<G: Graph + ?Sized>(graph: &G, scope: &BookScope, pool_id: &str) -> Result<Value, StoreError>;
pub fn create_inter_department_bill<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>;
pub fn list_inter_department_bills<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>;
pub fn approve_inter_department_bill<G: Graph + ?Sized>(graph: &G, scope: &BookScope, bill_id: &str, payload: &Value) -> Result<Value, StoreError>;
pub fn department_financials<G: Graph + ?Sized>(graph: &G, scope: &BookScope, department_id: &str, query: &Value) -> Result<Value, StoreError>;
pub fn performance_report<G: Graph + ?Sized>(graph: &G, scope: &BookScope, department_id: &str, query: &Value) -> Result<Value, StoreError>;
pub fn compare_departments<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>;
pub fn cost_distribution<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>;
```

41 new signatures; cumulative 121 across 10 modules. Public types, methods, callers and compile compatibility remain unverified.
