# Local Studio 0.39.1 – Modellwahl im Comic Studio

- Modell-Dropdown im Comic Studio ergänzt: passende SDXL-Checkpoints aus derselben Modellbibliothek wie im Bildstudio, mit Größenanzeige in GB.
- Gemeinsame Auswahlkomponente für Bild- und Comic-Studio; Qwen-GGUFs werden im Comic Studio ausgefiltert. Der Katalog wird beim Öffnen des Comic-Bereichs aktualisiert.
- Manuelle Dateiauswahl bleibt verfügbar. Gespeicherte oder manuelle Modellpfade bleiben im Dropdown sichtbar und werden mit dem Projekt wiederhergestellt.

Gezielte Frontend- und isolierte Windows-Prüfung; die bereits dokumentierten Comic-Projekt-/IP-Adapter-Prüfungen werden für unveränderten Backendcode wiederverwendet. Kein vollständiger GPU-Comiclauf mit echten Adaptergewichten, keine allgemeine Regression und kein neuer Installationsdurchlauf. Bestehende Bundlegrößen-/Linkerhinweise bleiben. Keine vollständige Produktabnahme.

Comic-Voraussetzungen bleiben: SDXL-Safetensors, ComfyUI_IPAdapter_plus einschließlich IPAdapterEncoder/IPAdapterEmbeds und passende Adapter-/CLIP-Vision-Gewichte. Mehrere Charakterreferenzen garantieren keine getrennte räumliche Zuordnung oder Identitätskonsistenz. Comic-Projekte verwenden Format 7; Modellgewichte bleiben externe Verweise.

Installer und Portable-ZIP enthalten keine Nutzerdateien oder Modellgewichte. Update-Metadaten sind mit dem bestehenden Schlüssel signiert. Bei portablem Update den Ordner Local-Studio-Data behalten.
