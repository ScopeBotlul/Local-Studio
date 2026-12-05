# Local Studio 0.39.3 – Update trotz geschütztem Arbeitsstand

- Beenden für Updates scheitert nicht mehr an „Bitte zuerst ein Projekt öffnen oder den Arbeitsstand fortsetzen“: Bei einem geschützten Projekt war die ausgeblendete Speicheroption intern trotzdem aktiviert.
- Die Speicheroption wird nur für tatsächlich speicherbare Projekte aktiviert und übergeben. Projekt- oder Bildarbeitsstand-Recovery verhindert einen irrtümlichen Projektspeichervorgang beim Beenden; die vorhandene lokale Projektarbeitskopie bleibt erhalten.
- Normale bearbeitbare Projekte bieten weiterhin das Speichern der Projektdatei an. Abbrechen beendet die Update-Installation, ohne sie zu aktivieren.

Gezielte Frontend- und isolierte Windows-Prüfung mit echtem Projekt, Neustart und sauberem Programmabschluss. Updateangebot, Paketdownload und Installer-Aktivierung werden im Test kontrolliert ersetzt; es wird kein Installer ausgeführt. Erhalt der lokalen Projektarbeitskopie nach Neustart geprüft. Keine allgemeine Regression, GPU-Generierung oder neuer Installationsdurchlauf; bestehende Bundlegrößen-/Linkerhinweise bleiben. Keine vollständige Produktabnahme.

Falls die bisher installierte Version das Update blockiert: Update abbrechen, über die Glocke „Projekt wiederherstellen“ wählen, Update erneut starten. Die dann sichtbare Option zum Speichern der Projektdatei kann nach eigener Wahl genutzt oder abgewählt werden; die lokale Projektarbeitskopie bleibt erhalten.

Installer und Portable-ZIP enthalten keine Nutzerdateien oder Modellgewichte. Update-Metadaten sind mit dem bestehenden Schlüssel signiert. Bei portablem Update den Ordner Local-Studio-Data behalten.
