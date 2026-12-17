# ruhrdev-home

Stand: **Lokaler Testendpunkt `GET /fooditems` mit PostgreSQL**. Maßgeblich sind die
[Architektur](docs/architecture/index.html) und der [Tech-Stack](docs/techstack/index.html).
`architecture/` verweist auf `docs/architecture/`, damit es nur eine Quelle gibt.

| Pfad | Inhalt |
| --- | --- |
| `platform/` | [Ansible-Rollen und Compose](platform/README.md) für die gemeinsame Plattform |
| `ruhr-shopping-list/backend/` | Cargo-Workspace: `app` (Binary), `core`, `rest-api`, `infra` (Bibliotheken), `tests/` für Integrationstests |
| `ruhr-shopping-list/clients/mobile/` | [Flutter-Projekt](ruhr-shopping-list/clients/mobile/README.md) für Android und iOS ohne Beispiel-App |
| `ruhr-shopping-list/contracts/openapi.yaml` | OpenAPI 3.1 für `GET /fooditems` |
| `ruhr-shopping-list/deploy/` | Eigenes leeres Compose-Projekt für das Backend |

Alle Rust-Abhängigkeiten stehen in `[workspace.dependencies]` in
[`backend/Cargo.toml`](ruhr-shopping-list/backend/Cargo.toml). Die Pakete erben
sie mit `workspace = true`. Der Core kennt weder Axum noch SQLx. TUI, Web,
zusätzliche Adapter und OpenTofu gehören laut Entwurf erst zum Ausbau.

## Einrichtung und Wiederherstellung

Im Repository-Root ausführen, auch nach einem frischen Checkout oder wenn
`.local/` gelöscht wurde:

```bash
./setup.sh
```

