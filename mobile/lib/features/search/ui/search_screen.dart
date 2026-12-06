import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../../core/l10n/app_localizations.dart';
import '../../../core/ui/theme/simian_tokens.dart';
import '../data/recent_searches_repository.dart';

/// The path of the results listing for [query].
String searchResultsPath(String query) =>
    Uri(path: '/shop/results', queryParameters: {'q': query}).toString();

/// A search field and the recent queries. Submitting saves the query on the
/// device and opens the results listing.
class SearchScreen extends ConsumerStatefulWidget {
  const SearchScreen({super.key});

  @override
  ConsumerState<SearchScreen> createState() => _SearchScreenState();
}

class _SearchScreenState extends ConsumerState<SearchScreen> {
  final _controller = TextEditingController();
  List<String> _recent = const [];

  @override
  void initState() {
    super.initState();
    ref
        .read(recentSearchesRepositoryProvider)
        .load()
        .then((r) => mounted ? setState(() => _recent = r) : null);
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  Future<void> _submit(String text) async {
    final q = text.trim();
    if (q.isEmpty) return;
    final saved = await ref.read(recentSearchesRepositoryProvider).add(q);
    if (!mounted) return;
    setState(() => _recent = saved);
    context.push(searchResultsPath(q));
  }

  Future<void> _clear() async {
    await ref.read(recentSearchesRepositoryProvider).clear();
    if (mounted) setState(() => _recent = const []);
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final theme = Theme.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(l10n.searchTitle)),
      body: SafeArea(
        top: false,
        child: ListView(
          padding: const EdgeInsets.all(SimianSpacing.s4),
          children: [
            TextField(
              controller: _controller,
              autofocus: true,
              textInputAction: TextInputAction.search,
              decoration: InputDecoration(
                hintText: l10n.searchHint,
                prefixIcon: const Icon(Icons.search),
              ),
              onSubmitted: _submit,
            ),
            if (_recent.isNotEmpty) ...[
              Padding(
                padding: const EdgeInsets.only(top: SimianSpacing.s4),
                child: Semantics(
                  header: true,
                  child: Text(
                    l10n.searchRecentHeading,
                    style: theme.textTheme.titleMedium,
                  ),
                ),
              ),
              for (final r in _recent)
                Semantics(
                  button: true,
                  label: l10n.searchRecentTapLabel(r),
                  excludeSemantics: true,
                  child: ListTile(
                    leading: const Icon(Icons.history),
                    title: Text(r),
                    onTap: () => _submit(r),
                  ),
                ),
              Align(
                alignment: AlignmentDirectional.centerStart,
                child: TextButton(
                  onPressed: _clear,
                  child: Text(l10n.searchClearRecent),
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}
