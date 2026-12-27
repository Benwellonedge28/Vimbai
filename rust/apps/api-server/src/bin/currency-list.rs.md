# currency-list.rs

## As built, 2026-12-27

A tool for whoever looks after an installation. `export NUMBER` writes the built-in list to be edited, `seal FILE` writes it again with the identity of what it
now holds, and `check FILE` says what is new in it or why it cannot be used.

| Rule | Where it is tested |
| --- | --- |
| A list is exported, edited, sealed and checked | `new_money_is_taken_from_a_file_and_a_bad_file_changes_nothing` in `rust/apps/api-server/tests/currency_list_update_http.rs` |
| A list that was edited and not sealed is refused | Same test |
