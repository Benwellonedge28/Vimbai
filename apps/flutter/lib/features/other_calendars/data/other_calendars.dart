// The calendars people live by, beside the one the books are kept in.
//
// The engine works out every date. A date that follows the moon is an expectation until the day is announced, and it says so.
import 'dart:convert';

import 'package:http/http.dart' as http;
import 'package:vimbai_mobile_client/app/config.dart';
import 'package:vimbai_mobile_client/core/api/session_token.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';

/// One calendar with the names of its months.
class OtherCalendar {
  const OtherCalendar({
    required this.code,
    required this.name,
    required this.months,
    required this.canDiffer,
  });

  final String code;
  final String name;
  final List<String> months;

  /// Whether its days can turn out a day or two earlier or later.
  final bool canDiffer;

  factory OtherCalendar.fromJson(Map<String, dynamic> json) => OtherCalendar(
    code: json['calendar'] as String,
    name: json['name'] as String,
    months: (json['months'] as List).cast<String>(),
    canDiffer: json['can_differ'] as bool,
  );
}

/// How one calendar writes a day, or null when it does not reach that day.
class DayWritten {
  const DayWritten({
    required this.name,
    required this.written,
    required this.canDiffer,
  });

  final String name;
  final String? written;
  final bool canDiffer;

  factory DayWritten.fromJson(Map<String, dynamic> json) => DayWritten(
    name: json['name'] as String,
    written: json['written'] as String?,
    canDiffer: json['can_differ'] as bool,
  );
}

class DayInCalendars {
  const DayInCalendars({
    required this.date,
    required this.weekday,
    required this.calendars,
  });

  final DateTime date;
  final String weekday;
  final List<DayWritten> calendars;

  factory DayInCalendars.fromJson(Map<String, dynamic> json) => DayInCalendars(
    date: DateTime.parse(json['date'] as String),
    weekday: json['weekday'] as String,
    calendars: [
      for (final one in json['calendars'] as List)
        DayWritten.fromJson(one as Map<String, dynamic>),
    ],
  );
}

class OtherCalendarsService {
  OtherCalendarsService({http.Client? client})
    : _client = client ?? http.Client();

  final http.Client _client;

  static final OtherCalendarsService instance = OtherCalendarsService();

  static const String _address = '${AppConfig.accountingRoute}/calendars';

  Map<String, String> get _headers => {
    'Content-Type': 'application/json',
    if (SessionToken.or(null) != null)
      'Authorization': 'Bearer ${SessionToken.or(null)}',
    ...BookContext.instance.headers(),
  };

  Future<List<OtherCalendar>> all() async {
    final answer = _answer(
      await _client.get(Uri.parse(_address), headers: _headers),
    );
    return [
      for (final one in answer['calendars'] as List)
        OtherCalendar.fromJson(one as Map<String, dynamic>),
    ];
  }

  /// Today where the business is when [day] is not given.
  Future<DayInCalendars> day([DateTime? day]) => _day({
    if (day != null)
      'date':
          '${day.year.toString().padLeft(4, '0')}-${day.month.toString().padLeft(2, '0')}-${day.day.toString().padLeft(2, '0')}',
  });

  /// The day that [calendar] writes so. Only the Japanese calendar has an [era].
  Future<DayInCalendars> dayOf(
    String calendar, {
    required int year,
    required int month,
    required int day,
    String era = '',
  }) => _day({
    'calendar': calendar,
    'year': '$year',
    'month': '$month',
    'day': '$day',
    if (era.isNotEmpty) 'era': era,
  });

  Future<DayInCalendars> _day(Map<String, String> asked) async =>
      DayInCalendars.fromJson(
        _answer(
          await _client.get(
            Uri.parse(
              '$_address/day',
            ).replace(queryParameters: asked.isEmpty ? null : asked),
            headers: _headers,
          ),
        ),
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
