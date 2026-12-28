# src/service_inventory.rs

## As built, 2026-12-27

The addresses of the stock register. The rules are in `rust/crates/domains/inventory`.

| Address | What it does |
| --- | --- |
| `GET /inventory/units` | The everyday units, or with `search` every unit called that way |
| `GET`, `POST /inventory/items` | Everything in stock; something new to keep in stock |
| `GET /inventory/items/{code}` | One item, and with `unit` how much that is in another unit or in packages |
| `PUT /inventory/items/{code}/packages` | What a package holds from now on |
| `GET`, `POST /inventory/items/{code}/movements` | What came in and went out; one more |
| `POST /inventory/items/{code}/movements/{id}/take-back` | Takes a movement back |

Tested in `tests/inventory_units_http.rs`.
