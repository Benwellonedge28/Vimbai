// What happened, before it is posted.
//
// The page shows each event as the engine wrote it, a missing amount as not given, an order's progress, what a correction replaced,
// sends only what was typed, and asks for the events as known on a chosen day.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:vimbai_mobile_client/features/economic_events/data/economic_events.dart';
import 'package:vimbai_mobile_client/features/economic_events/presentation/economic_events_page.dart';

const _known = {
  'known_on': '2027-01-25',
  'events': [
    {
      'reference': 'O-1',
      'kind': 'order',
      'kind_name': 'An order taken',
      'day': '2027-01-05',
      'recorded_on': '2027-01-05',
      'counterparty': 'Chipo Moyo',
      'money': null,
      'resources': [
        {'resource': 'widget', 'quantity': '10', 'unit': 'item'},
      ],
      'sale': 'S-1',
      'corrects': null,
      'posted': false,
    },
    {
      'reference': 'R-1',
      'kind': 'receipt',
      'kind_name': 'Money received',
      'day': '2027-01-09',
      'recorded_on': '2027-01-09',
      'counterparty': 'Chipo Moyo',
      'money': {'missing': true},
      'resources': [],
      'sale': null,
      'corrects': null,
      'posted': false,
    },
    {
      'reference': 'R-2',
      'kind': 'receipt',
      'kind_name': 'Money received',
      'day': '2027-01-10',
      'recorded_on': '2027-01-10',
      'counterparty': 'Chipo Moyo',
      'money': {'amount': '1234.50', 'currency': 'USD'},
      'resources': [],
      'sale': null,
      'corrects': null,
      'posted': false,
    },
  ],
  'replaced': [
    {
      'reference': 'D-1',
      'kind': 'delivery',
      'kind_name': 'Goods delivered',
      'day': '2027-01-08',
      'recorded_on': '2027-01-08',
      'counterparty': 'Chipo Moyo',
      'money': null,
      'resources': [
        {'resource': 'widget', 'quantity': '6', 'unit': 'item'},
      ],
      'sale': 'S-1',
      'corrects': null,
      'posted': false,
    },
  ],
  'orders': [
    {
      'order': 'O-1',
      'resource': 'widget',
      'unit': 'item',
      'ordered': '10',
      'delivered': '5',
      'accepted': '5',
      'still_to_deliver': '5',
    },
  ],
  'kinds': [
    {
      'kind': 'delivery',
      'name': 'Goods delivered',
      'money': 'never',
      'goods': 'must',
    },
    {
      'kind': 'receipt',
      'name': 'Money received',
      'money': 'must',
      'goods': 'never',
    },
  ],
  'note': 'An event says what happened. None of these is posted.',
};

void main() {
  late List<http.Request> sent;

  EconomicEventsService service({String? refuse}) {
    sent = [];
    return EconomicEventsService(
      client: MockClient((request) async {
        sent.add(request);
        if (request.method == 'POST') {
          if (refuse != null) {
            return http.Response(jsonEncode({'detail': refuse}), 422);
          }
          return http.Response(jsonEncode({'admission': 'new'}), 200);
        }
        return http.Response(jsonEncode(_known), 200);
      }),
    );
  }

  Future<void> tall(WidgetTester tester) async {
    tester.view.physicalSize = const Size(800, 3000);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
  }

  testWidgets('events, a missing amount, an order and what was replaced', (
    tester,
  ) async {
    await tall(tester);
    await tester.pumpWidget(
      MaterialApp(home: EconomicEventsPage(service: service())),
    );
    await tester.pumpAndSettle();
    expect(
      find.text('2027-01-09: Money received, Chipo Moyo, amount not given'),
      findsOneWidget,
    );
    expect(
      find.text('2027-01-10: Money received, Chipo Moyo, USD\u00A01,234.50'),
      findsOneWidget,
    );
    expect(
      find.text(
        'Order O-1: 10 item widget ordered, 5 delivered, 5 accepted, 5 still to deliver.',
      ),
      findsOneWidget,
    );
    expect(find.byKey(const Key('replaced-D-1')), findsOneWidget);
  });

  testWidgets('a delivery sends what was typed and offers no money fields', (
    tester,
  ) async {
    await tall(tester);
    await tester.pumpWidget(
      MaterialApp(home: EconomicEventsPage(service: service())),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('event-amount')), findsNothing);
    await tester.enterText(find.byKey(const Key('event-day')), '2027-01-08');
    await tester.enterText(find.byKey(const Key('event-resource')), 'widget');
    await tester.enterText(find.byKey(const Key('event-quantity')), '7');
    await tester.tap(find.byKey(const Key('event-record')));
    await tester.pumpAndSettle();
    final posted = sent.firstWhere((one) => one.method == 'POST');
    expect(jsonDecode(posted.body), {
      'kind': 'delivery',
      'day': '2027-01-08',
      'resource': 'widget',
      'quantity': '7',
    });
    expect(find.text('Written down. It is not posted.'), findsOneWidget);
  });

  testWidgets('a refusal is shown in the engine\'s own words', (tester) async {
    await tall(tester);
    await tester.pumpWidget(
      MaterialApp(
        home: EconomicEventsPage(
          service: service(refuse: 'Say the day it happened.'),
        ),
      ),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('event-record')));
    await tester.pumpAndSettle();
    expect(find.textContaining('Say the day it happened'), findsOneWidget);
  });

  testWidgets('the events can be read as known on another day', (tester) async {
    await tall(tester);
    await tester.pumpWidget(
      MaterialApp(home: EconomicEventsPage(service: service())),
    );
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const Key('event-known-on')),
      '2027-01-15',
    );
    await tester.testTextInput.receiveAction(TextInputAction.done);
    await tester.pumpAndSettle();
    expect(sent.last.url.queryParameters['known_on'], '2027-01-15');
  });
}
