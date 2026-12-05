# Local Studio 0.39.0 – Comic Studio

- Comic Studio direkt rechts neben Bild erstellen: Charakterbibliothek, feste Charakter-Prompts, globaler Stil-/Negative Prompt und Storyboard mit gespeicherten Seeds.
- Getrennte IP-Adapter für Zeichenstil, Charaktere und Komposition mit eigenen Gewichtungen und Samplingzeiträumen. Szenen einzeln oder als sequenzielle Serie generieren, stoppen, erneut generieren, duplizieren, umsortieren und an den vorhandenen Bildeditor übergeben.
- ComfyUI verwendet geteilte Loader und stabile Encoding-Knoten zur möglichen Wiederverwendung unveränderter Embeddings. Keine parallele Serieninferenz und kein eigener unbegrenzter VRAM-Cache; tatsächliche Cachehaltung bleibt ComfyUI überlassen.
- Comic-Projekte speichern Referenzbilder, Ergebnisse, Prompts, Seeds und Einstellungen. Alte Projekte und bisherige einzelne IP-Adapter bleiben lesbar. Comic-Projekte verwenden Format 7 und benötigen diese oder eine neuere Version; Modellgewichte bleiben externe Verweise.
- Comicseiten mit Panelraster und mehreren editierbaren Sprechblasen pro Szene zusammensetzen und als PNG/JPEG in die Galerie exportieren. Bestehende Projekt-, Ebenen- und Exportfunktionen werden weiterverwendet.

Voraussetzungen: SDXL-Safetensors-Checkpoint, ComfyUI_IPAdapter_plus einschließlich IPAdapterEncoder/IPAdapterEmbeds und passende Adapter-/CLIP-Vision-Safetensors. Keine automatische Installation von Modellcode oder Gewichten. Mehrere Charakterreferenzen beeinflussen die gesamte Szene; keine garantierte räumliche Trennung oder Identitätskonsistenz. Keine Vulkan-/Qwen-/FaceID-Comicadapter. Anleitung: docs/COMIC_STUDIO.md im Quellrepository.

Prüfgrenzen: gezielte Frontend-/Rust- und isolierte Windows-Prüfungen. Serienorchestrierung wurde mit ausdrücklich kontrollierten Inferenz-Fixtures geprüft; Projektmedien, Seitenkomposition und Export tatsächlich lokal ausgeführt. Kein vollständiger GPU-Comiclauf mit echten Adaptergewichten und keine visuelle Qualitätsabnahme. Keine vollständige Regression oder erneute Installationsprüfung; bestehende Bundlegrößen-/Linkerhinweise bleiben. Keine vollständige Produktabnahme.

Installer und Portable-ZIP enthalten keine Nutzerdateien oder Modellgewichte. Update-Metadaten sind mit dem bestehenden Schlüssel signiert. Bei portablem Update den Ordner Local-Studio-Data behalten.
