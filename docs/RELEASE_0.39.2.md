# Local Studio 0.39.2 – Gesperrte Comic-Eingaben

- Comic Studio erklärt jetzt den Wiederherstellungszustand nach einem Neustart. **Comic fortsetzen** stellt den bestehenden Projektarbeitsstand wieder her und gibt Modell-Dropdown sowie Textfelder frei.
- Referenzen, Szenen, Einstellungen und Seeds bleiben erhalten. Vor dem Fortsetzen bleiben Speichern und Neuanlegen geschützt. Keine automatische oder destruktive Wiederherstellung; derselbe bestehende Projekt-Recoverypfad wird verwendet.

Gezielte Frontend-/Rust- und isolierte Windows-Prüfung mit tatsächlichem App-Neustart, erhaltenem Projekt/Seed, bearbeitbaren Feldern und persistierten Änderungen. Die bisherigen Comic- und Paketnachweise werden für unveränderte Funktionen wiederverwendet. Kein vollständiger GPU-Comiclauf, keine allgemeine Regression und kein neuer Installationsdurchlauf; bestehende Bundlegrößen-/Linkerhinweise bleiben. Keine vollständige Produktabnahme.

Comic-Voraussetzungen bleiben: SDXL-Safetensors, ComfyUI_IPAdapter_plus einschließlich IPAdapterEncoder/IPAdapterEmbeds und passende Adapter-/CLIP-Vision-Gewichte. Keine Garantie räumlich getrennter Charakteridentitäten. Comic-Projekte verwenden Format 7; Modellgewichte bleiben externe Verweise.

Installer und Portable-ZIP enthalten keine Nutzerdateien oder Modellgewichte. Update-Metadaten sind mit dem bestehenden Schlüssel signiert. Bei portablem Update den Ordner Local-Studio-Data behalten.
