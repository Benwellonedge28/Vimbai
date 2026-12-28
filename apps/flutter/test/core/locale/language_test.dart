// The app in French, Portuguese and Spanish.
//
// Every service a Book offers has its words in each language, a word a language does not have falls back to English and is never
// blank, and choosing a language changes the words and the writing of amounts at once.
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:vimbai_mobile_client/app/book_services_catalog.dart';
import 'package:vimbai_mobile_client/core/locale/held_locales.g.dart';
import 'package:vimbai_mobile_client/core/locale/language.dart';
import 'package:vimbai_mobile_client/core/locale/language_page.dart';
import 'package:vimbai_mobile_client/core/locale/locale_symbols.dart';

void main() {
  LocaleSymbols held(String tag) =>
      heldLocales.firstWhere((one) => one.tag == tag);

  test(
    'every service of every kind of Book has its words in each language',
    () {
      final english = <String>{};
      for (final tier in kTierLabels.keys) {
        english.add(kTierLabels[tier]!);
        for (final one in servicesForTier(tier)) {
          english
            ..add(one.title)
            ..add(one.description);
        }
      }
      for (final entry in heldWords.entries) {
        final missing = english.where((one) => !entry.value.containsKey(one));
        expect(missing, isEmpty, reason: '${entry.key} lacks $missing');
      }
      final keys = heldWords.values.map((one) => one.keys.toSet()).toList();
      expect(keys.every((one) => one.length == keys.first.length), isTrue);
    },
  );

  test(
    'a region uses its language and a word not held falls back to English',
    () {
      expect(wordsIn('fr-CA', 'Balance sheet'), 'Bilan');
      expect(wordsIn('pt-PT', 'Payroll'), 'Folha de pagamento');
      expect(wordsIn('es', 'Something new'), 'Something new');
      expect(wordsIn('de', 'Balance sheet'), 'Balance sheet');
      expect(heldFor('pt_BR')?.tag, 'pt');
      expect(heldFor('de-DE'), isNull);
    },
  );

  testWidgets('choosing a language changes the words and the amounts at once', (
    tester,
  ) async {
    SharedPreferences.setMockInitialValues({});
    tester.view.physicalSize = const Size(800, 2400);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    final language = Language(held('fr'));
    await tester.pumpWidget(
      LanguageScope(
        language: language,
        child: const MaterialApp(home: LanguagePage()),
      ),
    );
    expect(find.text('Langue'), findsOneWidget);
    expect(
      tester.widget<Text>(find.byKey(const Key('sample-amount'))).data,
      '1\u202F234\u202F567,50\u00A0USD',
    );
    await tester.tap(find.text('Português'));
    await tester.pumpAndSettle();
    expect(find.text('Idioma'), findsOneWidget);
    expect(
      tester.widget<Text>(find.byKey(const Key('sample-amount'))).data,
      'USD\u00A01.234.567,50',
    );
    final prefs = await SharedPreferences.getInstance();
    expect(prefs.getString('language'), 'pt');
  });
}
