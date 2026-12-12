import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart' as testing;
import 'package:vimbai_mobile_client/core/api/api_client.dart';
import 'package:vimbai_mobile_client/features/books/data/offline_journal_delivery.dart';

void main() {
  late http.Client originalTransport;

  setUp(() {
    originalTransport = ApiClient.transport;
  });

  tearDown(() {
    ApiClient.transport = originalTransport;
  });

  OfflineJournalDelivery service({int budget = 4000}) => OfflineJournalDelivery(
    replica: Uri.parse('http://127.0.0.1:8000'),
    authority: Uri.parse('https://authority.example'),
    replicaCredential: () async => 'replica-token',
    authorityCredential: () async => 'authority-token',
    maximumPerCycle: 4,
    maximumResponseBytes: budget,
  );

  test(
    'delivers pending data and applies only the returned signed receipt',
    () async {
      final calls = <String>[];
      final signed = <String, dynamic>{'payload': 'authority-evidence'};
      ApiClient.transport = testing.MockClient((request) async {
        expect(request.followRedirects, isFalse);
        expect(request.headers['x-book-id'], 'book');
        final operation = request.url.path.split('-').last;
        calls.add(operation);
        final body = jsonDecode(request.body) as Map<String, dynamic>;
        expect(body['device_id'], 'phone');
        switch (operation) {
          case 'outbox':
            expect(request.url.host, '127.0.0.1');
            expect(request.headers['authorization'], 'Bearer replica-token');
            expect(body['lease_digest'], 'pinned-lease');
            return calls.length == 1
                ? http.Response(
                    '{"lease":"signed-lease","submission":"signed-command"}',
                    200,
                  )
                : http.Response('', 204);
          case 'confirmations':
            expect(request.url.host, 'authority.example');
            expect(request.headers['authorization'], 'Bearer authority-token');
            expect(body['submission'], 'signed-command');
            return http.Response(
              jsonEncode({'status': 'confirmed', 'signed_receipt': signed}),
              200,
            );
          case 'receipts':
            expect(request.url.host, '127.0.0.1');
            expect(request.headers['authorization'], 'Bearer replica-token');
            expect(body['receipt'], signed);
            return http.Response('{"status":"confirmed"}', 200);
          default:
            fail('Unexpected offline journal operation');
        }
      });

      expect(
        await service().deliver(
          bookId: 'book',
          deviceId: 'phone',
          leaseDigest: 'pinned-lease',
        ),
        1,
      );
      expect(calls, ['outbox', 'confirmations', 'receipts', 'outbox']);
    },
  );

  test(
    'keeps a command queued when confirmation response is missing',
    () async {
      var attempts = 0;
      var applied = false;
      ApiClient.transport = testing.MockClient((request) async {
        if (request.url.path.endsWith('-outbox')) {
          return applied
              ? http.Response('', 204)
              : http.Response(
                  '{"lease":"same-lease","submission":"same-command"}',
                  200,
                );
        }
        if (request.url.path.endsWith('-confirmations')) {
          expect(jsonDecode(request.body)['submission'], 'same-command');
          if (++attempts == 1) return http.Response('', 503);
          return http.Response(
            '{"status":"confirmed","signed_receipt":{"payload":"same-proof"}}',
            200,
          );
        }
        expect(attempts, 2);
        applied = true;
        return http.Response('{"status":"confirmed"}', 200);
      });

      final delivery = service();
      await expectLater(
        delivery.deliver(bookId: 'book', deviceId: 'phone'),
        throwsA(isA<OfflineJournalDeliveryException>()),
      );
      expect(applied, isFalse);
      expect(await delivery.deliver(bookId: 'book', deviceId: 'phone'), 1);
      expect(applied, isTrue);
    },
  );

  test(
    'refuses redirect and oversized reply without releasing a command',
    () async {
      var calls = 0;
      ApiClient.transport = testing.MockClient((request) async {
        calls++;
        expect(request.followRedirects, isFalse);
        return http.Response(
          '',
          302,
          headers: {'location': 'https://unconfigured.example/'},
        );
      });
      await expectLater(
        service().deliver(bookId: 'book', deviceId: 'phone'),
        throwsA(isA<OfflineJournalDeliveryException>()),
      );
      expect(calls, 1);

      ApiClient.transport = testing.MockClient(
        (_) async => http.Response('oversized', 200),
      );
      await expectLater(
        service(budget: 2).deliver(bookId: 'book', deviceId: 'phone'),
        throwsFormatException,
      );
    },
  );
}
