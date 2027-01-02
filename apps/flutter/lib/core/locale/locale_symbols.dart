// How a language writes numbers and amounts, every digit kept.
//
// The languages themselves are in held_locales.g.dart, written by the engine from its one register, so the app and the engine write
// a number the same way. An amount arrives as exact text such as "1234.50" and is written from its digits; it never passes through a
// double, so no digit is lost.

/// One language as the engine's register holds it.
class LocaleSymbols {
  const LocaleSymbols({
    required this.tag,
    required this.ownName,
    required this.parent,
    required this.decimal,
    required this.group,
    required this.minus,
    required this.primaryGroup,
    required this.secondaryGroup,
    required this.minimumGrouping,
    required this.codeBefore,
  });

  final String tag;

  /// Its name as its own speakers write it.
  final String ownName;
  final String? parent;
  final String decimal;
  final String group;
  final String minus;
  final int primaryGroup;
  final int secondaryGroup;
  final int minimumGrouping;

  /// True when the currency code comes before the amount, as in "USD 1,234.50".
  final bool codeBefore;

  /// The language tag's first part, such as "pt" for "pt-PT".
  String get language => tag.split('-').first;
}

/// Text that is not an exact number. It is never shown as zero.
class NotANumber implements Exception {
  const NotANumber(this.said);

  final String said;

  @override
  String toString() => '"$said" is not a number written like -1234.50';
}

final RegExp _exact = RegExp(r'^(-?)(\d+)(?:\.(\d+))?$');

String _grouped(String whole, LocaleSymbols symbols) {
  if (whole.length < symbols.primaryGroup + symbols.minimumGrouping) {
    return whole;
  }
  final groups = <String>[];
  var end = whole.length;
  var size = symbols.primaryGroup;
  while (end > 0) {
    final start = end - size < 0 ? 0 : end - size;
    groups.insert(0, whole.substring(start, end));
    end = start;
    size = symbols.secondaryGroup;
  }
  return groups.join(symbols.group);
}

/// The number with every digit, in the language's writing. With [atLeast], zeros are added up to that many decimal places and
/// zeros past it are left off; a digit that is not zero is never left off.
String writeNumber(String exact, LocaleSymbols symbols, {int? atLeast}) {
  final match = _exact.firstMatch(exact.trim());
  if (match == null) throw NotANumber(exact);
  var whole = match.group(2)!.replaceFirst(RegExp(r'^0+(?=\d)'), '');
  var fraction = match.group(3) ?? '';
  if (atLeast != null) {
    while (fraction.length > atLeast && fraction.endsWith('0')) {
      fraction = fraction.substring(0, fraction.length - 1);
    }
    fraction = fraction.padRight(atLeast, '0');
  }
  final zero =
      RegExp(r'^0*$').hasMatch(whole) && RegExp(r'^0*$').hasMatch(fraction);
  final sign = match.group(1)!.isNotEmpty && !zero ? symbols.minus : '';
  whole = whole.isEmpty ? '0' : whole;
  final text = _grouped(whole, symbols);
  return fraction.isEmpty
      ? '$sign$text'
      : '$sign$text${symbols.decimal}$fraction';
}

/// The amount with at least the currency's decimal places and every digit beyond them, and its code where the language puts it.
String writeAmount(
  String exact,
  String currency,
  int places,
  LocaleSymbols symbols,
) {
  final number = writeNumber(exact, symbols, atLeast: places);
  if (!symbols.codeBefore) return '$number\u00A0$currency';
  if (number.startsWith(symbols.minus)) {
    return '${symbols.minus}$currency\u00A0${number.substring(symbols.minus.length)}';
  }
  return '$currency\u00A0$number';
}
