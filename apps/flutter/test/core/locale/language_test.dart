// The app in French, Portuguese and Spanish.
//
// Every service a Book offers has its words in each language, a word a language does not have falls back to English and is never
// blank, and choosing a language changes the words and the writing of amounts at once.
import 'dart:io';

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

  test('every word a page says has its words in each language', () {
    final said = RegExp(r"context\.say(?:With)?\(\s*'((?:[^'\\]|\\.)*)'");
    final english = <String, String>{};
    for (final file in Directory('lib').listSync(recursive: true)) {
      if (file is! File || !file.path.endsWith('.dart')) continue;
      for (final one in said.allMatches(file.readAsStringSync())) {
        english[one
                .group(1)!
                .replaceAll(r"\'", "'")
                .replaceAll(r'\$', r'$')
                .replaceAll(r'\\', r'\')] =
            file.path;
      }
    }
    expect(english, isNotEmpty);
    for (final entry in heldWords.entries) {
      final missing = english.keys.where(
        (one) => !entry.value.containsKey(one),
      );
      expect(
        missing,
        isEmpty,
        reason:
            '${entry.key} lacks ${missing.map((one) => '"$one" (${english[one]})')}',
      );
    }
  });

  test('every translated sentence keeps the same parts to fill in', () {
    final part = RegExp(r'\{[a-z]+\}');
    Set<String> parts(String words) =>
        part.allMatches(words).map((one) => one.group(0)!).toSet();
    for (final entry in heldWords.entries) {
      for (final words in entry.value.entries) {
        expect(
          parts(words.value),
          parts(words.key),
          reason: '${entry.key}: "${words.value}" for "${words.key}"',
        );
      }
    }
  });

  testWidgets('a sentence with parts is said in the chosen language', (
    tester,
  ) async {
    late String said;
    await tester.pumpWidget(
      LanguageScope(
        language: Language(held('es')),
        child: Builder(
          builder: (context) {
            said = context.sayWith('Due on {day}', {'day': '2027-03-31'});
            return const SizedBox();
          },
        ),
      ),
    );
    expect(said, 'Vencida el 2027-03-31');
  });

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
