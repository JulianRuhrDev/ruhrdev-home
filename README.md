# ruhrdev-home

Stand: **Projektgerüst ohne Anwendungslogik**. Maßgeblich sind die
[Architektur](docs/architecture/index.html) und der [Tech-Stack](docs/techstack/index.html).
`architecture/` verweist auf `docs/architecture/`, damit es nur eine Quelle gibt.

| Pfad | Inhalt |
| --- | --- |
| `platform/` | [Ansible-Rollen und Compose](platform/README.md) für die gemeinsame Plattform |
| `ruhr-shopping-list/backend/` | Cargo-Workspace: `app` (Binary), `core`, `rest-api`, `infra` (Bibliotheken), `tests/` für spätere Integrationstests |
| `ruhr-shopping-list/clients/mobile/` | [Flutter-Projekt](ruhr-shopping-list/clients/mobile/README.md) für Android und iOS ohne Beispiel-App |
| `ruhr-shopping-list/contracts/openapi.yaml` | OpenAPI 3.1 ohne Endpunkte |
| `ruhr-shopping-list/deploy/` | Eigenes leeres Compose-Projekt für das Backend |

Alle Rust-Abhängigkeiten stehen in `[workspace.dependencies]` in
[`backend/Cargo.toml`](ruhr-shopping-list/backend/Cargo.toml). Die Pakete erben
sie mit `workspace = true`. Der Core kennt weder Axum noch SQLx. TUI, Web,
zusätzliche Adapter und OpenTofu gehören laut Entwurf erst zum Ausbau.

## Weiterarbeiten auf diesem Rechner

Im Repository-Root eine **separate Bash** öffnen. `tools.env` setzt unter anderem
`HOME` für diese Shell um. So landen mise-Installationen, Vertrauensstatus,
SDKs und Caches unter `.local/` statt im Benutzerprofil. Die Ansible-Umgebung
liegt unter `platform/ansible/.venv/`. Git außerhalb dieser Shell verwenden.

```bash
bash --noprofile --norc
source tools.env
mkdir -p "$HOME" "$TMPDIR"
mise trust mise.project.toml
mise ls
```

Die Versionen stehen bewusst in `mise.project.toml`, damit ein global aktives
mise beim Betreten des Verzeichnisses keine Installation auslöst. Alle folgenden
Projektbefehle **in dieser Shell vom Repository-Root aus** ausführen. Zum Schluss
mit `exit` verlassen. Kein `mise use -g` und kein `sudo` für die Projektbefehle.

### Nur bei frischem Checkout oder fehlenden Abhängigkeiten

