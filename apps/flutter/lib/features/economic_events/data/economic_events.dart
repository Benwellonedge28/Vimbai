// What happened economically, written down before anything is posted: an order taken, goods delivered or accepted, money received.
//
// The engine keeps each event with the day it happened and the day it was written down, keeps a missing amount missing, and reads
// the events as they were known on any day, with corrections in place of what they correct. The app only asks and shows.
import 'dart:convert';

import 'package:http/http.dart' as http;
import 'package:vimbai_mobile_client/app/config.dart';
import 'package:vimbai_mobile_client/core/api/session_token.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';

/// One kind of event the engine holds, and which legs it carries: "never", "may" or "must".
class EventKind {
  const EventKind({
    required this.kind,
    required this.name,
    required this.money,
    required this.goods,
  });

  final String kind;
  final String name;
  final String money;
  final String goods;
}

/// One event as the engine wrote it back.
class EconomicEvent {
  const EconomicEvent({
    required this.reference,
    required this.kindName,
    required this.day,
    required this.recordedOn,
    required this.counterparty,
    required this.amount,
    required this.currency,
    required this.amountMissing,
    required this.goods,
    required this.sale,
    required this.corrects,
  });

  final String reference;
  final String kindName;
  final String day;
  final String recordedOn;
  final String? counterparty;

  /// The amount as the engine wrote it, when one is known.
  final String? amount;
  final String? currency;

  /// True when the kind carries money and nobody said how much. It is not zero.
  final bool amountMissing;

  /// Each resource that moved, written like "7 item widget".
  final List<String> goods;
  final String? sale;
  final String? corrects;

  factory EconomicEvent.fromJson(Map<String, dynamic> json) {
    final money = json['money'];
    return EconomicEvent(
      reference: (json['reference'] ?? '') as String,
      kindName: (json['kind_name'] ?? json['kind'] ?? '') as String,
      day: (json['day'] ?? '') as String,
      recordedOn: (json['recorded_on'] ?? '') as String,
      counterparty: json['counterparty'] as String?,
      amount: money is Map<String, dynamic> ? money['amount'] as String? : null,
      currency: money is Map<String, dynamic>
          ? money['currency'] as String?
          : null,
      amountMissing: money is Map<String, dynamic> && money['missing'] == true,
      goods: [
        for (final one in json['resources'] as List? ?? const [])
          '${(one as Map<String, dynamic>)['quantity']} ${one['unit']} ${one['resource']}',
      ],
      sale: json['sale'] as String?,
      corrects: json['corrects'] as String?,
    );
  }
}

/// An order and how much of it was delivered and accepted, as known on the day asked.
class OrderProgress {
  const OrderProgress({
    required this.order,
    required this.resource,
    required this.unit,
    required this.ordered,
    required this.delivered,
    required this.accepted,
    required this.stillToDeliver,
  });

  final String order;
  final String resource;
  final String unit;
  final String ordered;
  final String? delivered;
  final String? accepted;
  final String? stillToDeliver;
}

/// The events as known on a day.
class EventsKnown {
  const EventsKnown({
    required this.knownOn,
    required this.events,
    required this.replaced,
    required this.orders,
    required this.kinds,
    required this.note,
  });

  final String knownOn;
  final List<EconomicEvent> events;

  /// Events a correction has replaced. They are kept, and shown apart.
  final List<EconomicEvent> replaced;
  final List<OrderProgress> orders;
  final List<EventKind> kinds;
  final String note;

  factory EventsKnown.fromJson(Map<String, dynamic> json) => EventsKnown(
    knownOn: (json['known_on'] ?? '') as String,
    events: [
      for (final one in json['events'] as List? ?? const [])
        EconomicEvent.fromJson(one as Map<String, dynamic>),
    ],
    replaced: [
      for (final one in json['replaced'] as List? ?? const [])
        EconomicEvent.fromJson(one as Map<String, dynamic>),
    ],
    orders: [
      for (final one in json['orders'] as List? ?? const [])
        OrderProgress(
          order: (one as Map<String, dynamic>)['order'] as String,
          resource: one['resource'] as String,
          unit: one['unit'] as String,
          ordered: one['ordered'] as String,
          delivered: one['delivered'] as String?,
          accepted: one['accepted'] as String?,
          stillToDeliver: one['still_to_deliver'] as String?,
        ),
    ],
    kinds: [
      for (final one in json['kinds'] as List? ?? const [])
        EventKind(
          kind: (one as Map<String, dynamic>)['kind'] as String,
          name: one['name'] as String,
          money: one['money'] as String,
          goods: one['goods'] as String,
        ),
    ],
    note: (json['note'] ?? '') as String,
  );
}

class EconomicEventsService {
  EconomicEventsService({http.Client? client})
    : _client = client ?? http.Client();

  final http.Client _client;

  static final EconomicEventsService instance = EconomicEventsService();

  static const String _address = '${AppConfig.accountingRoute}/economic-events';

  Map<String, String> get _headers => {
    'Content-Type': 'application/json',
    if (SessionToken.or(null) != null)
      'Authorization': 'Bearer ${SessionToken.or(null)}',
    ...BookContext.instance.headers(),
  };

  /// The events as known on [knownOn], today when left out; with [sale], only that sale's.
  Future<EventsKnown> read({String? knownOn, String? sale}) async =>
      EventsKnown.fromJson(
        _answer(
          await _client.get(
            Uri.parse(_address).replace(
              queryParameters: {
                if (knownOn != null) 'known_on': knownOn,
                if (sale != null) 'sale': sale,
              },
            ),
            headers: _headers,
          ),
        ),
      );

  /// Writes an event down. Fields left empty are not sent, so a missing amount stays missing.
  Future<Map<String, dynamic>> record(Map<String, String> fields) async =>
      _answer(
        await _client.post(
          Uri.parse(_address),
          headers: _headers,
          body: jsonEncode({
            for (final entry in fields.entries)
              if (entry.value.trim().isNotEmpty) entry.key: entry.value.trim(),
          }),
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
