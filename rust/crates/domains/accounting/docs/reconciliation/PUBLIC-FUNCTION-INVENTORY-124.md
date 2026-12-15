# Batch 124 — verified public declarations
Pinned commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575. Both files retrieved through EOF. Text extraction, not compiler certification.

## facts.rs — a695b39eb030e78d169dd4c7f938b6527d2e79a0
```rust
pub fn record_fact<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
```
Proposed destination: engine recognition and neutral fact admission; compatibility wrapper retains existing interface. Canonical economic event references come from Common, not a duplicate schema.

## measures.rs — dc3b7145293f51943be5b280100db4183e46ec63
```rust
pub fn default_measures() -> Vec<Value>
pub fn install_default_measures<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError>
pub fn list_measures<G: Graph + ?Sized>(graph: &G, scope: &BookScope, query: &Value) -> Result<Value, StoreError>
pub fn create_measure<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value) -> Result<Value, StoreError>
pub fn delete_measure<G: Graph + ?Sized>(graph: &G, scope: &BookScope, name: &str) -> Result<Value, StoreError>
```
Proposed destinations: statement definitions, policy versions, query interface and compatibility wrappers. Accounting owns financial measure semantics; delegate generic arithmetic and eligible compositions. No consumer allowlist. Preserve versioned definitions, dependencies and snapshot evidence.

Six declarations; cumulative 230 across 41 of 43 non-root modules. Methods, macros, caller compatibility and compilation remain unverified.