Voraussetzungen auf CachyOS/Arch Linux x86_64: [mise](https://mise.jdx.dev/getting-started.html),
Git, ein C-Linker, curl und unzip. Vor dem Download die
[Android-SDK-Bedingungen](https://developer.android.com/studio/terms) prüfen.
Für die Installation und die Caches mehrere GiB freien Speicher einplanen.

Das Skript lädt `tools.env` nur für den eigenen Prozess und vertraut der
Projektkonfiguration `mise.project.toml`. Es installiert keine Systempakete.

1. mise installiert Rust, Flutter mit Dart, JDK 21, Python, uv und die
   [Android-CLI](https://mise-versions.jdx.dev/tools/android-cli). Damit auch
   mise 2026.5 ohne den neuen Kurznamen funktioniert, ist das Registry-Backend
   `http:android-cli` mit Google-URL und SHA-256-Prüfsumme direkt eingetragen.
2. Die CLI richtet unter `.local/android-sdk/` die Command-line Tools für
   Flutter, Platform-Tools (ADB), Plattform 36, Build-Tools und NDK ein.
3. Cargo, Flutter und uv laden die Abhängigkeiten anhand der Lockfiles.
   Ansible liegt in `platform/ansible/.venv/`. Gradle wird beim ersten
   Android-Build über den Wrapper geladen.
4. Falls das systemweite `docker compose` verfügbar ist, validiert das Skript
   die Compose-Dateien. Es startet keine Container.

### Weitere Befehle nach dem Setup

Eine separate Bash im Repository-Root öffnen. `tools.env` setzt unter anderem
`HOME` um, damit Installationen, Vertrauensstatus und Caches lokal bleiben.

```bash
bash --noprofile --norc
source tools.env
mise ls
mise exec -- android --no-metrics sdk list
mise exec -- adb version
```

Die folgenden Prüfungen in dieser Shell vom Repository-Root ausführen.
Danach mit `exit` zurück zur normalen Shell für Git und SSH. Kein `sudo`
und kein `mise use -g` für die Projektbefehle.

### Abhängigkeiten auf Sicherheitslücken prüfen

```bash
source tools.env
mise run audit
```

mise installiert den fest versionierten [OSV-Scanner](https://google.github.io/osv-scanner/)
beim ersten Aufruf. Er sucht im Repository rekursiv nach unterstützten Lockfiles,
überspringt per `.gitignore` ausgeschlossene Verzeichnisse und prüft direkte und
transitive Abhängigkeiten gegen die OSV-Datenbank. Der Scan braucht Internetzugang
und ändert keine Lockfiles. Bei Funden endet die Task mit einem Fehlerstatus.

Aktuell erfasst die Task `Cargo.lock` (Rust-Backend), `pubspec.lock` (Flutter)
und `uv.lock` (Ansible/Python). Native Android-/iOS-Abhängigkeiten ohne
unterstütztes Lockfile und Container-Images sind nicht Teil dieses Scans.

### Rust-Tasks

Nach `source tools.env` im Repository-Root:

| Befehl | Funktion |
| --- | --- |
| `mise run rust:format` | Formatiert den gesamten Rust-Workspace. |
| `mise run rust:lint` | Prüft alle Rust-Ziele mit Clippy. |
| `mise run rust:run:dev` | Startet `ruhr-shopping-app` im Entwicklungsprofil. |
| `mise run rust:publish` | Baut Release-Executables lokal in `ruhr-shopping-list/backend/target/release/`, ohne Upload oder Deployment. |
| `mise run rust:test` | Führt die Workspace-Tests mit PostgreSQL aus (siehe unten). |

### Lokaler Testendpunkt und Integrationstests

Nach dem Setup im Repository-Root starten. Dafür muss Docker laufen und
`docker ps` ohne `sudo` funktionieren. Compose muss `up --wait` unterstützen.

```bash
./local-dev.sh
source tools.env  # nur wenn noch nicht in der Setup-Shell
mise run rust:run:dev
```

[`local-dev.sh`](local-dev.sh) startet nur PostgreSQL 18 im Hintergrund und
wartet, bis die Datenbank `shopping` auf `127.0.0.1:15432` erreichbar ist.
Die [lokale Compose-Datei](platform/compose.local.yaml) ist vom Deployment
getrennt. Nach dem Beenden der App mit Strg+C stoppt `./local-dev.sh down`
den Container. Die Daten bleiben im Docker-Volume erhalten.

Nur `rust:run:dev` verwendet standardmäßig diese Datenbank. Eine bereits
gesetzte `DATABASE_URL` hat Vorrang, etwa für eine eigene lokale Datenbank.
Die App wendet beim Start die eingebetteten SQLx-Migrationen aus
`ruhr-shopping-list/backend/infra/migrations/` an. Der Testendpunkt hat
keine Anmeldung und lauscht nur auf `127.0.0.1:3000`.

In einer zweiten Shell: `curl http://127.0.0.1:3000/fooditems`.
Eine neue Datenbank liefert `[]`. Nach
`INSERT INTO food_items (name) VALUES ('Milch'), ('Brot');` lautet die
Antwort `[{"name":"Brot"},{"name":"Milch"}]`.

Für die Tests eine **separate lokale Testinstanz** verwenden. Die Rolle muss
Datenbanken anlegen dürfen (`CREATEDB`) und in der angegebenen Datenbank
ein Schema erstellen können. SQLx legt pro Test eine eigene Datenbank an,
wendet dieselben Migrationen an und löscht die Testdatenbank bei Erfolg.

```bash
DATABASE_URL=postgresql://localhost/postgres mise run rust:test
```

### Rust-Formatierung

Das Projekt verwendet ausschließlich Rust Stable, auch für `rustfmt`.
Die [Workspace-Konfiguration](ruhr-shopping-list/backend/rustfmt.toml) setzt
Rust 2024, 90 Zeichen, vier Leerzeichen und kompakte Umbrüche (`Max`).

`mise run rust:format` teilt gruppierte Imports in einzelne `use`-Zeilen auf.
Die festgelegte Stable-Version akzeptiert `--config imports_granularity=Item`
über die Kommandozeile, aber nicht in `rustfmt.toml`. Die Option ist nicht
stabilisiert. Bei Rust-Updates die Importaufteilung erneut prüfen.
Ein einfaches `cargo fmt` behält die vorhandene Gruppierung bei.

Die [`.editorconfig`](.editorconfig) gibt für Rust-Dateien Einrückung, Zeilenlänge,
UTF-8 und LF-Zeilenenden vor. Neovim unterstützt EditorConfig nativ, in VS Code
gibt es dafür die Erweiterung **EditorConfig for VS Code**. Die Formatierung beim
Speichern ist eine persönliche Editor-Einstellung. EditorConfig selbst führt
`rustfmt` nicht aus. Für die vollständigen Regeln inklusive Importaufteilung
`mise run rust:format` verwenden.

### Prüfungen ohne Dienste oder Geräte

```bash
mise run rust:format -- --check
(cd ruhr-shopping-list/backend && mise exec -- cargo check --locked --workspace --tests)
(cd ruhr-shopping-list/clients/mobile && mise exec -- flutter analyze --no-pub)
(cd platform/ansible && mise exec -- uv run --locked ansible-playbook -i inventory/example.yml site.yml --syntax-check)
docker compose -f platform/compose.yaml config --quiet
docker compose -f platform/compose.local.yaml config --quiet
docker compose -f ruhr-shopping-list/deploy/compose.yaml config --quiet
mise exec -- flutter doctor -v
```

Die Konfigurationsprüfung benötigt keinen Docker-Daemon. `cargo check --tests`
prüft die vier Pakete mit dem Rust-Test-Harness, führt aber keine fachlichen Tests
aus. In Dart fehlt `main` noch; `flutter run` ist noch kein Abnahmekriterium.

## Systemcheck und offene Punkte

- **Docker und Compose** sind auf dem Entwicklungsrechner systemweit installiert,
  nicht über mise. Auf einem neuen CachyOS-/Arch-System bei Bedarf selbst
  `sudo pacman -Syu --needed docker docker-compose` ausführen. Für lokalen
  Containerbetrieb zusätzlich `sudo systemctl enable --now docker.service`.
  Siehe [ArchWiki](https://wiki.archlinux.org/title/Docker).
  PostgreSQL, Rauthy und Caddy sollen später als Container laufen.
- **Kein Android-Testgerät verbunden, kein Emulator eingerichtet.** Ein Handy mit
  [USB-Debugging](https://developer.android.com/studio/run/device) genügt.
  In der Setup-Shell mit `mise exec -- adb devices` prüfen. Alternativ einen
  [Emulator](https://developer.android.com/studio/run/emulator) einrichten.
- **iOS:** [Xcode und macOS](https://docs.flutter.dev/platform-integration/ios/setup)
  sind für native Builds erforderlich; kein lokaler iOS-Build unter Arch Linux.
- **Optionale Flutter-Ziele:** Die Hinweise zu [Chrome/Chromium](https://wiki.archlinux.org/title/Chromium)
  und [Ninja](https://ninja-build.org/) betreffen nur Web bzw. Linux-Desktop.
  Für diese Ziele bei Bedarf selbst `sudo pacman -Syu --needed chromium ninja`
  ausführen und für Flutter `CHROME_EXECUTABLE=/usr/bin/chromium` setzen.

## Nächster Arbeitsschritt

Vor dem ersten Feature die App-IDs und die AppAuth-Rücksprungadresse festlegen.
Die Ansible-Rollen und Compose-Dateien für das Deployment sind bewusst noch leer.