Voraussetzungen: [mise](https://mise.jdx.dev/getting-started.html), Git, ein
C-Linker, curl und unzip. Auf diesem Rechner vorhanden. Für eine neue Installation
auf Arch/CachyOS bei Bedarf selbst `sudo pacman -Syu --needed mise git base-devel curl unzip`
ausführen. Das lokale Setup benötigt mehrere GiB Speicherplatz.

```bash
mise install
mise exec -- android --no-metrics sdk install platform-tools platforms/android-36 build-tools/36.0.0 ndk/28.2.13676358
mise exec -- cargo fetch --locked --manifest-path ruhr-shopping-list/backend/Cargo.toml
(cd ruhr-shopping-list/clients/mobile && mise exec -- flutter pub get --enforce-lockfile)
mise exec -- uv sync --locked --project platform/ansible
```

Die [Android-SDK-Bedingungen](https://developer.android.com/studio/terms) vor der
Installation prüfen. Die Android-CLI installiert die Pakete innerhalb von
`ANDROID_HOME` aus mise. Gradle läuft über den Flutter-Wrapper; keine separate
systemweite Gradle-, Dart- oder Ansible-Installation erforderlich. Ansible
enthält die Collections `community.docker` und `community.postgresql`.

### Rust-Formatierung

Die [Workspace-Konfiguration](ruhr-shopping-list/backend/rustfmt.toml) setzt
Rust 2024, 90 Zeichen, vier Leerzeichen, kompakte Umbrüche (`Max`) und einen
Import pro Zeile (`imports_granularity = "Item"`).

Für die Importregel installiert `./setup.sh` eine festgelegte Nightly-Version
parallel zu Stable. Nur der Formatter wird daraus verwendet: `tools.env` setzt
`RUSTFMT` für `cargo fmt` und `mise run rust:format` auf `.local/bin/rustfmt`.
Ohne diese Umgebung ignoriert Stable die Importregel. Builds, Tests und
Clippy bleiben auf Stable.

Die [`.editorconfig`](.editorconfig) gibt für Rust-Dateien Einrückung, Zeilenlänge,
UTF-8 und LF-Zeilenenden vor. Neovim unterstützt EditorConfig nativ, in VS Code
gibt es dafür die Erweiterung **EditorConfig for VS Code**. Die Formatierung beim
Speichern ist eine persönliche Editor-Einstellung. EditorConfig selbst führt
`rustfmt` nicht aus. Für die vollständigen Regeln inklusive Importaufteilung
`mise run rust:format` verwenden.

### Prüfungen ohne Dienste oder Geräte

```bash
(cd ruhr-shopping-list/backend && mise exec -- cargo fmt --all -- --check && mise exec -- cargo check --locked --workspace --tests)
(cd ruhr-shopping-list/clients/mobile && mise exec -- flutter analyze --no-pub)
(cd platform/ansible && mise exec -- uv run --locked ansible-playbook -i inventory/example.yml site.yml --syntax-check)
mise exec -- docker-cli-plugin-docker-compose -f platform/compose.yaml config --quiet
mise exec -- docker-cli-plugin-docker-compose -f ruhr-shopping-list/deploy/compose.yaml config --quiet
mise exec -- flutter doctor -v
```

Das Compose-Binary heißt im installierten mise-Paket `docker-cli-plugin-docker-compose`.
Die Konfigurationsprüfung benötigt keinen Docker-Daemon. `cargo check --tests`
prüft die vier Pakete mit dem Rust-Test-Harness, führt aber keine fachlichen Tests
aus. Die regulären Einstiegspunkte `main` in Rust und Dart fehlen absichtlich;
`cargo build` und `flutter run` sind noch keine Abnahmekriterien.

## Systemcheck und offene Punkte

- **CachyOS/Arch x86_64:** Rust, Flutter/Dart, JDK 21, Android SDK 36, NDK,
  ADB, Gradle, Python, uv, Ansible und Compose sind projektlokal verfügbar.
  Flutter bestätigt die Android-Toolchain. Die Gradle-Abhängigkeiten für
  `debugRuntimeClasspath` wurden aufgelöst. Es wurde keine APK gebaut.
- **Docker Engine fehlt.** Nur für lokalen Containerbetrieb oder auf dem Zielhost
  erforderlich. [ArchWiki](https://wiki.archlinux.org/title/Docker) ·
  [Docker Engine](https://docs.docker.com/engine/install/). Bei Bedarf **außerhalb**
  der Setup-Shell auf CachyOS/Arch selbst ausführen:

  ```bash
  sudo pacman -Syu --needed docker docker-compose
  sudo systemctl enable --now docker.service
  sudo docker info
  sudo docker compose version
  ```

  PostgreSQL, Rauthy und Caddy sollen später als Container laufen, nicht als
  lokale Systempakete. Noch keine Images, Volumes, Zugangsdaten oder VPS-Verbindungen.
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
Danach den ersten REST-Vertrag mit Tests planen. `backend/tests/` ist bislang nur
reserviert; Integrationstests später einem Paket über `[[test]]` zuordnen.
Die Ansible-Rollen, Compose-Dienste und Migrationen sind bewusst noch leer.
