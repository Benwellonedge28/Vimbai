import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:image_picker/image_picker.dart';
import 'package:vimbai_mobile_client/features/multimodal/models/multimodal_models.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';
import 'package:vimbai_mobile_client/features/multimodal/data/multimodal_api_service.dart';
import 'package:vimbai_mobile_client/core/realtime/realtime_service.dart';
import 'package:vimbai_mobile_client/core/offline/sync_service.dart';
import 'package:vimbai_mobile_client/core/widgets/whole_amount.dart';

/// The Book Inbox: incomplete records wired to this Book.
///
/// Users capture physical records with the camera (photo, video or
/// continuous scanning); Vimbai processes everything in the background
/// and the results appear here, ready to be organized into the Book.
class BookInboxPage extends StatefulWidget {
  const BookInboxPage({
    super.key,
    this.api,
    this.pendingSyncCount,
    this.liveUpdates = true,
  });

  /// The engine's inbox, overridable so a test can drive the screen without a network.
  final MultimodalApiService? api;

  /// How many captures are waiting to sync. A local-storage read, overridable for the same reason.
  final Future<int> Function()? pendingSyncCount;

  /// Whether to follow the live socket. A test turns this off, because a socket in `initState` is not what it is checking.
  final bool liveUpdates;

  @override
  State<BookInboxPage> createState() => _BookInboxPageState();
}

class _BookInboxPageState extends State<BookInboxPage> {
  late final MultimodalApiService _api = widget.api ?? MultimodalApiService();
  final ImagePicker _picker = ImagePicker();

  String _view = 'incomplete'; // incomplete | organized | all
  Map<String, dynamic> _summary = {};
  List<MultimodalProcessingTaskInDB> _records = [];
  bool _loading = false;
  Object? _error;
  Timer? _fallbackPoll;
  StreamSubscription<RealtimeEvent>? _realtimeSub;
  int _pendingSync = 0;

  @override
  void initState() {
    super.initState();
    _refresh();
    if (widget.liveUpdates) _startLiveUpdates();
  }

  @override
  void dispose() {
    _fallbackPoll?.cancel();
    _realtimeSub?.cancel();
    if (widget.liveUpdates) {
      RealtimeService.instance.connected.removeListener(_onConnectionChanged);
    }
    super.dispose();
  }

  /// Live rather than polled: the socket tells us when this Book's records
  /// change, so the inbox updates the moment a capture is processed. The slow
  /// timer is only a safety net for while the socket is down.
  void _startLiveUpdates() {
    _realtimeSub = RealtimeService.instance.events.listen((event) {
      if (!mounted) return;
      if (event.bookId != null &&
          event.bookId != BookContext.instance.current?.id) {
        return;
      }
      _refresh();
    });
    RealtimeService.instance.connected.addListener(_onConnectionChanged);
    RealtimeService.instance.start();
    _onConnectionChanged();
  }

  void _onConnectionChanged() {
    if (!mounted) return;
    _fallbackPoll?.cancel();
    _fallbackPoll = null;
    if (RealtimeService.instance.isConnected) return;
    // Socket down (or still connecting): keep the screen fresh, gently.
    _fallbackPoll = Timer.periodic(
      const Duration(seconds: 30),
      (_) => _refresh(),
    );
  }

  Future<void> _refresh() async {
    // a local count that cannot be read says nothing about the Book, so it must not stop the inbox loading
    try {
      _pendingSync =
          await (widget.pendingSyncCount?.call() ??
              SyncService.instance.pendingCount());
    } catch (_) {
      _pendingSync = 0;
    }
    setState(() {
      _loading = _records.isEmpty;
      _error = null;
    });
    try {
      final summary = await _api.getInboxSummary();
      final records = await _api.getBookInbox(view: _view);
      if (!mounted) return;
      setState(() {
        _summary = summary;
        _records = records;
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e;
        _loading = false;
      });
    }
  }

  Future<void> _setView(String view) async {
    _view = view;
    await _refresh();
  }

  // ------------------------------------------------------------------
  // Capture actions (fire-and-forget: Vimbai handles the rest)
  // ------------------------------------------------------------------

  Future<void> _capturePhoto() async {
    try {
      final file = await _picker.pickImage(source: ImageSource.camera);
      if (file == null) return;
      await _api.capturePhoto(File(file.path));
      _toast('Saved to this Book\'s inbox. Nothing has read it yet.');
      _refresh();
    } catch (e) {
      _toast('That was not captured: ${CouldNotRead.reasonOf(e)}');
    }
  }

  Future<void> _captureVideo() async {
    try {
      final file = await _picker.pickVideo(source: ImageSource.camera);
      if (file == null) return;
      await _api.captureVideo(File(file.path));
      _toast('Saved to this Book\'s inbox. Nothing has read it yet.');
      _refresh();
    } catch (e) {
      _toast('That was not captured: ${CouldNotRead.reasonOf(e)}');
    }
  }

