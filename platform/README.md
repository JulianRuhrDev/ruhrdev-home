# Gemeinsame Plattform

`ansible/site.yml` bindet leere Rollen ein. Die Rollen enthalten noch keine
Aufgaben und `compose.yaml` enthält keine Dienste. Das Beispielinventar
verwendet absichtlich eine ungültige Domain.

| Rolle | Vorgesehene Aufgabe |
| --- | --- |
| `host` | VPS, Docker mit Compose-Plugin, Firewall und gemeinsame Netze vorbereiten |
| `postgresql` | Eine Instanz, getrennte Datenbanken und Rollen für `shopping` und `rauthy`; keine veröffentlichten Datenbankports |
| `rauthy` | OIDC-Provider, HTTPS-Issuer, öffentlicher Client `shopping-mobile` mit PKCE und eigene API-Audience |
| `caddy` | HTTPS für Rauthy und API; nur 80/443 veröffentlichen, Adminzugang separat absichern |
| `backups` | Datenbanken und vollständigen Rauthy-Schlüsselsatz separat sichern, Wiederherstellung isoliert testen |

Das [zweite Compose-Projekt](../ruhr-shopping-list/deploy/compose.yaml)
ist nur für das API-Image vorgesehen. Die gemeinsamen Netze müssen später
explizit als externe Netze referenziert werden. Reihenfolge: Plattform,
Datenbankbereitschaft, Migrationen, API.

[Setup und Syntaxprüfung](../README.md). Für einen echten Betrieb das Inventar
und alle Secrets außerhalb von Git halten. Die isolierte Setup-Shell hat ein
eigenes Home und verwendet deshalb nicht automatisch die SSH-Konfiguration
des Benutzers. Noch keinen VPS ansprechen.
