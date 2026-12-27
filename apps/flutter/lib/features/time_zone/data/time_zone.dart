// The clock a business lives by.
//
// Which day it is depends on where one is. The engine knows every time zone and its rules. The app shows them and sends the one that was
// chosen.
import 'dart:convert';

import 'package:http/http.dart' as http;
import 'package:vimbai_mobile_client/app/config.dart';
import 'package:vimbai_mobile_client/core/api/session_token.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';

/// A time zone, with the date and the time on its clocks now.
class ZoneClock {
  const ZoneClock({
    required this.zone,
    required this.date,
    required this.time,
    required this.ahead,
    required this.aheadSeconds,
  });

  /// Such as `Africa/Harare`, or null for a business that never said.
  final String? zone;
  final DateTime date;

  /// Hours and minutes.
  final String time;

  /// Such as `+02:00`, from universal time.
  final String ahead;
  final int aheadSeconds;

  factory ZoneClock.fromJson(Map<String, dynamic> json) => ZoneClock(
    zone: json['time_zone'] as String?,
    date: DateTime.parse(json['date'] as String),
    time: (json['time'] as String).substring(0, 5),
    ahead: json['ahead'] as String,
    aheadSeconds: json['ahead_seconds'] as int,
  );

  /// `Africa/Harare` as a person reads it.
  static String words(String zone) => zone.replaceAll('_', ' ');
}

class TimeZoneService {
  TimeZoneService({http.Client? client}) : _client = client ?? http.Client();

  final http.Client _client;

  static final TimeZoneService instance = TimeZoneService();

  static const String _address = AppConfig.accountingRoute;

  Map<String, String> get _headers => {
    'Content-Type': 'application/json',
    if (SessionToken.or(null) != null)
      'Authorization': 'Bearer ${SessionToken.or(null)}',
    ...BookContext.instance.headers(),
  };

  Future<ZoneClock> read() async => ZoneClock.fromJson(
    _answer(
      await _client.get(Uri.parse('$_address/time-zone'), headers: _headers),
    ),
  );

  Future<List<ZoneClock>> all() async => [
    for (final one
        in _answer(
              await _client.get(
                Uri.parse('$_address/time-zones'),
                headers: _headers,
              ),
            )['time_zones']
            as List)
      ZoneClock.fromJson(one as Map<String, dynamic>),
  ];

  Future<ZoneClock> choose(String zone) async => ZoneClock.fromJson(
    _answer(
      await _client.post(
        Uri.parse('$_address/time-zone'),
        headers: _headers,
        body: jsonEncode({'time_zone': zone}),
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
