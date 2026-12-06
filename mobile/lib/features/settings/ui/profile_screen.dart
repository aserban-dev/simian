import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../../core/l10n/app_localizations.dart';
import '../domain/info_links.dart';
import 'open_link.dart';

/// The Profile tab: a settings list that works for guests (FR-17.AC-10).
class ProfileScreen extends ConsumerWidget {
  const ProfileScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(l10n.profileTitle)),
      body: SafeArea(
        top: false,
        child: ListView(
          children: [
            _Row(
              icon: Icons.photo_library_outlined,
              label: l10n.photoCreditsTitle,
              onTap: () => context.go('/profile/credits'),
            ),
            _Row(
              icon: Icons.privacy_tip_outlined,
              label: l10n.privacyPolicyTitle,
              hint: l10n.openLinkHint,
              trailing: Icons.open_in_new,
              onTap: () => openExternalLink(context, ref, privacyPolicyUrl),
            ),
            _Row(
              icon: Icons.info_outline,
              label: l10n.aboutTitle,
              onTap: () => context.go('/profile/about'),
            ),
          ],
        ),
      ),
    );
  }
}

class _Row extends StatelessWidget {
  const _Row({
    required this.icon,
    required this.label,
    required this.onTap,
    this.hint,
    this.trailing = Icons.chevron_right,
  });

  final IconData icon;
  final String label;
  final String? hint;
  final IconData trailing;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) => Semantics(
    button: true,
    label: label,
    hint: hint,
    excludeSemantics: true,
    onTap: onTap,
    child: ListTile(
      leading: Icon(icon),
      title: Text(label),
      trailing: Icon(trailing),
      onTap: onTap,
    ),
  );
}
