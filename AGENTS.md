# Entwicklungsregeln für ruhrdev-home

Diese Regeln gelten im gesamten Repository. Folge bei Features, Bugfixes und
Refactorings dem [Implementierungsablauf](.pi/skills/loop-implement/SKILL.md).
In Pi: `/loop-implement <Aufgabe>`.

## Teste Verhalten, nicht die Implementierung

Frage vor jedem neuen Test: **Welcher konkrete Fehler würde diesen Test rot
machen, und an welchem Ergebnis würde er ihn erkennen?** Fehlt eine klare
Antwort, schreibe keinen Test. Erweitere vorhandene Fälle, statt sie zu kopieren.

- **Geschäftslogik:** Prüfe fachliche Ergebnisse, Zustandsänderungen oder
  konkrete Fehler. Wähle Grenzfälle dort, wo sich das erwartete Verhalten ändert.
- **Datenbankabfragen:** Prüfe neue oder geänderte Queries mit isolierten
  Testdaten gegen die vorgesehene Datenbank. Prüfe das Ergebnis, nicht den
  SQL-Text. Beispiel: Lege Artikel in zwei Listen an und prüfe, dass die
  Abfrage für eine Liste exakt deren Artikel liefert.
- **HTTP-Endpunkte:** Teste neue oder geänderte Endpunkte über den Router
  als Integrationstest. Prüfe Status und vereinbarte Antwort oder Wirkung
  gemäß OpenAPI. Berücksichtige relevante Fehler- und Berechtigungsfälle.
- **Keine Doppelarbeit:** Prüfe jede Regel auf der einfachsten Ebene, die den
  Fehler zuverlässig erkennt. Deckt ein Endpunkttest mit echter Testdatenbank
  die Abfrage bereits vollständig ab, dupliziere denselben Fall nicht.
- Keine Tests für triviale Getter oder Setter, reine Weiterleitungen oder
  bloßes „läuft ohne Absturz“. Prüfe bei einem Setter mit Validierung die
  fachliche Regel, nicht die Zuweisung. Bei unverändertem Verhalten genügen
  passende bestehende Tests.

## Schreibe für Menschen

- Verwende die Fachbegriffe aus Domäne, Vertrag und bestehendem Code.
  Benenne Werte nach ihrer Bedeutung und Funktionen nach ihrer Handlung.
  `remove_item_from_list` sagt mehr als `process_data`.
- Halte einen zusammengehörigen Ablauf zusammen. Extrahiere einen Schritt,
  wenn er eine eigenständige, klar benennbare Aufgabe erfüllt und dadurch der
  Ablauf leichter lesbar wird. Keine festen Zeilenziele oder Ketten aus
  Einzeilern, die zum Verstehen ständiges Springen erfordern.
- Wenige ähnliche, feste Schritte dürfen explizit bleiben, wenn eine Schleife
  oder Abstraktion sie verschleiern würde. Verwende Schleifen für gleichartige
  Elemente einer Sammlung. Halte dieselbe fachliche Regel an einer Stelle.
- Behandle erwartbare Fehler explizit. Verschlucke keine Fehler und melde
  keinen Erfolg, wenn eine notwendige Operation fehlgeschlagen ist.

## Prüfe nach jedem Speichern

- Prüfe geänderten Code einschließlich Tests unmittelbar nach dem Speichern
  mit den vorhandenen Formatierern und Lintern. Beachte `.editorconfig` und
  die Konfiguration des jeweiligen Teilprojekts.
- Wende sichere automatische Korrekturen an und kontrolliere den Diff.
  Behebe auch Warnungen und Verbesserungshinweise im geänderten Code,
  selbst bei erfolgreichem Exit-Code. Prüfe danach erneut.
- Schalte keine Regeln ab und schwäche keine Tests ab, um grüne Prüfungen
  zu erhalten. Falls ein Vorschlag dem fachlichen Vertrag widerspricht,
  kläre den Konflikt. Melde fehlende Werkzeuge und unabhängige Altbefunde,
  statt fremden Code nebenbei umzuschreiben.
