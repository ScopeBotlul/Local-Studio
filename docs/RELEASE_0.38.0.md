# Local Studio 0.38.0 – IP-Adapter für SDXL

- Bildstudio: lokales IP-Adapter-Referenzbild, Adapter-/CLIP-Vision-Auswahl, Motiv/Stil/Komposition, Stärke und Samplingzeitraum.
- ComfyUI-SDXL-Anbindung mit kombinierbaren LoRAs. Eigene Modellordner werden für die verwaltete Engine registriert; Originaldateien bleiben erhalten.
- Unabhängige Ausgabeauflösung, geprüfte Referenzkopien pro Auftrag, SHA-256 und Dateisperren für Adapter/Encoder. Einstellungen wiederherstellbar; Projekte transportieren die Referenzbilder ohne Modellgewichte.
- Fehlende Erweiterung oder ungeeigneter Enginepfad wird verständlich angezeigt. Keine automatische Installation von Modellgewichten oder Abhängigkeiten.

Voraussetzungen: ComfyUI_IPAdapter_plus und zueinander passende SDXL-IP-Adapter-/CLIP-Vision-Safetensors. Kein FaceID, Vulkan-IP-Adapter, Qwen-IP-Adapter oder IP-Adapter-Inpainting. Neue Projekte mit IP-Adapter benötigen 0.38.0 (Projektformat 6). Anleitung: docs/IP_ADAPTER.md im Quellrepository.

Prüfgrenzen: gezielte Rust-, Frontend- und isolierte Windows-Oberflächenprüfung; kein vollständiger GPU-IP-Adapter-Lauf mit echten Gewichten, keine allgemeine Regression und kein neuer Installationsdurchlauf. Die bestehende Bundlegrößenwarnung bleibt. Dieser Entwicklungsstand ist keine vollständige Produktabnahme.

Installer und portable ZIP enthalten keine Benutzerdateien oder Modellgewichte. Update-Metadaten werden mit dem bestehenden Schlüssel signiert. Bei portablem Update den Ordner Local-Studio-Data behalten.
