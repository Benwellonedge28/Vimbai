# Public function inventory 117

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Both files read through EOF. Source-derived free-function signatures, not compiler-certified.

## expenses.rs

Blob `d46245b83ebf2a4e02fbe2fba8c5577abea58852`.

- `pub fn committed_expense(graph: &(impl Graph + ?Sized), scope: &BookScope, request: &Value) -> Result<Option<Value>, StoreError>` — proposed `src/execution/outcome_resolution.rs`. Preserve legacy signature until callers migrate.

- `pub fn create_expense(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>` — proposed `src/treatments/expenses.rs`. Preserve legacy signature until callers migrate.

- `pub fn list_expenses(graph: &(impl Graph + ?Sized), scope: &BookScope, query: &Value) -> Result<Value, StoreError>` — proposed `src/api/queries.rs`. Preserve legacy signature until callers migrate.

## accruals.rs

Blob `7ab40d83ff61a2f4c4705271742092f341391c69`.

- `pub fn committed_accrual(graph: &(impl Graph + ?Sized), scope: &BookScope, request: &Value) -> Result<Option<Value>, StoreError>` — proposed `src/execution/outcome_resolution.rs`. Preserve legacy signature until callers migrate.

- `pub fn record_accrual(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>` — proposed `src/treatments/accruals.rs`. Preserve legacy signature until callers migrate.

- `pub fn committed_accrual_reversal(graph: &(impl Graph + ?Sized), scope: &BookScope, request: &Value) -> Result<Option<Value>, StoreError>` — proposed `src/execution/outcome_resolution.rs`. Preserve legacy signature until callers migrate.

- `pub fn reverse_accrual(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>` — proposed `src/treatments/accruals.rs`. Preserve legacy signature until callers migrate.

- `pub fn list_accruals<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>` — proposed `src/api/queries.rs`. Preserve legacy signature until callers migrate.

- `pub fn committed_prepayment(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Option<Value>, StoreError>` — proposed `src/execution/outcome_resolution.rs`. Preserve legacy signature until callers migrate.

- `pub fn record_prepayment(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>` — proposed `src/treatments/expenses.rs`. Preserve legacy signature until callers migrate.

- `pub fn committed_prepayment_release(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Option<Value>, StoreError>` — proposed `src/execution/outcome_resolution.rs`. Preserve legacy signature until callers migrate.

- `pub fn release_prepayment(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>` — proposed `src/treatments/expenses.rs`. Preserve legacy signature until callers migrate.

- `pub fn list_prepayments<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>` — proposed `src/api/queries.rs`. Preserve legacy signature until callers migrate.
