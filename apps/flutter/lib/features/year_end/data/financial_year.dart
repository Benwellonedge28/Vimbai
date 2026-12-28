// When this Book's year starts. It need not be January.
//
// The engine works out every year, its months and its quarters. The app asks for the year a day is in and never assumes one.
import 'dart:convert';

import 'package:http/http.dart' as http;
import 'package:vimbai_mobile_client/app/config.dart';
import 'package:vimbai_mobile_client/core/api/session_token.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';
import 'package:vimbai_mobile_client/features/trend/data/month_trend.dart'
    show endOfMonth, monthNames, monthsSoFar;

/// A day in words: 1 July 2026.
String yearDayWords(DateTime day) =>
    '${day.day} ${monthNames[day.month - 1]} ${day.year}';

/// A month of the Book's own, which is closed as one. In a Book whose year starts on the 15th it runs from the 15th to the 14th.
class BookPeriod {
  const BookPeriod({
    required this.name,
    required this.first,
    required this.last,
    required this.closed,
  });

  /// `2026-11`, or `2026-07-15/2026-08-14`.
  final String name;
  final DateTime first;
  final DateTime last;
  final bool closed;
}

/// One financial year, or one quarter of it.
class FinancialYear {
  const FinancialYear({
    required this.name,
    required this.first,
    required this.last,
    this.quarters = const [],
    this.periods = const [],
  });

  /// `2027` for a year that ends in 2027. When two years end in 2027 it has the month too: `2027-06`.
  final String name;
  final DateTime first;
  final DateTime last;

  /// The first and last day of each quarter.
  final List<(DateTime, DateTime)> quarters;

  /// What is closed one by one before the year is.
  final List<BookPeriod> periods;

  factory FinancialYear.fromJson(Map<String, dynamic> json) => FinancialYear(
    name: json['year'] as String,
    first: DateTime.parse(json['first_day'] as String),
    last: DateTime.parse(json['last_day'] as String),
    quarters: [
      for (final one in (json['quarters'] as List?) ?? const [])
        (
          DateTime.parse((one as Map)['first_day'] as String),
          DateTime.parse(one['last_day'] as String),
        ),
    ],
    periods: [
      for (final one in (json['periods'] as List?) ?? const [])
        BookPeriod(
          name: (one as Map)['period'] as String,
          first: DateTime.parse(one['first_day'] as String),
          last: DateTime.parse(one['last_day'] as String),
          closed: one['closed'] as bool,
        ),
    ],
  );

  /// January to December.
  factory FinancialYear.calendar(int year) => FinancialYear(
    name: '$year',
    first: DateTime(year),
    last: DateTime(year, 12, 31),
    quarters: [
      for (var month = 1; month <= 12; month += 3)
        (DateTime(year, month), DateTime(year, month + 3, 0)),
    ],
  );

  /// `2026`, `July 2026 to June 2027`, or both days when the year does not start on the 1st.
  String get words {
    if (first.month == 1 && last.month == 12 && first.year == last.year) {
      return '${first.year}';
    }
    if (first.day != 1 ||
        DateTime(last.year, last.month, last.day + 1).day != 1) {
      return '${yearDayWords(first)} to ${yearDayWords(last)}';
    }
    return '${monthNames[first.month - 1]} ${first.year} to '
        '${monthNames[last.month - 1]} ${last.year}';
  }

  /// The first and last day of each month of this year up to the one [today] is in. They are the Book's own months, so in a year from
  /// 15 July each runs from the 15th to the 14th and nothing of the year before is in them.
  List<(DateTime, DateTime)> monthsUpTo(DateTime today) => periods.isEmpty
      ? [
          for (final start in monthsSoFar(first, today))
            (start, endOfMonth(start)),
        ]
      : [
          for (final one in periods)
            if (!one.first.isAfter(today)) (one.first, one.last),
        ];

  /// The first day of the quarter [day] is in.
  DateTime quarterStart(DateTime day) {
    final date = DateTime(day.year, day.month, day.day);
    return quarters
        .lastWhere((one) => !one.$1.isAfter(date), orElse: () => (first, last))
        .$1;
  }
}

/// The year a day is in, the ones beside it, and the day years start on.
class BookYears {
  const BookYears({
    required this.firstMonth,
    this.firstDay = 1,
    required this.year,
    required this.before,
    required this.after,
  });

  final int firstMonth;
  final int firstDay;
  final FinancialYear year;
  final FinancialYear before;
  final FinancialYear after;

  factory BookYears.fromJson(Map<String, dynamic> json) {
    FinancialYear one(String key) =>
        FinancialYear.fromJson(json[key] as Map<String, dynamic>);
    return BookYears(
      firstMonth: json['first_month'] as int,
      firstDay: json['day'] as int,
      year: one('year'),
      before: one('year_before'),
      after: one('year_after'),
    );
  }
}

/// How a page asks which year a day is in. A test answers without a server.
typedef YearOf = Future<FinancialYear> Function(DateTime day);

/// What the engine answers for a Book from January to December. For tests of other things.
Future<FinancialYear> calendarYearOf(DateTime day) async =>
    FinancialYear.calendar(day.year);

class FinancialYearService {
  FinancialYearService({http.Client? client})
    : _client = client ?? http.Client();

  final http.Client _client;

  static final FinancialYearService instance = FinancialYearService();

  static const String _address = '${AppConfig.accountingRoute}/financial-year';

  Map<String, String> get _headers => {
    'Content-Type': 'application/json',
    if (SessionToken.or(null) != null)
      'Authorization': 'Bearer ${SessionToken.or(null)}',
    ...BookContext.instance.headers(),
  };

  static String _written(DateTime day) =>
      '${day.year.toString().padLeft(4, '0')}-${day.month.toString().padLeft(2, '0')}-${day.day.toString().padLeft(2, '0')}';

  Future<BookYears> read(DateTime day) async => _answer(
    await _client.get(
      Uri.parse(_address).replace(queryParameters: {'date': _written(day)}),
      headers: _headers,
    ),
  );

  Future<FinancialYear> yearOf(DateTime day) async => (await read(day)).year;

  /// Years start on [firstDay] of [firstMonth]. Without [starts] it has always been so. With it, they begin on that day, and
  /// [joinYearBefore] says whether the days left over belong to the year before or are a short year.
  Future<BookYears> change(
    int firstMonth, {
    int firstDay = 1,
    DateTime? starts,
    bool joinYearBefore = false,
  }) async => _answer(
    await _client.post(
      Uri.parse(_address),
      headers: _headers,
      body: jsonEncode({
        'first_month': firstMonth,
        'day': firstDay,
        if (starts != null) ...{
          'starts': _written(starts),
          'days_between': joinYearBefore ? 'join_year_before' : 'short_year',
        },
      }),
    ),
  );

  BookYears _answer(http.Response answer) {
    final body = answer.body.isEmpty ? null : jsonDecode(answer.body);
    if (answer.statusCode == 200 && body is Map<String, dynamic>) {
      return BookYears.fromJson(body);
    }
    if (body is Map<String, dynamic>) {
      for (final key in ['detail', 'message', 'error']) {
        final words = body[key];
        if (words is String && words.trim().isNotEmpty) throw Exception(words);
      }
    }
    throw Exception('The engine refused this: ${answer.statusCode}.');
  }
}
