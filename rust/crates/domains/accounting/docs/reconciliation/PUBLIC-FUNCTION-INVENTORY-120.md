# Public function inventory 120

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Complete source reads through MRM; whitespace-normalised signatures, not compiler certification. Destinations proposed; preserve legacy entry points until callers verified.

## fx_balances.rs
Blob `f9ec91124a9f9b964202d11c5eba707de0c0cf45`. Proposed semantic owner `src/treatments/foreign_currency.rs`; queries delegate authoritative retrieval.

```rust
pub fn outstanding_after(document: &ForeignDocument, settled: &Money) -> Outstanding
pub fn by_currency(documents: Vec<ForeignDocument>) -> Vec<CurrencyTotal>
pub fn settled_for<G: Graph + ?Sized>(graph: &G, scope: &BookScope, currency: &str, document: &str) -> Result<Money, StoreError>
pub fn fx_balances<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError>
```

## bad_debts.rs
Blob `6869405c70bf1771731079bb436f81eea6e2c6ec`. Proposed semantic owner `src/treatments/receivables.rs`; queries delegate authoritative retrieval.

```rust
pub fn write_off(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn list_written_off<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>
```

## doubtful_debts.rs
Blob `61092bbbf86621edebf48b774bf6c572edd73ea6`. Proposed semantic owner `src/treatments/receivables.rs`; queries delegate authoritative retrieval.

```rust
pub fn provide(graph: &(impl Graph + ?Sized), scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn list_provisions<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>
```

## tax_ledger.rs
Blob `6dd7bab7151b1687656b7060d1582df4a88effe6`. Proposed semantic owner `src/treatments/tax.rs`; queries delegate authoritative retrieval.

```rust
pub fn tax_ledger<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>
pub fn settle_tax<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
```
