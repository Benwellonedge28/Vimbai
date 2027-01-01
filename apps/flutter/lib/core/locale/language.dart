// The language the app is shown in, and the words and number writing that go with it.
//
// A person chooses the language; until they do, the phone's own language is used when the engine holds it, and English otherwise.
// A word the chosen language does not have yet is shown in the language it falls back to, ending in English, so nothing is ever
// blank. Amounts are written with every digit, the way the chosen language writes them.
import 'package:flutter/material.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:vimbai_mobile_client/core/locale/held_locales.g.dart';
import 'package:vimbai_mobile_client/core/locale/locale_symbols.dart';
import 'package:vimbai_mobile_client/core/locale/words/words_es.dart';
import 'package:vimbai_mobile_client/core/locale/words/words_fr.dart';
import 'package:vimbai_mobile_client/core/locale/words/words_pt.dart';

/// The app's words in each language it holds, by their English words. English needs no table.
const Map<String, Map<String, String>> heldWords = {
  'fr': wordsFr,
  'pt': wordsPt,
  'es': wordsEs,
};

LocaleSymbols? _held(String tag) {
  for (final one in heldLocales) {
    if (one.tag == tag) return one;
  }
  return null;
}

/// The language held for a tag the phone or a person gives, such as "pt_BR": the tag itself, or its language alone, or none.
LocaleSymbols? heldFor(String tag) {
  final dashed = tag.replaceAll('_', '-');
  return _held(dashed) ?? _held(dashed.split('-').first);
}

/// The words in this language, or in the nearest language it falls back to, or the English words as they are.
String wordsIn(String tag, String english) {
  String? at = tag;
  while (at != null) {
    final found =
        heldWords[at]?[english] ?? heldWords[at.split('-').first]?[english];
    if (found != null) return found;
    at = _held(at)?.parent;
  }
  return english;
}

class Language extends ChangeNotifier {
  Language(this._symbols);

  static const String _key = 'language';

  LocaleSymbols _symbols;

  LocaleSymbols get symbols => _symbols;

  Locale get locale {
    final parts = _symbols.tag.split('-');
    return Locale(parts.first, parts.length > 1 ? parts.last : null);
  }

  /// The language chosen before, or the phone's own when the engine holds it, or English.
  static Future<Language> load(Locale phone) async {
    final prefs = await SharedPreferences.getInstance();
    final chosen = prefs.getString(_key);
    final symbols =
        (chosen == null ? null : _held(chosen)) ??
        heldFor(phone.toLanguageTag()) ??
        _held('en')!;
    return Language(symbols);
  }

  Future<void> choose(LocaleSymbols chosen) async {
    _symbols = chosen;
    notifyListeners();
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(_key, chosen.tag);
  }

  String say(String english) => wordsIn(_symbols.tag, english);
}

/// Puts the language where every page can reach it.
class LanguageScope extends InheritedNotifier<Language> {
  const LanguageScope({
    super.key,
    required Language language,
    required super.child,
  }) : super(notifier: language);

  static Language? maybeOf(BuildContext context) =>
      context.dependOnInheritedWidgetOfExactType<LanguageScope>()?.notifier;
}

extension Say on BuildContext {
  /// These English words in the app's language. Outside a language scope, as in a page's own test, the English words.
  String say(String english) =>
      LanguageScope.maybeOf(this)?.say(english) ?? english;

  /// A sentence with parts filled in, such as "Due on {day}": the English template is looked up in the app's language, then each
  /// `{name}` is replaced by its value. A language that moves the parts around keeps the same names.
  String sayWith(String english, Map<String, String> values) {
    var said = say(english);
    values.forEach((name, value) => said = said.replaceAll('{$name}', value));
    return said;
  }

  /// How the app's language writes numbers.
  LocaleSymbols get numbers =>
      LanguageScope.maybeOf(this)?.symbols ?? _held('en')!;

  /// An exact amount such as "1234.50" with its currency, every digit kept, in the app's language.
  String amount(String exact, String currency, {int places = 2}) =>
      writeAmount(exact, currency, places, numbers);
}
