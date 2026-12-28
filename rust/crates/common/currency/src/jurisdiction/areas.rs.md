# jurisdiction/areas.rs

## As built, 2026-12-27

Vimbai's own table of 244 places: two letters, an English name, and the money each one uses. Members of a monetary union have no money in this table; that
follows from their membership in `monetary_unions/shared_currency.rs`.

The money of every place was compared with a published copy of the ISO 4217 list. The differences are places without inhabitants, units that are not
ordinary money, and former money that this table keeps and that list does not. The list itself is not copied.

The names belong to the specialist for jurisdictions. They move there when it is built.

| Rule | Where it is tested |
| --- | --- |
| Every place has a name and an official money today, and every member of a union is in the table | `every_place_has_a_name_and_a_money` |
| Days are given only where a source gives them | `the_dollar_in_zimbabwe_was_interrupted` in `usage_history.rs` |
