# Public function inventory 114
Pinned commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575. Complete source retrieval for two modules. Whitespace normalized; not compiler-certified.

## intercompany.rs
Blob e5a940b09b6e7def22565f1cef7a34a643f8a1a7
```rust
pub fn create_entity<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn list_entities<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError>
pub fn create_transaction<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn list_transactions<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>
pub fn match_transactions<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn list_eliminations<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError>
```
## revenue_recognition.rs
Blob a32435b6e21d9f6351c3a9052b122ceaac45dd79
```rust
pub fn allocate_price(total: &Money, rows: &mut [Obligation])
pub fn recognise(row: &mut Obligation, asked: &Money) -> Money
pub fn create_contract<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn recognise_revenue<G: Graph + ?Sized>(graph: &G, scope: &BookScope, contract_id: &str, obligation_id: &str, asked: &Money, payload: &Value) -> Result<Value, StoreError>
pub fn list_contracts<G: Graph + ?Sized>(graph: &G, scope: &BookScope, company_id: &str) -> Result<Value, StoreError>
pub fn revenue_summary<G: Graph + ?Sized>(graph: &G, scope: &BookScope, company_id: &str) -> Result<Value, StoreError>
pub fn required_amount(payload: &Value, key: &str) -> Result<Money, StoreError>
```
Six modules and 39 signatures cumulative. Four other attempted module reads were not completed due to tool-call budget. No caller verification or executable tests.
