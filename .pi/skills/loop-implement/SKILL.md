---
name: loop-implement
description: Implementiere Features, Bugfixes und Refactorings in ruhrdev-home in kleinen, überprüfbaren Schritten. Verwende diesen Ablauf bei Codeänderungen und bei /loop-implement.
---

# Implementierungsablauf

Lies die [Projektregeln](../../../AGENTS.md). Fehlt ein eindeutiger Auftrag
auch im Gespräch, frage nach dem gewünschten Ergebnis, bevor du Dateien änderst.

## Ziel festlegen

1. Prüfe den Arbeitsstand mit `git status --short`. Bewahre fremde Änderungen.
   Lies den betroffenen Code, vorhandene Tests und relevante Verträge.
2. Formuliere ein beobachtbares Abnahmekriterium pro gewünschtem Verhalten.
   Kläre offene Fragen, wenn unterschiedliche Antworten die Umsetzung ändern.

## Pro Abnahmekriterium wiederholen

1. **Nachweis wählen.** Benenne den Fehler, den die Prüfung erkennen soll.
   Nutze einen passenden vorhandenen Test oder ergänze gezielt einen Fall
   nach den Projektregeln. Reproduziere Bugs möglichst vor dem Fix und prüfe,
   dass der Test aus dem erwarteten Grund fehlschlägt. Ist kein neuer Test
   sinnvoll, wähle eine konkrete bestehende oder manuelle Prüfung.
2. **Implementieren.** Ändere nur das für dieses Kriterium Nötige.
   Führe nach jedem Speichern die passenden Format- und Lintprüfungen unten
   aus, auch bei Testcode. Behebe die Befunde und prüfe erneut.
3. **Verifizieren.** Führe zuerst den gewählten Test oder die manuelle
   Prüfung aus. Vergleiche Ist und Soll. Bei Abweichungen ermittle die Ursache
   und wiederhole den betroffenen Schritt. Ändere die Erwartung nur, wenn
   der fachliche Vertrag sie widerlegt.
4. **Vereinfachen.** Lies den Diff als fachlichen Ablauf. Verbessere unklare
   Namen, unnötige Abstraktionen und Fehlerpfade. Wiederhole nach Änderungen
   die Prüfungen. Gehe erst dann zum nächsten Kriterium über.

Fehlt eine Voraussetzung oder gibt es keinen neuen Lösungsansatz, wiederhole
nicht blind denselben Befehl. Benenne den Blocker und die kleinste nötige
Entscheidung oder Maßnahme. Markiere das Kriterium als offen.

## Prüfungen im Projekt

Nutze für Projektwerkzeuge eine separate Bash ab Repository-Root mit
`source tools.env` (setzt unter anderem `HOME` um). Details: [README](../../../README.md).

- **Rust:** `mise run rust:format -- --check`, bei Abweichungen
  `mise run rust:format`, danach erneut prüfen. Die Formatierung erfasst den
  gesamten Workspace; schütze fremde Änderungen. Lint: `mise run rust:lint`.
  Tests: `mise run rust:test`. Prüfe, dass Cargo neue Integrationstests
  tatsächlich ausführt; `backend/tests/` allein ist kein Testziel.
- **Flutter:** In `ruhr-shopping-list/clients/mobile/` geänderte Dart-Dateien
  mit `mise exec -- dart format <Dateien>` formatieren, dann
  `mise exec -- flutter analyze --no-pub`. Vorhandene Tests mit
  `mise exec -- flutter test --no-pub` ausführen.
- **Andere Dateien:** Nutze die passenden Projektprüfungen, etwa den
  Ansible-Syntaxcheck oder die Compose-Validierung aus der README.
  Starte keine fachfremden Tests für reine Dokumentationsänderungen.

## Abschluss

Führe die betroffenen Testsuiten und abschließenden Stilprüfungen aus.
Prüfe `git diff --check`, den Diff und neue Dateien auf unbeabsichtigte
Änderungen. Vergleiche das Ergebnis mit allen Abnahmekriterien.
Berichte knapp, was sich geändert hat, welche Prüfungen tatsächlich liefen
und was offen blieb. Begründe kurz, falls kein neuer Test nötig war.
