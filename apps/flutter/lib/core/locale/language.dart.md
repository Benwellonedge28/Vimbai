# core/locale/language.dart

## As built, 2026-12-28

`Language`, the language the app is shown in, kept on the phone; `LanguageScope`, which puts it where every page can reach it; and `context.say`,
`context.numbers` and `context.amount`. A word the language does not have falls back through its parents to English, never blank. Until a person
chooses, the phone's own language is used when it is held, and English otherwise.

| Rule | Where it is tested |
| --- | --- |
| Every service of every kind of Book has its words in each language | "every service of every kind of Book has its words in each language" in `apps/flutter/test/core/locale/language_test.dart` |
| A region uses its language and a word not held falls back to English | "a region uses its language and a word not held falls back to English" in the same file |
