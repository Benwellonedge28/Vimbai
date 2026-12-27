// The currencies this Book keeps money in, and every currency in the world it could choose.
//
// A currency is not a name alone: it declares how many decimal places its money has, and that is what keeps an amount
// exact. The app never decides that itself. It reads the world's catalogue from the engine and asks the engine to add
// the one the owner picks, so the places are the engine's answer rather than a guess of two.
import 'dart:convert';

import 'package:flutter/foundation.dart';
import 'package:http/http.dart' as http;
import 'package:vimbai_mobile_client/app/config.dart';
import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/core/api/session_token.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';

/// One currency the world uses: its code, its name, and how many decimal places its money has.
class IsoCurrency {
  const IsoCurrency({
    required this.code,
    required this.name,
    required this.decimalPlaces,
    this.inUse = true,
    this.replacedBy = '',
    this.usedIn = const [],
    this.pieces = const [],
    this.exchangedAt = const [],
    this.otherNames = const [],
    this.symbol = '',
  });

  final String code;
  final String name;

  /// Null when the engine did not say. It is never taken for two.
  final int? decimalPlaces;

  /// False for money that has been withdrawn, such as the Bulgarian lev. Old documents still name it.
  final bool inUse;

  /// The code of the money that came after it, or empty.
  final String replacedBy;

  /// The countries and territories where it is money today, by name.
  final List<String> usedIn;

  /// The notes and coins the engine has on record, the largest first. Empty when it has none.
  final List<CashPiece> pieces;

  /// Where money that has ended can still be handed in, in words.
  final List<String> exchangedAt;

  /// Other names it is found by, such as "Renminbi" or "eNaira". They are never shown as its name.
  final List<String> otherNames;

  /// The sign that tells it apart, such as "US\$", or its code.
  final String symbol;

  factory IsoCurrency.fromJson(Map<String, dynamic> json) => IsoCurrency(
    code: (json['code'] as String?) ?? '',
    name: (json['name'] as String?) ?? '',
    decimalPlaces: _places(json['decimal_places']),
    inUse: json['in_use'] != false,
    replacedBy: (json['replaced_by'] as String?) ?? '',
    usedIn: _names(json['used_in']),
    pieces: _pieces(json['notes_and_coins']),
    exchangedAt: _exchanges(json['exchanged_at']),
    otherNames: [
      for (final list in [json['other_names'], json['digital_forms']])
        if (list is List<dynamic>) ...list.whereType<String>(),
    ],
    symbol: (json['symbol'] as String?) ?? '',
  );

  /// "two decimal places", "no decimal places", "three decimal places".
  String get placesWord => switch (decimalPlaces) {
    null => 'decimal places not known',
    0 => 'no decimal places',
    1 => 'one decimal place',
    2 => 'two decimal places',
    3 => 'three decimal places',
    4 => 'four decimal places',
    _ => '$decimalPlaces decimal places',
  };

  /// "No longer used, replaced by EUR", or empty for money in use.
  String get ended {
    if (inUse) return '';
    final said = replacedBy.isEmpty
        ? 'No longer used'
        : 'No longer used, replaced by $replacedBy';
    return [
      said,
      if (exchangedAt.isNotEmpty) 'Exchanged at ${exchangedAt.join(', ')}',
    ].join('. ');
  }

  /// "South Africa, Lesotho and 2 more", or empty when the engine did not say.
  String get placesUsed => switch (usedIn) {
    [] => '',
    [final one] => one,
    [final one, final two] => '$one and $two',
    [final one, final two, ...final rest] =>
      '$one, $two and ${rest.length} more',
  };

  /// Whether [text] is its sign, or part of the code, a name, or the name of a country that uses it.
  bool matches(String text) {
    final wanted = text.trim().toLowerCase();
    return wanted.isEmpty ||
        symbol.toLowerCase() == wanted ||
        code.toLowerCase().contains(wanted) ||
        name.toLowerCase().contains(wanted) ||
        otherNames.any((one) => one.toLowerCase().contains(wanted)) ||
        usedIn.any((place) => place.toLowerCase().contains(wanted));
  }

  /// "US Dollar (USD), money in two decimal places."
  String get reading => '$name ($code), $placesWord.';
}

/// What a money of one's own can be, in the engine's word and in plain words.
enum OwnMoneyKind {
  local('local', 'Used in one town or area'),
  mutualCredit('mutual_credit', 'Credit between members'),
  timeBased('time_based', 'Hours of work'),
  cooperative('cooperative', 'Kept by a cooperative'),
  private('private', 'Kept by one organisation, such as vouchers');

