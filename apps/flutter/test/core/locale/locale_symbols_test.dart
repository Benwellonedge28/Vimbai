// The app writes every amount as the engine does, in every language the engine holds.
//
// The expected file is written by the engine (rust/crates/common/internationalisation/tests/interoperability/flutter_conformance.rs),
// never by the app.
import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:vimbai_mobile_client/core/locale/held_locales.g.dart';
import 'package:vimbai_mobile_client/core/locale/locale_symbols.dart';

void main() {
  final cases =
      jsonDecode(
            File('test/core/locale/expected_amounts.json').readAsStringSync(),
          )
          as List;

  LocaleSymbols held(String tag) =>
      heldLocales.firstWhere((one) => one.tag == tag);

  test('every amount is written as the engine writes it', () {
    expect(cases, isNotEmpty);
    for (final one in cases.cast<Map<String, dynamic>>()) {
      final symbols = held(one['locale'] as String);
      final amount = one['amount'] as String;
      expect(writeNumber(amount, symbols), one['number'], reason: '$one');
      expect(
        writeAmount(
          amount,
          one['currency'] as String,
          one['places'] as int,
          symbols,
        ),
        one['money'],
        reason: '$one',
      );
    }
  });

  test('a number that is not exact text is refused, never shown as zero', () {
    expect(() => writeNumber('1.2e3', held('en')), throwsA(isA<NotANumber>()));
    expect(() => writeNumber('', held('en')), throwsA(isA<NotANumber>()));
  });

  test('every language the engine holds is here with its own name', () {
    expect(
      heldLocales.map((one) => one.language).toSet(),
      containsAll(['en', 'fr', 'pt', 'es']),
    );
    expect(held('pt').ownName, 'Português');
  });
}
