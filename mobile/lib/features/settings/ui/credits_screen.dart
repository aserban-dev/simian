import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:simian_api/simian_api.dart';

import '../../../core/l10n/app_localizations.dart';
import '../../../core/ui/adaptive/adaptive_widgets.dart';
import '../../../core/ui/states/error_panel.dart';
import '../../../core/ui/states/skeleton.dart';
import '../../../core/ui/theme/simian_tokens.dart';
import '../data/credits_repository.dart';
import 'open_link.dart';

/// Photo credits (FR-52): the image sources with their licences, then each
/// credited photo with a link to its source, paged by cursor.
class CreditsScreen extends ConsumerStatefulWidget {
  const CreditsScreen({super.key});

  @override
  ConsumerState<CreditsScreen> createState() => _CreditsScreenState();
}

class _CreditsScreenState extends ConsumerState<CreditsScreen> {
  final _sources = <CreditSource>[];
  final _items = <CreditItem>[];
  String? _next;
  Object? _error;
  bool _loading = true;
  bool _loaded = false;
  bool _inFlight = false;

  @override
  void initState() {
    super.initState();
    _load(null);
  }

  Future<void> _load(String? cursor) async {
    // A second tap on Retry or Load more before the rebuild must not fetch
    // the same page again and append it twice.
    if (_inFlight) return;
    _inFlight = true;
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final page = await ref.read(creditsRepositoryProvider).page(cursor);
      if (!mounted) return;
      setState(() {
        _sources.addAll(
          page.sources.where(
            (s) => !_sources.any(
              (e) => e.source_ == s.source_ && e.license == s.license,
            ),
          ),
        );
        _items.addAll(page.items);
        _next = page.nextCursor;
        _loaded = true;
        _loading = false;
      });
    } on Object catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e;
        _loading = false;
      });
    } finally {
      _inFlight = false;
    }
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final text = Theme.of(context).textTheme;
    final Widget body;
    if (_error != null && !_loaded) {
      body = Center(
        child: ErrorPanel(error: _error!, onRetry: () => _load(_next)),
      );
    } else if (!_loaded) {
      body = Semantics(
        label: l10n.creditsLoading,
        child: const Padding(
          padding: EdgeInsets.all(SimianSpacing.s4),
          child: SkeletonBlock(height: 120),
        ),
      );
    } else {
      body = ListView(
        padding: const EdgeInsets.all(SimianSpacing.s4),
        children: [
          Semantics(
            header: true,
            child: Text(l10n.creditsSourcesHeading, style: text.titleLarge),
          ),
          for (final s in _sources)
            ListTile(
              contentPadding: EdgeInsets.zero,
              title: Text(s.source_),
              subtitle: Text(l10n.creditsSourceLicense(s.license)),
            ),
          const SizedBox(height: SimianSpacing.s4),
          Semantics(
            header: true,
            child: Text(l10n.creditsPhotosHeading, style: text.titleLarge),
          ),
          for (final item in _items) _ItemTile(item: item),
          if (_error != null) ErrorPanel(error: _error!, onRetry: _retryMore),
          if (_next != null && _error == null)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: SimianSpacing.s3),
              child: Center(
                child: _loading
                    ? AdaptiveProgressIndicator(
                        semanticsLabel: l10n.creditsLoading,
                      )
                    : OutlinedButton(
                        onPressed: () => _load(_next),
                        child: Text(l10n.creditsLoadMore),
                      ),
              ),
            ),
        ],
      );
    }
    return Scaffold(
      appBar: AppBar(title: Text(l10n.photoCreditsTitle)),
      body: SafeArea(top: false, child: body),
    );
  }

  void _retryMore() => _load(_next);
}

class _ItemTile extends ConsumerWidget {
  const _ItemTile({required this.item});

  final CreditItem item;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final name = item.creatorName?.trim() ?? '';
    final creator = name.isEmpty ? l10n.creditsUnknownCreator : name;
    final link = webLink(item.sourceUrl);
    // A source URL that is not a usable web link leaves the row as plain
    // text: no button role, hint, icon or tap.
    final VoidCallback? open = link == null
        ? null
        : () => openExternalLink(context, ref, link);
    return Semantics(
      button: open != null,
      label: l10n.creditsItemLabel(creator, item.source_, item.license),
      hint: open == null ? null : l10n.openLinkHint,
      excludeSemantics: true,
      onTap: open,
      child: ListTile(
        contentPadding: EdgeInsets.zero,
        title: Text(creator),
        subtitle: Text(l10n.creditsProvenance(item.source_, item.license)),
        trailing: open == null ? null : const Icon(Icons.open_in_new),
        onTap: open,
      ),
    );
  }
}

/// [raw] as a web link, or null when it is malformed or not http(s), so a
/// server value never hands another scheme to the OS.
Uri? webLink(String raw) {
  final uri = Uri.tryParse(raw);
  if (uri == null || !(uri.isScheme('https') || uri.isScheme('http'))) {
    return null;
  }
  return uri.host.isEmpty ? null : uri;
}