  const OwnMoneyKind(this.word, this.inWords);

  final String word;
  final String inWords;
}

/// Money that a group of people keeps among themselves.
class OwnMoney {
  const OwnMoney({
    required this.code,
    required this.name,
    required this.community,
    required this.kind,
    required this.decimalPlaces,
    this.minutes,
  });

  final String code;
  final String name;
  final String community;
  final OwnMoneyKind kind;
  final int decimalPlaces;

  /// How many minutes of work one unit stands for. Only for [OwnMoneyKind.timeBased].
  final int? minutes;

  Map<String, dynamic> toJson() => {
    'code': code,
    'name': name,
    'community': community,
    'kind': kind.word,
    'decimal_places': decimalPlaces,
    if (minutes != null) 'minutes': minutes,
  };
}

/// One note or coin of a currency.
class CashPiece {
  const CashPiece({required this.face, required this.isCoin});

  final ExactAmount face;
  final bool isCoin;
}

List<CashPiece> _pieces(Object? rows) => [
  if (rows is List<dynamic>)
    for (final row in rows)
      if (row is Map<String, dynamic> &&
          ExactAmount.fromJson(row['face']).isReadable)
        CashPiece(
          face: ExactAmount.fromJson(row['face']),
          isCoin: row['kind'] == 'coin',
        ),
];

List<String> _exchanges(Object? rows) => [
  if (rows is List<dynamic>)
    for (final row in rows)
      if (row is Map<String, dynamic> && row['at'] is String)
        row['until'] is String
            ? '${row['at']} until ${row['until']}'
            : '${row['at']} without a time limit',
];

List<String> _names(Object? places) => [
  if (places is List<dynamic>)
    for (final place in places)
      if (place is Map<String, dynamic> && place['name'] is String)
        place['name'] as String,
];

int? _places(Object? value) {
  if (value is int) return value;
  if (value is String) return int.tryParse(value);
  return null;
}

/// The currencies this Book keeps, as the engine holds them.
class CurrencyBook {
  const CurrencyBook(this.held);

  final List<IsoCurrency> held;

  static const CurrencyBook none = CurrencyBook([]);

  bool get empty => held.isEmpty;

  /// True when the Book already keeps this currency, so the offer is not made twice.
  bool holds(String code) =>
      held.any((one) => one.code.toUpperCase() == code.toUpperCase());

  factory CurrencyBook.fromJson(Object? body) {
    final rows = switch (body) {
      List<dynamic> list => list,
      Map<String, dynamic> map when map['currencies'] is List =>
        map['currencies'] as List<dynamic>,
      _ => const <dynamic>[],
    };
    return CurrencyBook([
      for (final row in rows)
        if (row is Map<String, dynamic> && (row['is_active'] ?? true) != false)
          IsoCurrency.fromJson(row),
    ]);
  }
}

/// One change of the money a Book keeps.
class MoneyChange {
  const MoneyChange({
    required this.from,
    required this.to,
    required this.rate,
    required this.day,
  });

  final String from;
  final String to;

  /// What one of the old money is worth in the new, every digit as the engine sent it.
  final String rate;
  final String day;

  factory MoneyChange.fromJson(Map<String, dynamic> json) => MoneyChange(
    from: '${json['from_currency'] ?? ''}',
    to: '${json['to_currency'] ?? ''}',
    rate: '${json['exchange_rate'] ?? ''}',
    day: '${json['changed_at'] ?? ''}',
  );
}

/// The money a Book keeps now, and what it kept before.
class BookMoney {
  const BookMoney({required this.code, this.changes = const []});

  final String code;

  /// Oldest first.
  final List<MoneyChange> changes;

  factory BookMoney.fromJson(Object? body) {
    if (body is! Map<String, dynamic> || body['currency'] is! String) {
      throw const FormatException('The answer does not name a currency.');
    }
    final rows = body['changes'];
    return BookMoney(
      code: body['currency'] as String,
      changes: [
        if (rows is List)
          for (final row in rows)
            if (row is Map<String, dynamic>) MoneyChange.fromJson(row),
      ],
    );
  }
}

/// Reads the Book's currencies and the world's catalogue, and adds one when the owner picks it.
class CurrencyService {
  CurrencyService._();

  static final CurrencyService instance = CurrencyService._();

