// Deliver signed offline journal commands between the replica and its authority.

import 'dart:convert';

import 'package:http/http.dart' as http;
import 'package:vimbai_mobile_client/core/api/api_client.dart';

typedef JournalCredential = Future<String?> Function();

class OfflineJournalDeliveryException implements Exception {
  const OfflineJournalDeliveryException(this.operation, this.status);

  final String operation;
  final int status;

  @override
  String toString() => 'Offline journal $operation failed (HTTP $status)';
}

class OfflineJournalDelivery {
  OfflineJournalDelivery({
    required Uri replica,
    required Uri authority,
    required this.replicaCredential,
    required this.authorityCredential,
    required this.maximumPerCycle,
    required this.maximumResponseBytes,
    ApiClient? client,
  }) : _replica = _validatedOrigin(replica, local: true),
       _authority = _validatedOrigin(authority, local: false),
       _client = client ?? ApiClient() {
    if (maximumPerCycle <= 0 || maximumResponseBytes <= 0) {
      throw ArgumentError('Offline journal delivery budgets must be positive');
    }
    if (_replica.origin == _authority.origin) {
      throw ArgumentError(
        'Offline journal replica and authority must be separate origins',
      );
    }
  }

  final Uri _replica;
  final Uri _authority;
  final ApiClient _client;
  final JournalCredential replicaCredential;
  final JournalCredential authorityCredential;
  final int maximumPerCycle;
  final int maximumResponseBytes;
  final Map<(String, String), Future<int>> _inFlight = {};

  static Uri _validatedOrigin(Uri value, {required bool local}) {
    final validScheme =
        value.scheme == 'https' || (local && value.scheme == 'http');
    final validHost = local
        ? value.host == '127.0.0.1' || value.host == '::1'
        : value.host.isNotEmpty;
    if (!validScheme ||
        !validHost ||
        value.userInfo.isNotEmpty ||
        value.hasQuery ||
        value.hasFragment ||
        (value.path.isNotEmpty && value.path != '/')) {
      throw ArgumentError('Invalid offline journal service origin');
    }
    return value;
  }

  /// Resume from replica state. A dropped response never removes an outbox item.
  Future<int> deliver({
    required String bookId,
    required String deviceId,
    String? leaseDigest,
  }) {
    final stream = (bookId, deviceId);
    if (_inFlight.containsKey(stream)) {
      // A second cycle must wait, then inspect its own requested lease.
      return _inFlight[stream]!.then(
        (_) => deliver(
          bookId: bookId,
          deviceId: deviceId,
          leaseDigest: leaseDigest,
        ),
      );
    }
    final delivery = _deliver(bookId, deviceId, leaseDigest).whenComplete(() {
      _inFlight.remove(stream);
    });
    _inFlight[stream] = delivery;
    return delivery;
  }

  Future<int> _deliver(
    String bookId,
    String deviceId,
    String? leaseDigest,
  ) async {
    var confirmed = 0;
    while (confirmed < maximumPerCycle) {
      final queued = await _post(
        _replica,
        'outbox',
        bookId,
        replicaCredential,
        {
          'device_id': deviceId,
          if (leaseDigest != null) 'lease_digest': leaseDigest,
        },
      );
      if (queued.statusCode == 204) {
        return confirmed;
      }
      final submission = _object(queued, 'outbox');
      final lease = submission['lease'];
      final envelope = submission['submission'];
      if (lease is! String ||
          lease.isEmpty ||
          envelope is! String ||
          envelope.isEmpty) {
        throw const FormatException(
          'Offline journal outbox response is incomplete',
        );
      }
      final authorityReply = await _post(
        _authority,
        'confirmations',
        bookId,
        authorityCredential,
        {'device_id': deviceId, 'lease': lease, 'submission': envelope},
      );
      final effect = _object(authorityReply, 'confirmation');
      final signedReceipt = effect['signed_receipt'];
      if (effect['status'] != 'confirmed' ||
          signedReceipt is! Map<String, dynamic>) {
        throw const FormatException(
          'Authority did not return a signed journal receipt',
        );
      }
      final replicaReply = await _post(
        _replica,
        'receipts',
        bookId,
        replicaCredential,
        {'device_id': deviceId, 'receipt': signedReceipt},
      );
      if (_object(replicaReply, 'receipt application')['status'] !=
          'confirmed') {
        throw const FormatException(
          'Replica did not confirm receipt application',
        );
      }
      confirmed++;
    }
    return confirmed;
  }

  Future<http.Response> _post(
    Uri origin,
    String operation,
    String bookId,
    JournalCredential credential,
    Map<String, dynamic> body,
  ) async {
    final token = await credential();
    if (token == null || token.isEmpty || RegExp(r'\s').hasMatch(token)) {
      throw OfflineJournalDeliveryException(operation, 401);
    }
    return _client.postBoundedNoRedirect(
      origin.replace(path: '/accounting/offline-journal-$operation'),
      headers: {
        'authorization': 'Bearer $token',
        'x-book-id': bookId,
        'content-type': 'application/json',
        'cache-control': 'no-store',
      },
      body: jsonEncode(body),
      maximumResponseBytes: maximumResponseBytes,
    );
  }

  static Map<String, dynamic> _object(
    http.Response response,
    String operation,
  ) {
    if (response.statusCode != 200) {
      throw OfflineJournalDeliveryException(operation, response.statusCode);
    }
    final value = jsonDecode(utf8.decode(response.bodyBytes));
    if (value is! Map<String, dynamic>) {
      throw const FormatException('Offline journal response is not an object');
    }
    return value;
  }
}