  /// Continuous scanning: keep taking photos of physical records until the
  /// user taps Done. Every page is submitted immediately and processed in
  /// the background.
  Future<void> _continuousScan() async {
    var scanning = true;
    var count = 0;
    while (scanning) {
      final file = await _picker.pickImage(source: ImageSource.camera);
      if (file == null) break; // camera dismissed
      try {
        await _api.capturePhoto(
          File(file.path),
          sourceContext: 'continuous_scan',
        );
        count++;
      } catch (e) {
        _toast('That page was not captured: ${CouldNotRead.reasonOf(e)}');
      }
      scanning = await _showScanNextDialog(count);
    }
    if (count > 0) {
      _toast('$count page(s) saved to this Book\'s inbox.');
      _refresh();
    }
  }

  Future<bool> _showScanNextDialog(int scanned) async {
    final next = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Continuous scan'),
        content: Text('$scanned page(s) captured so far. Scan another page?'),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: const Text('Done'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(ctx, true),
            child: const Text('Scan next'),
          ),
        ],
      ),
    );
    return next ?? false;
  }

  Future<void> _captureTextNote() async {
    final controller = TextEditingController();
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('New note'),
        content: TextField(
          controller: controller,
          maxLines: 4,
          autofocus: true,
          decoration: const InputDecoration(
            hintText: 'e.g. Paid school fees 200 USD',
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: const Text('Cancel'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(ctx, true),
            child: const Text('Capture'),
          ),
        ],
      ),
    );
    if (confirmed != true || controller.text.trim().isEmpty) return;
    try {
      await _api.captureText(controller.text.trim());
      _toast('Saved to this Book\'s inbox. Nothing has read it yet.');
      _refresh();
    } catch (e) {
      _toast('That was not captured: ${CouldNotRead.reasonOf(e)}');
    }
  }

  // ------------------------------------------------------------------
  // Record actions
  // ------------------------------------------------------------------

  Future<void> _organize(MultimodalProcessingTaskInDB record) async {
    try {
      await _api.organizeRecord(record.id);
      // organizing posts the entry the reading proposed, so the toast says what reached the Book
      _toast('Posted to the Book from that record');
      _refresh();
    } catch (e) {
      _toast('Not organized into the Book: ${CouldNotRead.reasonOf(e)}');
    }
  }

  Future<void> _discard(MultimodalProcessingTaskInDB record) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Discard record?'),
        content: const Text(
          'This captured record will be removed from the Book inbox.',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: const Text('Keep'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(ctx, true),
            child: const Text('Discard'),
          ),
        ],
      ),
    );
    if (confirmed != true) return;
    try {
      await _api.deleteTask(record.id);
      _refresh();
    } catch (e) {
      _toast('Not discarded: ${CouldNotRead.reasonOf(e)}');
    }
  }

  void _showRecordDetails(MultimodalProcessingTaskInDB record) {
    final sje = record.suggestedJournalEntry;
    final doc = record.documentResult;
    final audio = record.audioResult;
    showModalBottomSheet(
      context: context,
      isScrollControlled: true,
      builder: (ctx) => SafeArea(
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(20),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                _inputTypeLabel(record.inputType),
                style: Theme.of(ctx).textTheme.titleLarge,
              ),
              const SizedBox(height: 4),
              Text('Status: ${_statusLabel(record.status)}'),
              const SizedBox(height: 12),
              if (doc?.rawText != null && doc!.rawText!.isNotEmpty) ...[
                Text(
                  'Extracted text',
                  style: Theme.of(ctx).textTheme.titleSmall,
                ),
                const SizedBox(height: 4),
                Text(doc.rawText!),
                const SizedBox(height: 12),
              ],
              if (audio?.transcribedText != null) ...[
                Text(
                  'Transcribed text',
                  style: Theme.of(ctx).textTheme.titleSmall,
                ),
                const SizedBox(height: 4),
                Text(audio!.transcribedText!),
                const SizedBox(height: 12),
              ],
              if (doc != null && doc.extractedData.isNotEmpty) ...[
                Text(
                  'Extracted fields',
                  style: Theme.of(ctx).textTheme.titleSmall,
                ),
                const SizedBox(height: 4),
                ...doc.extractedData.map(
                  (f) => Padding(
                    padding: const EdgeInsets.only(bottom: 4),
                    child: Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Expanded(child: Text(f.name)),
                        WholeAmount(child: Text(f.value)),
                      ],
                    ),
                  ),
                ),
                const SizedBox(height: 12),
              ],
              if (sje != null) ...[
                Text(
                  'Suggested record',
                  style: Theme.of(ctx).textTheme.titleSmall,
                ),
                const SizedBox(height: 4),
                ...sje.entries.map(
                  (e) => Padding(
                    padding: const EdgeInsets.only(bottom: 4),
                    child: Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Expanded(child: Text(e.key)),
                        WholeAmount(child: Text('${e.value}')),
                      ],
                    ),
                  ),
                ),
                const SizedBox(height: 12),
              ],
              if (record.errors.isNotEmpty) ...[
                Text('Errors', style: Theme.of(ctx).textTheme.titleSmall),
                ...record.errors.map((e) => Text(e)),
                const SizedBox(height: 12),
              ],
              Row(
                children: [
                  Expanded(
                    child: OutlinedButton(
                      onPressed: () {
                        Navigator.pop(ctx);
                        _discard(record);
                      },
                      child: const Text('Discard'),
                    ),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: FilledButton(
                      onPressed:
                          record.status == MultimodalProcessingStatus.completed
                          ? null
                          : () {
                              Navigator.pop(ctx);
                              _organize(record);
                            },
                      child: const Text('Organize into Book'),
                    ),
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }

  void _toast(String message) {
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text(message), duration: const Duration(seconds: 3)),
    );
  }

  // ------------------------------------------------------------------
  // UI helpers
  // ------------------------------------------------------------------

  String _inputTypeLabel(MultimodalInputType t) => switch (t) {
    MultimodalInputType.image => 'Photo capture',
    MultimodalInputType.video => 'Video capture',
    MultimodalInputType.audio => 'Voice note',
    MultimodalInputType.document => 'Document',
    MultimodalInputType.text => 'Typed note',
  };

  String _statusLabel(MultimodalProcessingStatus s) => switch (s) {
    MultimodalProcessingStatus.received => 'Received',
    MultimodalProcessingStatus.processing => 'Processing',
    MultimodalProcessingStatus.aiExtracted => 'AI extracted',
    MultimodalProcessingStatus.reviewPending => 'Needs review',
    MultimodalProcessingStatus.userCorrected => 'Corrected',
    MultimodalProcessingStatus.completed => 'Organized',
    MultimodalProcessingStatus.failed => 'Failed',
  };

  IconData _inputTypeIcon(MultimodalInputType t) => switch (t) {
    MultimodalInputType.image => Icons.photo_camera,
    MultimodalInputType.video => Icons.videocam,
    MultimodalInputType.audio => Icons.mic,
    MultimodalInputType.document => Icons.description,
    MultimodalInputType.text => Icons.notes,
  };

  Color _statusColor(MultimodalProcessingStatus s) => switch (s) {
    MultimodalProcessingStatus.received => Colors.blueGrey,
    MultimodalProcessingStatus.processing => Colors.blue,
    MultimodalProcessingStatus.aiExtracted => Colors.indigo,
    MultimodalProcessingStatus.reviewPending => Colors.orange,
    MultimodalProcessingStatus.userCorrected => Colors.teal,
    MultimodalProcessingStatus.completed => Colors.green,
    MultimodalProcessingStatus.failed => Colors.red,
  };

  @override
  Widget build(BuildContext context) {
    final book = BookContext.instance.current;
    return Scaffold(
      appBar: AppBar(
        title: Text(book != null ? '${book.name} inbox' : 'Book inbox'),
        actions: [
          IconButton(onPressed: _refresh, icon: const Icon(Icons.refresh)),
        ],
      ),
      body: Column(
        children: [
          // Offline outbox: captures/entries saved on-device that will be
          // replayed automatically once the network returns.
          if (_pendingSync > 0)
            Material(
              color: Theme.of(context).colorScheme.secondaryContainer,
              child: ListTile(
                dense: true,
                leading: const Icon(Icons.cloud_upload_outlined),
                title: Text(
                  '$_pendingSync record(s) saved offline - will sync when online',
                ),
              ),
            ),
          Expanded(
            child: _loading
                ? const Center(child: CircularProgressIndicator())
                : RefreshIndicator(
                    onRefresh: _refresh,
                    child: Column(
                      children: [
                        if (_error != null)
                          Padding(
                            padding: const EdgeInsets.all(12),
                            child: CouldNotRead(
                              what: 'This Book\'s inbox',
                              error: _error,
                              onRetry: _refresh,
                            ),
                          ),
                        _summaryBar(),
                        SegmentedButton<String>(
                          segments: const [
                            ButtonSegment(
                              value: 'incomplete',
                              label: Text('Incomplete'),
                            ),
                            ButtonSegment(
                              value: 'organized',
                              label: Text('Organized'),
                            ),
                            ButtonSegment(value: 'all', label: Text('All')),
                          ],
                          selected: {_view},
                          onSelectionChanged: (s) => _setView(s.first),
                        ),
                        Expanded(child: _recordsList()),
                      ],
                    ),
                  ),
          ),
        ],
      ),
      floatingActionButton: FloatingActionButton.extended(
        onPressed: _showCaptureSheet,
        icon: const Icon(Icons.photo_camera),
        label: const Text('Capture'),
      ),
    );
  }

  Widget _summaryBar() {
    final incomplete = (_summary['total_incomplete'] as int?) ?? 0;
    final organized = (_summary['total_organized'] as int?) ?? 0;
    final needsReview = (_summary['review_pending'] as int?) ?? 0;
    return Padding(
      padding: const EdgeInsets.all(12),
      child: Row(
        children: [
          _summaryChip('Incomplete', incomplete, Colors.orange),
          const SizedBox(width: 8),
          _summaryChip('Needs review', needsReview, Colors.amber.shade800),
          const SizedBox(width: 8),
          _summaryChip('Organized', organized, Colors.green),
        ],
      ),
    );
  }

  Widget _summaryChip(String label, int count, Color color) {
    return Expanded(
      child: Container(
        padding: const EdgeInsets.symmetric(vertical: 10),
        decoration: BoxDecoration(
          color: color.withValues(alpha: 0.12),
          borderRadius: BorderRadius.circular(12),
        ),
        child: Column(
          children: [
            Text(
              '$count',
              style: TextStyle(
                fontSize: 18,
                fontWeight: FontWeight.bold,
                color: color,
              ),
            ),
            Text(label, style: TextStyle(fontSize: 11, color: color)),
          ],
        ),
      ),
    );
  }

  Widget _recordsList() {
    // a failed read leaves the list empty too, so the banner above is the whole story; saying "capture anything" beside it
    // would tell a person their inbox is empty when nobody managed to ask
    if (_records.isEmpty && _error != null) return const SizedBox.shrink();
    if (_records.isEmpty) {
      return ListView(
        children: [
          const SizedBox(height: 80),
          Icon(Icons.inbox, size: 56, color: Colors.grey.shade400),
          const SizedBox(height: 12),
          Center(
            child: Text(
              _view == 'incomplete'
                  ? 'No records waiting.\nCapture anything with the camera and it\nwaits here until you accept it into the Book.'
                  : 'Nothing here yet.',
              textAlign: TextAlign.center,
              style: TextStyle(color: Colors.grey.shade600),
            ),
          ),
        ],
      );
    }
    return ListView.builder(
      padding: const EdgeInsets.only(bottom: 88),
      itemCount: _records.length,
      itemBuilder: (ctx, i) {
        final r = _records[i];
        final sje = r.suggestedJournalEntry;
        return Card(
          margin: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
          child: ListTile(
            leading: CircleAvatar(
              backgroundColor: _statusColor(r.status).withValues(alpha: 0.15),
              child: Icon(
                _inputTypeIcon(r.inputType),
                color: _statusColor(r.status),
              ),
            ),
            title: Text(
              sje?['description'] as String? ??
                  '${_inputTypeLabel(r.inputType)} - ${_statusLabel(r.status)}',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
            subtitle: Text(
              // The amount is why this line is here, so it wraps rather than being cut.
              sje != null
                  ? '${sje['amount'] ?? ''} ${sje['date'] != null ? '(${sje['date']})' : ''}'
                        .trim()
                  : _statusLabel(r.status),
            ),
            trailing: Chip(
              label: Text(
                _statusLabel(r.status),
                style: const TextStyle(fontSize: 11),
              ),
              backgroundColor: _statusColor(r.status).withValues(alpha: 0.12),
              visualDensity: VisualDensity.compact,
            ),
            onTap: () => _showRecordDetails(r),
          ),
        );
      },
    );
  }

  Future<void> _showCaptureSheet() async {
    await showModalBottomSheet<void>(
      context: context,
      builder: (ctx) => SafeArea(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            const SizedBox(height: 8),
            ListTile(
              leading: const Icon(Icons.photo_camera),
              title: const Text('Take a photo'),
              subtitle: const Text('Receipt, invoice, statement page...'),
              onTap: () {
                Navigator.pop(ctx);
                _capturePhoto();
              },
            ),
            ListTile(
              leading: const Icon(Icons.videocam),
              title: const Text('Record a video'),
              subtitle: const Text('Multiple pages or a bulky record'),
              onTap: () {
                Navigator.pop(ctx);
                _captureVideo();
              },
            ),
            ListTile(
              leading: const Icon(Icons.document_scanner),
              title: const Text('Continuous scan'),
              subtitle: const Text('Keep photographing pages until done'),
              onTap: () {
                Navigator.pop(ctx);
                _continuousScan();
              },
            ),
            ListTile(
              leading: const Icon(Icons.notes),
              title: const Text('Type a note'),
              subtitle: const Text('Quick note for Vimbai to organize'),
              onTap: () {
                Navigator.pop(ctx);
                _captureTextNote();
              },
            ),
            const SizedBox(height: 8),
          ],
        ),
      ),
    );
  }
}