  /// A second instance for a test that needs a transport of its own.
  CurrencyService.fresh();

  static const String _base = AppConfig.currencyRoute;

  http.Client _client = http.Client();

  @visibleForTesting
  void useClient(http.Client client) => _client = client;

  String? _token;

  @visibleForTesting
  void setAuthToken(String token) => _token = token;

  Map<String, String> get _headers => {
    'Content-Type': 'application/json',
    if (SessionToken.or(_token) != null)
      'Authorization': 'Bearer ${SessionToken.or(_token)}',
    ...BookContext.instance.headers(),
  };

  /// Every currency in the world, so the owner chooses from the list rather than typing a code.
  Future<List<IsoCurrency>> catalogue() async {
    final answer = await _client.get(
      Uri.parse('$_base/currencies/catalogue'),
      headers: _headers,
    );
    if (answer.statusCode != 200) {
      throw Exception(_reason(answer.body, answer.statusCode));
    }
    final body = jsonDecode(answer.body);
    final rows = switch (body) {
      List<dynamic> list => list,
      Map<String, dynamic> map when map['currencies'] is List =>
        map['currencies'] as List<dynamic>,
      _ => const <dynamic>[],
    };
    return [
      for (final row in rows)
        if (row is Map<String, dynamic>) IsoCurrency.fromJson(row),
    ];
  }

  /// The currencies this Book keeps.
  Future<CurrencyBook> read() async {
    final answer = await _client.get(
      Uri.parse('$_base/currencies'),
      headers: _headers,
    );
    if (answer.statusCode != 200) {
      throw Exception(_reason(answer.body, answer.statusCode));
    }
    return CurrencyBook.fromJson(jsonDecode(answer.body));
  }

  /// Add a currency by its code. The engine fills in the name and the places that money actually has, and says why
  /// when it will not.
  Future<void> add(String code, {String today = ''}) async {
    final answer = await _client.post(
      Uri.parse('$_base/currencies'),
      headers: _headers,
      body: jsonEncode({'code': code, if (today.isNotEmpty) 'today': today}),
    );
    if (answer.statusCode != 200 && answer.statusCode != 201) {
      throw Exception(_reason(answer.body, answer.statusCode));
    }
  }

  /// Add a money of one's own. The engine decides whether the code is free.
  Future<void> addOwn(OwnMoney money, {String today = ''}) async {
    final answer = await _client.post(
      Uri.parse('$_base/currencies'),
      headers: _headers,
      body: jsonEncode({
        ...money.toJson(),
        if (today.isNotEmpty) 'today': today,
      }),
    );
    if (answer.statusCode != 200 && answer.statusCode != 201) {
      throw Exception(_reason(answer.body, answer.statusCode));
    }
  }

  static const String _bookMoney = '${AppConfig.accountingRoute}/book-currency';

  /// Which money this Book keeps, with every change of it.
  Future<BookMoney> bookMoney() async {
    final answer = await _client.get(Uri.parse(_bookMoney), headers: _headers);
    if (answer.statusCode != 200) {
      throw Exception(_reason(answer.body, answer.statusCode));
    }
    return BookMoney.fromJson(jsonDecode(answer.body));
  }

  /// Keep the Book in [code] from now on. [rate] goes as it was typed, so no digit is lost. [turnedRound] means it says how many of
  /// the old money make one of the new.
  Future<BookMoney> changeBookMoney(
    String code, {
    String rate = '',
    bool turnedRound = false,
  }) async {
    final answer = await _client.post(
      Uri.parse(_bookMoney),
      headers: _headers,
      body: jsonEncode({
        'currency': code,
        if (rate.isNotEmpty)
          (turnedRound ? 'old_units_for_one' : 'exchange_rate'): rate,
      }),
    );
    if (answer.statusCode != 200 && answer.statusCode != 201) {
      throw Exception(_reason(answer.body, answer.statusCode));
    }
    return BookMoney.fromJson(jsonDecode(answer.body));
  }

  String _reason(String body, int status) {
    try {
      final decoded = jsonDecode(body);
      if (decoded is Map<String, dynamic>) {
        for (final key in ['detail', 'error', 'message']) {
          final said = decoded[key];
          if (said is String && said.trim().isNotEmpty) return said;
        }
      }
    } catch (_) {
      // the body was not the engine speaking; the status is all there is
    }
    return 'The currencies could not be read just now. ($status)';
  }
}
