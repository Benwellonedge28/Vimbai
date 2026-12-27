// The days this business works, and its holidays.
//
// The business writes down its own week and holidays. The engine works out on which day each holiday is kept, and whether a day is a working
// day. The app only asks and shows.
import 'dart:convert';

import 'package:http/http.dart' as http;
import 'package:vimbai_mobile_client/app/config.dart';
import 'package:vimbai_mobile_client/core/api/session_token.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';

const List<String> weekdayNames = [
  'Monday',
  'Tuesday',
  'Wednesday',
  'Thursday',
  'Friday',
  'Saturday',
  'Sunday',
];

/// One holiday on one day of the year that was asked for.
class HolidayKept {
  const HolidayKept({
    required this.name,
    required this.date,
    required this.weekday,
    this.movedFrom,
    this.canDiffer = false,
  });

  final String name;
  final DateTime date;
  final String weekday;

  /// It follows the moon, so its day is an expectation until it is announced.
  final bool canDiffer;

  /// The holiday's own day, when it is also kept on this one.
  final DateTime? movedFrom;

  factory HolidayKept.fromJson(Map<String, dynamic> json) => HolidayKept(
    name: json['name'] as String,
    date: DateTime.parse(json['date'] as String),
    weekday: json['weekday'] as String,
    movedFrom: json['moved_from'] == null
        ? null
        : DateTime.parse(json['moved_from'] as String),
    canDiffer: json['can_differ'] as bool? ?? false,
  );
}

/// Something that was written down and can be taken away: a holiday's rule, or a day the business opens all the same.
class WrittenDown {
  const WrittenDown({required this.id, required this.name, this.date});

  final String id;
  final String name;
  final DateTime? date;

  factory WrittenDown.fromJson(Map<String, dynamic> json) => WrittenDown(
    id: json['id'] as String,
    name: json['name'] as String,
    date: DateTime.tryParse(json['date'] as String? ?? ''),
  );
}

class BusinessWeek {
  const BusinessWeek({
    required this.week,
    required this.year,
    required this.holidays,
    required this.rules,
    required this.openDays,
  });

  /// The weekdays it works, or null when the business never said.
  final List<String>? week;
  final int year;
  final List<HolidayKept> holidays;
  final List<WrittenDown> rules;
  final List<WrittenDown> openDays;

  factory BusinessWeek.fromJson(Map<String, dynamic> json) {
    List<T> all<T>(String key, T Function(Map<String, dynamic>) one) => [
      for (final row in json[key] as List) one(row as Map<String, dynamic>),
    ];
    return BusinessWeek(
      week: (json['week'] as List?)?.cast<String>(),
      year: json['year'] as int,
      holidays: all('holidays', HolidayKept.fromJson),
      rules: all('rules', WrittenDown.fromJson),
      openDays: all('open_days', WrittenDown.fromJson),
    );
  }
}

/// What one day is. [working] is null when the business never said which days it works.
class DayAsked {
  const DayAsked({required this.working, required this.why, this.next});

  final bool? working;
  final String why;

  /// The day itself, or the first working day after it.
  final DateTime? next;

  factory DayAsked.fromJson(Map<String, dynamic> json) => DayAsked(
    working: json['working'] as bool?,
    why: json['why'] as String,
    next: DateTime.tryParse(json['next_working_day'] as String? ?? ''),
  );
}

/// How a page asks what a day is. A test answers without a server.
typedef AskAboutDay = Future<DayAsked> Function(DateTime day);

class WorkingDaysService {
  WorkingDaysService({http.Client? client}) : _client = client ?? http.Client();

  final http.Client _client;

  static final WorkingDaysService instance = WorkingDaysService();

  static const String _address = '${AppConfig.accountingRoute}/working-days';

  Map<String, String> get _headers => {
    'Content-Type': 'application/json',
    if (SessionToken.or(null) != null)
      'Authorization': 'Bearer ${SessionToken.or(null)}',
    ...BookContext.instance.headers(),
  };

  static String written(DateTime day) =>
      '${day.year.toString().padLeft(4, '0')}-${day.month.toString().padLeft(2, '0')}-${day.day.toString().padLeft(2, '0')}';

  Future<BusinessWeek> read({int? year}) async => BusinessWeek.fromJson(
    _answer(
      await _client.get(
        Uri.parse(
          _address,
        ).replace(queryParameters: year == null ? null : {'year': '$year'}),
        headers: _headers,
      ),
    ),
  );

  Future<DayAsked> dayAsked(DateTime day) async => DayAsked.fromJson(
    _answer(
      await _client.get(
        Uri.parse(
          '$_address/day',
        ).replace(queryParameters: {'date': written(day)}),
        headers: _headers,
      ),
    ),
  );

  /// The weekdays the business works, from [from] on. The first time it holds for every day before as well.
  Future<void> workOn(List<String> days, {DateTime? from}) => _send(
    Uri.parse(_address),
    {'days': days, if (from != null) 'from': written(from)},
  );

  /// [holiday] is what the engine is told, such as `{'name': ..., 'rule': 'once', 'date': '2027-03-10'}`.
  Future<void> addHoliday(Map<String, dynamic> holiday) =>
      _send(Uri.parse('$_address/holidays'), holiday);

  Future<void> openOn(DateTime day, String name) => _send(
    Uri.parse('$_address/open-days'),
    {'date': written(day), 'name': name},
  );

  Future<void> remove(String id) async => _answer(
    await _client.delete(
      Uri.parse('$_address/${Uri.encodeComponent(id)}'),
      headers: _headers,
    ),
  );

  Future<void> _send(Uri address, Map<String, dynamic> body) async => _answer(
    await _client.post(address, headers: _headers, body: jsonEncode(body)),
  );

  Map<String, dynamic> _answer(http.Response answer) {
    final body = answer.body.isEmpty ? null : jsonDecode(answer.body);
    if (answer.statusCode == 200 && body is Map<String, dynamic>) return body;
    if (body is Map<String, dynamic>) {
      for (final key in ['detail', 'message', 'error']) {
        final words = body[key];
        if (words is String && words.trim().isNotEmpty) throw Exception(words);
      }
    }
    throw Exception('The engine refused this: ${answer.statusCode}.');
  }
}
