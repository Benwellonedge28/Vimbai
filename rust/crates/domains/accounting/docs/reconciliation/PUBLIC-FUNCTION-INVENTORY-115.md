# Public function inventory 115

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Complete source reads; top-level public function declarations only, not compiler-certified.

## cashbook.rs
Blob `8e98c1e6add281662bbd5816cf65f3da6ed21677`.

- `pub fn create_account<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>`
- `pub fn list_accounts<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>`
- `pub fn get_account<G: Graph + ?Sized>(graph: &G, scope: &BookScope, account_id: &str) -> Result<Value, StoreError>`
- `pub fn update_account<G: Graph + ?Sized>(graph: &G, scope: &BookScope, account_id: &str, payload: &Value) -> Result<Value, StoreError>`
- `pub fn create_entry<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>`
- `pub fn list_entries<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>`
- `pub fn get_entry<G: Graph + ?Sized>(graph: &G, scope: &BookScope, entry_id: &str) -> Result<Value, StoreError>`
- `pub fn post_entry<G: Graph + ?Sized>(graph: &G, scope: &BookScope, entry_id: &str, payload: &Value) -> Result<Value, StoreError>`
- `pub fn void_entry<G: Graph + ?Sized>(graph: &G, scope: &BookScope, entry_id: &str, payload: &Value) -> Result<Value, StoreError>`
- `pub fn summary<G: Graph + ?Sized>(graph: &G, scope: &BookScope, account_code: &str, query: &Value) -> Result<Value, StoreError>`
- `pub fn create_reconciliation<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>`
- `pub fn list_reconciliations<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>`
- `pub fn get_reconciliation<G: Graph + ?Sized>(graph: &G, scope: &BookScope, reconciliation_id: &str) -> Result<Value, StoreError>`
- `pub fn complete_reconciliation<G: Graph + ?Sized>(graph: &G, scope: &BookScope, reconciliation_id: &str, payload: &Value) -> Result<Value, StoreError>`
- `pub fn outstanding_items<G: Graph + ?Sized>(graph: &G, scope: &BookScope, reconciliation_id: &str) -> Result<Value, StoreError>`
- `pub fn create_cash_flow_entry<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>`
- `pub fn list_cash_flow<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>`
- `pub fn cash_flow_summary<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>`
- `pub fn cash_position<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>`
- `pub fn cash_position_history<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>`
- `pub fn created_or_null(created: &Value) -> Value`

## standards.rs
Blob `e9d3c383d375815a9db61c4bd7807cfec0b557d6`.

- `pub fn list_standards(query: &Value) -> Value`
- `pub fn get_standard(standard_type: &str) -> Result<Value, StoreError>`
- `pub fn compare_standards(first: &str, second: &str) -> Result<Value, StoreError>`
- `pub fn standard_categories() -> Value`
- `pub fn standard_requirements(standard_type: &str) -> Value`
- `pub fn disclosure_requirements(standard_type: &str) -> Value`
- `pub fn measurement_guide(standard_type: &str) -> Result<Value, StoreError>`
- `pub fn configure_organization<G: Graph + ?Sized>(graph: &G, scope: &BookScope, organization_id: &str, payload: &Value) -> Result<Value, StoreError>`
- `pub fn get_configuration<G: Graph + ?Sized>(graph: &G, scope: &BookScope, organization_id: &str) -> Result<Value, StoreError>`
- `pub fn update_configuration<G: Graph + ?Sized>(graph: &G, scope: &BookScope, organization_id: &str, payload: &Value) -> Result<Value, StoreError>`
- `pub fn activate_standard<G: Graph + ?Sized>(graph: &G, scope: &BookScope, organization_id: &str, standard_type: &str, payload: &Value) -> Result<Value, StoreError>`
- `pub fn deactivate_standard<G: Graph + ?Sized>(graph: &G, scope: &BookScope, organization_id: &str, standard_type: &str, payload: &Value) -> Result<Value, StoreError>`
- `pub fn account_mappings<G: Graph + ?Sized>(graph: &G, scope: &BookScope, standard_type: &str) -> Result<Value, StoreError>`
- `pub fn add_account_mapping<G: Graph + ?Sized>(graph: &G, scope: &BookScope, standard_type: &str, payload: &Value) -> Result<Value, StoreError>`
- `pub fn create_policy<G: Graph + ?Sized>(graph: &G, scope: &BookScope, organization_id: &str, payload: &Value) -> Result<Value, StoreError>`
- `pub fn list_policies<G: Graph + ?Sized>(graph: &G, scope: &BookScope, organization_id: &str, query: &Value) -> Result<Value, StoreError>`
- `pub fn policy_for_area<G: Graph + ?Sized>(graph: &G, scope: &BookScope, organization_id: &str, policy_area: &str, query: &Value) -> Result<Value, StoreError>`
- `pub fn run_compliance_check<G: Graph + ?Sized>(graph: &G, scope: &BookScope, organization_id: &str, payload: &Value) -> Result<Value, StoreError>`
- `pub fn compliance_history<G: Graph + ?Sized>(graph: &G, scope: &BookScope, organization_id: &str) -> Result<Value, StoreError>`
- `pub fn reporting_currency(graph: &(impl Graph + ?Sized), scope: &BookScope) -> String`
