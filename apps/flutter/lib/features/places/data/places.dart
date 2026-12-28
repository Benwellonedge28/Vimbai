// The countries a business is in, each for a reason.
//
// The business says where it is registered, where it works and where it keeps its records. The engine knows every country and territory,
// what each was called and when, and which applies on a day. The app only asks and shows.
import 'dart:convert';

import 'package:http/http.dart' as http;
import 'package:vimbai_mobile_client/app/config.dart';
import 'package:vimbai_mobile_client/core/api/session_token.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';

/// Why a business names a place, in words a person reads.
String reasonWords(String reason) => switch (reason) {
  'incorporation' => 'Where it is registered',
  'establishment' => 'Where it has an office or a shop',
  'operations' => 'Where it works',
  'tax_residency' => 'Where it is resident for tax',
  'data_location' => 'Where its records are kept',
  'governing_law' => 'Whose law its contracts follow',
  'legal_venue' => 'Where its disputes are heard',
  'regulatory' => 'Who supervises it',
  'asset_location' => 'Where its assets are',
  'transaction_location' => 'Where it trades',
  'service_location' => 'Where it serves its customers',
  'delivery_location' => 'Where it delivers',
  'residence' => 'Where its owner lives',
  'domicile' => 'Where its owner is domiciled',
  'citizenship' => 'Its owner\'s citizenship',
  _ => reason.replaceAll('_', ' '),
};

/// A place the business named, as it stands on the day asked.
class NamedPlace {
  const NamedPlace({
    required this.id,
    required this.reason,
    required this.name,
    required this.code,
    required this.inEffect,
    this.from,
    this.until,
    this.cameAfter = const [],
  });

  final String? id;
  final String reason;

  /// Its name on that day, or the last name it had.
  final String name;
  final String? code;

  /// False when the place did not exist on that day.
  final bool inEffect;
  final DateTime? from;
  final DateTime? until;

  /// The names of the places it took over from.
  final List<String> cameAfter;

  factory NamedPlace.fromJson(Map<String, dynamic> json) => NamedPlace(
    id: json['id'] as String?,
    reason: json['reason'] as String,
    name: json['name'] as String? ?? json['place'] as String,
    code: json['code'] as String?,
    inEffect: json['in_effect'] as bool? ?? false,
    from: DateTime.tryParse(json['from'] as String? ?? ''),
    until: DateTime.tryParse(json['until'] as String? ?? ''),
    cameAfter: [
      for (final one in json['came_after'] as List? ?? const [])
        if ((one as Map<String, dynamic>)['name'] is String)
          one['name'] as String,
    ],
  );
}

/// What the business has said about where it is, on one day.
class PlacesOnDay {
  const PlacesOnDay({
    required this.date,
    required this.places,
    required this.taxesInForce,
  });

  final DateTime date;
  final List<NamedPlace> places;

  /// The names of the business's own taxes that hold on that day.
  final List<String> taxesInForce;

  factory PlacesOnDay.fromJson(Map<String, dynamic> json) => PlacesOnDay(
    date: DateTime.parse(json['date'] as String),
    places: [
      for (final one in json['places'] as List? ?? const [])
        NamedPlace.fromJson(one as Map<String, dynamic>),
    ],
    taxesInForce: [
      for (final one in json['taxes_in_force'] as List? ?? const [])
        if ((one as Map<String, dynamic>)['name'] is String)
          one['name'] as String,
    ],
  );
}

/// A country or territory a business can choose.
class PlaceChoice {
  const PlaceChoice({required this.code, required this.name});

  final String code;
  final String name;

  factory PlaceChoice.fromJson(Map<String, dynamic> json) => PlaceChoice(
    code: json['code'] as String,
    name: json['name'] as String,
  );
}

/// Every country and territory there is today, and the reasons a business can give.
class PlaceList {
  const PlaceList({required this.places, required this.reasons});

  final List<PlaceChoice> places;
  final List<String> reasons;

  factory PlaceList.fromJson(Map<String, dynamic> json) => PlaceList(
    places: [
      for (final one in json['places'] as List? ?? const [])
        if ((one as Map<String, dynamic>)['code'] is String &&
            one['name'] is String)
          PlaceChoice.fromJson(one),
    ],
    reasons: [
      for (final one in json['reasons'] as List? ?? const []) one as String,
    ],
  );
}

class PlacesService {
  PlacesService({http.Client? client}) : _client = client ?? http.Client();

  final http.Client _client;

  static final PlacesService instance = PlacesService();

  static const String _address = AppConfig.accountingRoute;

  Map<String, String> get _headers => {
    'Content-Type': 'application/json',
    if (SessionToken.or(null) != null)
      'Authorization': 'Bearer ${SessionToken.or(null)}',
    ...BookContext.instance.headers(),
  };

  Future<PlacesOnDay> read() async => PlacesOnDay.fromJson(
    _answer(
      await _client.get(Uri.parse('$_address/jurisdiction'), headers: _headers),
    ),
  );

  Future<PlaceList> all() async => PlaceList.fromJson(
    _answer(
      await _client.get(
        Uri.parse('$_address/jurisdictions'),
        headers: _headers,
      ),
    ),
  );

  /// The business is in this place for this reason from today.
  Future<void> name(String reason, String code) async => _answer(
    await _client.post(
      Uri.parse('$_address/jurisdiction'),
      headers: _headers,
      body: jsonEncode({'reason': reason, 'code': code}),
    ),
  );

  /// The place was named by mistake.
  Future<void> remove(String id) async => _answer(
    await _client.delete(
      Uri.parse('$_address/jurisdiction/$id'),
      headers: _headers,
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
