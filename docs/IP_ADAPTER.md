# IP-Adapter im Bildstudio

Unter **Studio → Bild erstellen → IP-Adapter** lassen sich Motiv, Stil oder Komposition eines lokalen Referenzbilds als zusätzliche Orientierung nutzen. Der Prompt bleibt weiterhin maßgeblich; dies ist keine pixelgenaue Kopie und kein FaceID. Die Auflösung der Ausgabe ist unabhängig von der Referenz. Ergebnisse bleiben bis zur bewussten Galerie-Speicherung temporär.

## Voraussetzungen

- Ein vollständiger SDXL-Checkpoint und laufendes ComfyUI.
- Die Erweiterung [ComfyUI_IPAdapter_plus](https://github.com/cubiq/ComfyUI_IPAdapter_plus) mit `IPAdapterModelLoader` und `IPAdapterAdvanced`.
- Passende **Safetensors** für SDXL-IP-Adapter und CLIP Vision. Beispiel: `ip-adapter-plus_sdxl_vit-h.safetensors` mit einem passenden ViT-H-Encoder. ViT-H und ViT-bigG sind nicht beliebig austauschbar. Gewichte und Lizenzbedingungen gibt es bei [h94/IP-Adapter](https://huggingface.co/h94/IP-Adapter). Bin-/Pickle-Dateien werden nicht akzeptiert.

Local Studio installiert weder Erweiterungen noch Modellabhängigkeiten automatisch. Fehlende Knoten oder nicht erreichbare Modelle werden gemeldet. Vulkan, Qwen Image und Inpainting sind in diesem ersten IP-Adapter-Pfad nicht unterstützt. Die eigentliche Inferenz übernimmt der separate ComfyUI-Prozess.

## Benutzung

1. SDXL auswählen und im IP-Adapter-Bereich ein Bild öffnen. PNG, JPEG, WebP und BMP werden über die vorhandene lokale Importprüfung als Arbeitskopie vorbereitet; das Original bleibt erhalten.
2. Adapter- und CLIP-Vision-Datei auswählen. Eigene Ordnernamen sind erlaubt. Bei verwaltetem ComfyUI registriert Local Studio die zusätzlichen Ordner und startet die Engine bei Bedarf vor der Generierung neu. Die Gewichte werden nicht verschoben oder dupliziert.
3. Mit Stärke **0,6**, Start **0** und Ende **1** beginnen. „Motiv und Stil“, „Stil“ oder „Komposition“ wählen. Start/Ende beziehen sich auf den Anteil des Samplingverlaufs. Stärke 0–2; Start muss vor Ende liegen.
4. **IP-Adapter übernehmen** aktiviert die Auswahl und ComfyUI. Änderungen erst mit diesem Button aktivieren. Dann Prompt, Ausgabeformat und gegebenenfalls passende SDXL-LoRAs einstellen und generieren.
5. **IP-Adapter deaktivieren** kehrt zur Generierung ohne Bildkonditionierung zurück.

Extern gestartetes ComfyUI wird nicht beendet. Dort entweder die Adapterdateien bereits unter `models/ipadapter` und `models/clip_vision` bereitstellen oder die Engine über Local Studio starten, damit die zusätzlichen Suchpfade eingelesen werden.

## Daten und Grenzen

Adapter-/Encoderdateien erhalten beim Einreihen SHA-256-Prüfsummen und bleiben gegen Änderungen gesperrt. Jeder Auftrag bekommt eine eigene geprüfte Referenzkopie. Der IP-Adapter wird nach LoRAs vor den Sampler geschaltet; Textencoder und VAE bleiben unverändert. PNG-Auftragsmetadaten und Wiederherstellung enthalten die Einstellungen. Projekte mit IP-Adapter verwenden Formatversion 6 und nehmen nur das Referenzbild auf; Modellgewichte bleiben externe Referenzen. Ältere App-Versionen können diese neuen Projekte nicht öffnen.

Bilder, Prompts und Modelle werden nur lokal verwendet. Die Bildübernahme in ComfyUI erfolgt ausschließlich über dessen lokalen Eingabeordner und Loopback-API. Verschiedene Adapter-/Encoderkombinationen erfordern passende Architekturversionen. Die UI garantiert weder visuelle Identität noch Architekturkompatibilität beliebiger Gewichte.

Verifikation für 0.38.0: siehe TEST_MATRIX.md. Kein vollständiger GPU-IP-Adapter-Lauf mit echten Adaptergewichten auf diesem Entwicklungsrechner nachgewiesen.
