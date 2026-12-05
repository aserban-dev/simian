# ansible/

Day-2 operations (spec §2.5, FR-67, ADR 0041). **Only the owner runs these against a real environment**, `--check` included. Agents only lint them.

- Runs on the owner's machine (`localhost`, local connection) and talks only to Azure APIs (`az` CLI, signed in as the owner) and to PostgreSQL over TLS (`verify-full`). There is no SSH.
- Every secret comes from or goes to Key Vault at run time. Tasks that handle one set `no_log: true`. Inventories hold only names.
- DB playbooks open a temporary firewall rule `ansible-owner-tmp` for `-e owner_ip=<ip>` and always remove it.

| Playbook | Covers |
|---|---|
| `db_backup.yml` | on-demand `pg_dump` to the `pg-backups` container, kept 30 days |
| `db_restore.yml` | restore test (default: scratch DB, row check, drop), or restore into a new or existing DB |
| `db_readonly_users.yml` | `action=create|list|remove` read-only roles limited to named tables |
| `db_rotate_passwords.yml` | admin, app (alternating `simian_app_a`/`_b`, no downtime) and read-only passwords; also the first-run bootstrap |
| `kv_rotate_secrets.yml` | `phase=rotate` writes a new version and moves the app; `phase=retire` disables older versions |
| `tls_rotate.yml` | report certificates near expiry; `phase=replace` uploads and binds the custom-domain certificate |

Rotation is manual and quarterly, on the owner's calendar (ADR 0041).

## Checks

```
ansible-galaxy collection install -r ansible/requirements.yml
cd ansible && ansible-lint playbooks/ && for p in playbooks/*.yml; do ansible-playbook --syntax-check "$p"; done
```
