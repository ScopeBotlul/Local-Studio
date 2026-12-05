# Release 0.36.31 published (2026-09-30)

- Version 0.36.31 is public at https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.31. It contains the local Wan image-to-GIF path with Safetensors and GGUF support.

# GIF Studio - Wan image-to-GIF path (2026-09-30)

- GIF Studio now has a real local Wan image-to-video path: it copies one selected start image into ComfyUI's input area, validates the exact ComfyUI nodes and installed model names through the local API, asks ComfyUI to decode an image sequence, and encodes the returned frames into a local GIF in the selected gallery folder.
- The user chooses the Wan safetensors file, start image, movement prompt or tags, negative prompt, size and frame count. Tags are prompt text; a start image remains required for the image-to-video workflow.
- The adapter accepts only Wan safetensors located in ComfyUI/models/diffusion_models, accepts Wan Safetensors and Wan GGUF diffusion models, requires a 16-pixel image dimension grid and a Wan frame count of 5 + 4n. Temporary imported and decoded frame files are removed after GIF encoding.
- No remote inference, model download, or model code execution was added.
# Version 0.36.30 – kompakte Studioansicht (2026-09-29)`r`n`r`n- Die redundanten Statusleisten für aktive Bildaufträge wurden aus dem Studio entfernt. Laufende Aufträge bleiben unter Aufträge und im Canvas sichtbar.`r`n`r`n# Qwen Image 2.1 GGUF — Implementierung (2026-09-28)

- Das Bildstudio erkennt ausschließlich `qwen-image-2.1*.gguf` als Qwen-Image-Modell und leitet es automatisch an ComfyUI weiter. Andere GGUF-Dateien, insbesondere Chatmodelle, bleiben vom Bildadapter ausgeschlossen.
- Der echte Workflow verwendet `UnetLoaderGGUF`, `qwen3vl_8b_int8_convrot.safetensors`, `qwen_image_2.1_vae_bf16.safetensors`, `TextEncodeQwenImage21`, AuraFlow-Sampling und ComfyUIs lokale HTTP-API. Modellnamen werden vor jedem Auftrag aus `object_info` aufgelöst.
- Die Vorprüfung benennt fehlenden GGUF-Loader, Encoder, VAE oder Qwen-Knoten konkret. Der GGUF muss in `ComfyUI\models\diffusion_models` liegen; Encoder und VAE gehören jeweils in die passenden ComfyUI-Modellordner. LoRAs werden für diesen neuen Qwen-Pfad bewusst abgewiesen, bis ein kompatibler eigener Pfad implementiert und geprüft ist.
- Kein Modell, Prompt oder Ergebnis verlässt den Rechner.`n- Version 0.36.29 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.29 veröffentlicht.
# Bildstudio — anpassbare Arbeitsbereiche (2026-09-27)

- Die linke Konfiguration startet mit 410 px, die rechte Studio-Galerie mit 300 px.
- Zwei Trennleisten erlauben das Ziehen der Breite; Pfeiltasten, Pos1/Ende und Doppelklick sind als zugängliche Alternativen vorhanden.
- Die Breiten werden ausschließlich lokal im Browserprofil gespeichert. Bei schmalen Fenstern wird die Galerie weiterhin unter den Arbeitsbereich gelegt.
- Version 0.36.25 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.25 als Latest veröffentlicht und über vollständige öffentliche Downloads verifiziert.

# Version 0.36.24 — Implementierung (2026-09-27)

- Zustandsaktualisierungen entfernen kein natives Popup-Menü mehr während es geöffnet ist. Dadurch bleiben Datei, Bearbeiten, Ansicht und Hilfe auch nach wiederholter Nutzung bedienbar.
- Download- und Benachrichtigungsübersicht sind nicht-blockierende Dropdowns. Sie schließen per Escape oder Klick außerhalb, lassen die Titelleiste aber aktiv.
- Beide Dropdowns übernehmen den gespeicherten UI-Zoom. Die Titelleiste behält bei geöffnetem Dropdown ihre feste Windows-Höhe und Position.
- Version 0.36.24 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.24 als Latest veröffentlicht und über vollständige öffentliche Downloads verifiziert.
- Releasehinweise: [docs/RELEASE_0.36.24.md](docs/RELEASE_0.36.24.md).

# Version 0.36.23 — Implementierung (2026-09-27)

- Bei NVIDIA bleibt die automatische Bildengine bei einem als ComfyUI-Checkpoint registrierten Modell auf ComfyUI, auch wenn dessen API-Prüfung kurzzeitig fehlschlägt. So startet Local Studio nicht unbemerkt den RAM-intensiveren Vulkan-Worker.
- Die `resource_memory`-Meldung nennt jetzt ausdrücklich die Bildengine und bietet ComfyUI als alternative Engine an.
- Die lokale Auftragsdatenbank zeigte vier erfolgreiche ComfyUI-Aufträge und anschließend zwei sofortige Vulkan-Abbrüche mit `resource_memory`; Generierung und Checkpoint waren dabei nicht fehlgeschlagen.
- Version 0.36.23 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.23 als Latest veröffentlicht.
- Releasehinweise: [docs/RELEASE_0.36.23.md](docs/RELEASE_0.36.23.md).

# Version 0.36.22 — Implementierung (2026-09-27)

- ComfyUI darf bis zu 180 Sekunden für den lokalen API-Start brauchen. Eine Start-Sperre verhindert parallele Startprozesse, wenn automatischer Start, UI-Klick und Studio-Auftrag zeitlich zusammentreffen.
- Das laufende Windows-Icon zeichnet jetzt dieselben drei schrägen Balken wie das Produktlogo und übernimmt weiterhin die gewählte Akzentfarbe.
- Version 0.36.22 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.22 als Latest veröffentlicht.
- Releasehinweise: [docs/RELEASE_0.36.22.md](docs/RELEASE_0.36.22.md).

# Release 0.36.17 veröffentlicht – echtes Taskleistenicon und Studio-Name (2026-09-27)

Der zentrale Arbeitsbereich heißt in der Hauptnavigation wieder **Studio**; die Unterleiste für Bild, Editor, Video und GIF bleibt bestehen. Die Akzentfarbe wird nicht länger nur über Tauri als kleines Windows-Fenstericon gesetzt. Ein eng begrenzter nativer IPC-Pfad validiert das lokal erzeugte 64×64-PNG, setzt `ICON_BIG`, `ICON_SMALL` und `ICON_SMALL2` am Hauptfenster und liest `ICON_BIG` anschließend mit `WM_GETICON` zurück. Damit erhält die laufende Taskleistenschaltfläche den Akzent, während Datei-, Desktop- und Startmenüicons statisch bleiben.

11 gezielte Frontendtests, der neue Rust-Grenztest, Rust-Compilercheck, Produktions- und optimierter Tauri-Build sowie die reale isolierte Release-App sind bestanden. Der native Lauf öffnet **Studio**, wechselt die Akzentfarbe mehrfach, bestätigt den erfolgreichen großen Windows-Iconpfad ohne IPC-Fehler und hält die bestehenden Skalierungs- und Vulkan-LoRA-Prüfungen grün. Version 0.36.17 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.17 öffentlich als Latest verfügbar; Tag `v0.36.17` verweist auf Release-Commit `938d57a`. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, Paket-Hashes und die Update-Signatur stimmen.

# Release 0.36.16 veröffentlicht – UI-Skalierung, Akzenticon und Vulkan-LoRAs (2026-09-27)

Die Oberflächenskalierung wirkt jetzt auf den vollständigen Arbeitsbereich und hält bei 75 bis 150 Prozent die tatsächlich verfügbare Fensterfläche ein. Die eingestellte Akzentfarbe steuert zusätzlich den Kontrast des Logos und das Icon des laufenden Windows-Fensters beziehungsweise seiner Taskleistenschaltfläche. LoRAs erzwingen auf AMD-/Intel-Handhelds nicht länger ComfyUI: Der Vulkan-Pfad prüft und sperrt die ausgewählten Dateien, kopiert sie mit neutralen Namen in einen auftragseigenen Ordner, übergibt diesen an `stable-diffusion.cpp` und entfernt die Kopien nach Ende oder Abbruch des Workers.

18 gezielte Frontendtests, 29 Bildengine-/Queue-/Recoverytests, Rust-Compilercheck, Produktions- und optimierter Tauri-Build sowie eine reale native Releaseprüfung sind bestanden. Die native Prüfung misst bei 75 und 125 Prozent die vollständige Fensterfüllung, öffnet den Canvas, wählt eine als LoRA erkannte Bibliotheksdatei ausdrücklich mit Vulkan und bestätigt den Akzenticon-Aufruf ohne IPC- oder Frontendfehler. Version 0.36.16 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.16 öffentlich als Latest verfügbar; Tag `v0.36.16` verweist auf Release-Commit `a2c2ba9`. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, Paket-Hashes und die Update-Signatur stimmen. Ein echter LoRA-Generierungslauf auf ROG Ally/Xbox Ally bleibt als Zielgerätetest offen.

# Release 0.36.15 veröffentlicht – Vulkan-Engine für AMD-/Intel-Handhelds (2026-09-26)

Das Bildstudio besitzt jetzt eine gespeicherte Engine-Auswahl mit **Automatisch**, **Vulkan** und **ComfyUI**. Die automatische Route verwendet auf AMD-/Intel-Systemen ohne NVIDIA den bereits gebündelten, isolierten `stable-diffusion.cpp`-Worker und umgeht damit auf ROG Ally/Xbox Ally den für `gfx1103` ungeeigneten ComfyUI-/ROCm-7.2-Pfad. NVIDIA und LoRAs bleiben bei ComfyUI; Referenzbild/Inpainting verwendet Vulkan. Die native Geräteprüfung akzeptiert reale NVIDIA-, AMD- und Intel-Vulkan-Geräte, gemeinsame Grafikspeicher werden mit `--auto-fit on` statt einer unzuverlässigen dedizierten VRAM-Vorabgrenze behandelt. Alte Projekte und Aufträge ohne Engine-Feld laden als **Automatisch**.

28 gezielte Rust-Bildengine-Tests, Rust-Compilercheck, TypeScript-/Vite-Produktionsbuild, optimierter Tauri-Build, Paketbyteprüfung und Start-Smoketest sind bestanden. Ein echter DreamShaperXL-Turbo-Lauf auf der integrierten `AMD Radeon(TM) Graphics` des Entwicklungsrechners erzeugte mit Vulkan, Auto-Fit, Flash Attention, 512 × 512 und einem Denoising-Schritt in 42,85 Sekunden ein gültiges PNG. Version 0.36.15 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.15 öffentlich als Latest verfügbar; Tag `v0.36.15` verweist auf Release-Commit `2ca1e2b`. Alle fünf öffentlichen Asset-Digests, Größen, Paket-Hashes und die Update-Signatur stimmen. Der konkrete WAI-Illustrious-Lauf auf ROG Ally/Xbox Ally bleibt nach Installation des Builds als Zielgerätetest offen.

# Release 0.36.14 veröffentlicht – ROCm-/UMA-Samplingpfade abgesichert (2026-09-26)

GitHub-Issue #5 reproduziert den nativen Sampling-Absturz aus #4 unter 0.36.13. Der Bericht bestätigt vollständiges Laden des 6,94-GB-WAI-Illustrious-Checkpoints, der VAE und des SDXL-Textencoders; die Windows-Zugriffsverletzung folgt erst im Sampler. Das eng begrenzte AMD-Low-Memory-Profil für verwaltete Pakete auf Geräten mit höchstens 16 GB deaktiviert deshalb zusätzlich mmap für große Safetensors und setzt den von `comfy-kitchen` dokumentierten Schalter `COMFY_KITCHEN_DISABLE_HIP=1`. NVIDIA, externe ComfyUI-Instanzen und größere AMD-Systeme bleiben unverändert. Sechs gezielte ComfyUI-Tests, Produktions- und Tauri-Build, Installer, portables Archiv und signierte Update-Metadaten sind bestanden. Version 0.36.14 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.14 öffentlich als Latest verfügbar; Tag `v0.36.14` verweist auf Release-Commit `9ca7b72`. Alle fünf öffentlichen Asset-Digests, Größen, Paket-Hashes und die Update-Signatur stimmen.

Zielgerätetest GitHub-Issue #6: 0.36.14 aktiviert nachweislich `--disable-mmap` und `COMFY_KITCHEN_DISABLE_HIP=1`; ComfyUI meldet den HIP-Backend ausdrücklich als deaktiviert. WAI Illustrious lädt weiterhin vollständig, anschließend beendet dieselbe native Windows-Zugriffsverletzung den ersten Sampler-Aufruf. Der ROG Ally verwendet `gfx1103`, das AMDs Windows-Matrix für die im offiziellen ComfyUI-Paket enthaltene Kombination PyTorch 2.9/ROCm 7.2.1 nicht unterstützt. Weitere Startparameter werden nicht auf Verdacht ergänzt. Ein GPU-Fix benötigt ein offizielles ComfyUI-Paket auf einer für `gfx1103` freigegebenen ROCm-/PyTorch-/Treiberkombination; ROCm 10 führt `gfx1103`, ist aber noch nicht Bestandteil des offiziellen ComfyUI-AMD-Pakets.

# Release 0.36.13 veröffentlicht – Benachrichtigungszentrum und ROG-Ally-Diagnose (2026-09-26)

Neben dem Downloadsymbol bündelt ein neues Benachrichtigungszentrum Projekt-, Bildarbeitsstand- und Auftragswiederherstellungen sowie Verbindungs- und Bedienfehler. Wiederherstellungen lassen sich direkt aus der Liste starten; die großen Wiederherstellungsbanner und die schwebende allgemeine Fehlermeldung verdecken den Arbeitsbereich nicht mehr. GitHub-Issue #4 bestätigt, dass das AMD-Low-Memory-Profil aus 0.36.12 korrekt aktiv ist und WAI Illustrious vollständig lädt. Die verbleibende Windows-Zugriffsverletzung tritt erst im nativen ROCm-Samplingpfad auf `gfx1103` auf und bleibt als Zielgeräte-/Runtime-Einschränkung offen. Sieben gezielte Frontendtests, Produktions- und Tauri-Build, Installer, portables Archiv und signierte Update-Metadaten sind bestanden. Version 0.36.13 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.13 öffentlich als Latest verfügbar; Tag `v0.36.13` verweist auf Release-Commit `644bda5`. Alle fünf öffentlichen Asset-Digests, Größen, Paket-Hashes und die Update-Signatur stimmen.

# Release 0.36.12 veröffentlicht – SDXL-Textencoder auf AMD-APUs (2026-09-26)

GitHub-Issue #3 lokalisiert den verbliebenen nativen Absturz als Windows-Zugriffsverletzung in `torch.nn.functional.embedding`, nachdem DynamicVRAM das Hauptmodell teilweise ausgelagert und den SDXL-Textencoder auf der AMD-GPU geladen hatte. Für erkannte AMD-Installationen auf Geräten mit höchstens 16 GB Gesamtspeicher deaktiviert Local Studio nun DynamicVRAM und aktiviert Low-VRAM; dadurch wird der Textencoder auf der CPU ausgeführt. Größere AMD-Systeme und NVIDIA bleiben unverändert. Sechs gezielte ComfyUI-Tests, Frontend-Produktionsbuild, optimierter Rust-/Tauri-Build, Installer, portables Archiv und signierte Update-Metadaten sind bestanden. Version 0.36.12 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.12 öffentlich als Latest verfügbar; Tag `v0.36.12` verweist auf Release-Commit `efb387a`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen. Der echte ROG-Ally-Lauf bleibt offen.

# Release 0.36.11 veröffentlicht – stabilerer AMD-APU-Speichermodus (2026-09-26)

GitHub-Issue #2 bestätigt die korrekte Checkpoint-Einbindung und zeigt den nativen Absturz beim Laden von WAI Illustrious und der VAE. ComfyUI behandelte den gemeinsamen Speicher des ROG Ally als 8,6 GB VRAM, aktivierte asynchrones Weight-Offloading und reservierte 4,8 GB gepinnten Hostspeicher bei insgesamt nur 12 GB RAM. Der verwaltete AMD-Start deaktiviert nun gepinnten Speicher und asynchrones Offloading; NVIDIA bleibt unverändert. Crashberichte sichern zusätzlich gezielt den Bereich um native Fatal-, Zugriffs- und Speicherfehler. Drei Bugreport- und sechs ComfyUI-Tests, Frontend-Produktionsbuild, optimierter Rust-/Tauri-Build, Installer, portables Archiv und signierte Update-Metadaten sind bestanden. Version 0.36.11 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.11 öffentlich als Latest verfügbar; Tag `v0.36.11` verweist auf Release-Commit `47ef90f`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen. Der echte Generierungslauf bleibt auf dem Zielgerät offen.

# Release 0.36.10 veröffentlicht – ComfyUI-Abstürze und Bugreports (2026-09-26)

GitHub-Issue #1 belegt einen nativen Absturz des eingebetteten Python-/ComfyUI-Prozesses auf dem ROG Ally. Die bisherige Polling-Schleife behandelte fehlgeschlagene History-Abfragen wie einen noch nicht fertigen Auftrag und konnte deshalb bis zu 15 Minuten scheinbar weiterlaufen. Prozessabstürze beenden den Auftrag nun sofort; wiederholter API-Ausfall beendet ihn ebenfalls eindeutig. Bugreports bewahren Anfang und Ende des ComfyUI-Logs und zählen Bildaufträge nach Status. Drei gezielte Bugreport-Tests, sechs ComfyUI-Tests, Frontend-Produktionsbuild, optimierter Rust-/Tauri-Build, Installer, portables Archiv und signierte Update-Metadaten sind bestanden. Version 0.36.10 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.10 öffentlich als Latest verfügbar; Tag `v0.36.10` verweist auf Release-Commit `73b0d96`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen. Die konkrete native Absturzursache bleibt mit einem neuen Bericht auf dem Zielgerät zu ermitteln.

# Release 0.36.9 veröffentlicht – direkter ComfyUI-Checkpointpfad (2026-09-26)

Die verwaltete ComfyUI-Engine erhält den Local-Studio-Modellordner nun direkt als absoluten Checkpoint-Suchpfad. Die vorherige Kombination aus `base_path` und `checkpoints: '.'` entfällt. Dadurch kann ComfyUI auch Checkpoints in verschachtelten `hf-…`-Downloadordnern zuverlässig erfassen, ohne Modellgewichte zu kopieren. Der gezielte Rust-Test für Pfaderzeugung, Verschachtelung und Sonderzeichen, Frontend-Produktionsbuild, optimierter Rust-/Tauri-Build, Installer, portables Archiv und signierte Update-Metadaten sind bestanden. Version 0.36.9 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.9 öffentlich als Latest verfügbar; Tag `v0.36.9` verweist auf Release-Commit `e8187e0`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen. Ein echter Generierungslauf auf dem ROG Ally bleibt als Zielgerätetest offen.

# Release 0.36.8 veröffentlicht – ComfyUI-Instanz und Modellreichweite eindeutig (2026-09-26)

Die neue Meldung entstand noch vor dem Workflow: `probe()` stufte den Local-Studio-Checkpoint nur dann als ComfyUI-Modell ein, wenn der laufende Prozess im aktuellen App-Lauf verwaltet wurde. Bei einer bereits auf Port 8188 antwortenden fremden oder überlebenden Instanz fiel die Prüfung auf den nativen NVIDIA-Adapter zurück.

Die Bereitschaft wird nun über ComfyUIs tatsächliche `CheckpointLoaderSimple`-Liste geprüft. Pfade außerhalb der beiden freigegebenen Modellwurzeln bleiben ausgeschlossen. Eine extern laufende Instanz wird in Status, Fehlermeldung und Einstellungen klar gekennzeichnet; Local Studio startet seine verwaltete Engine erst, nachdem der fremde Prozess beendet wurde. Sechs gezielte ComfyUI-Tests, Frontend-Produktionsbuild, optimierter Rust-/Tauri-Build, Installer, portables Archiv und signierte Update-Metadaten sind bestanden. Version 0.36.8 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.8 öffentlich als Latest verfügbar; Tag `v0.36.8` verweist auf Release-Commit `72e3f5c`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen.

# Release 0.36.7 veröffentlicht – ComfyUI-Workflowwerte aus der laufenden API (2026-09-26)

Die erreichte ComfyUI-API lehnte den Workflow vor der Ausführung ab. Der wahrscheinlich konkrete Auslöser bei einem verschachtelt heruntergeladenen WAI-Checkpoint ist die strikte `CheckpointLoaderSimple`-Auswahlliste: Local Studio erzeugte plattformneutral `unterordner/modell.safetensors`, während ComfyUI unter Windows den Wert `unterordner\modell.safetensors` führt.

Local Studio liest nun vor jedem Workflow die exakten zulässigen Checkpoint-, LoRA-, Sampler- und Scheduler-Werte aus den lokalen `object_info`-Endpunkten, vergleicht Pfadtrenner normalisiert und sendet den originalen ComfyUI-Wert. Unbekannte Checkpoints erhalten eine eigene Meldung. Andere begrenzte Ablehnungsantworten landen lokal in Auftragsdetails und ComfyUI-Protokoll. Sechs gezielte ComfyUI-Tests, Frontend-Produktionsbuild, optimierter Rust-/Tauri-Build, Installer, portables Archiv und signierte Update-Metadaten sind bestanden. Version 0.36.7 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.7 öffentlich als Latest verfügbar; Tag `v0.36.7` verweist auf Release-Commit `735b11e`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen.

# Release 0.36.6 veröffentlicht – alte Auftragsfehler vom aktuellen Formular getrennt (2026-09-26)

Die sofort sichtbare RAM-Meldung ohne Modellauswahl war keine neue Ressourcenprüfung. Das Bildstudio wählte beim Öffnen automatisch den neuesten gespeicherten Auftrag aus; dessen alter `resource_memory`-Fehler erschien dadurch im aktuellen Canvasbereich.

Ohne bewusste Auswahl zeigt das Studio nun einen leeren Canvas. Nur laufende oder wartende Aufträge werden automatisch eingeblendet. Historische Aufträge bleiben im Verlauf auswählbar, und ihre Fehler werden ausdrücklich als Meldung dieses gespeicherten Auftrags gekennzeichnet. Frontend-Produktionsbuild, optimierter Rust-/Tauri-Build, Installer, portables Archiv und signierte Update-Metadaten sind bestanden. Version 0.36.6 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.6 öffentlich als Latest verfügbar; Tag `v0.36.6` verweist auf Release-Commit `c16f114`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen.

# Release 0.36.5 veröffentlicht – verbleibende ComfyUI-RAM-Sperre entfernt (2026-09-26)

Die in 0.36.4 reduzierte Vorabreserve blieb auf dem ROG Ally zu streng: Bei weniger als ungefähr 1 GiB unmittelbar freiem Windows-RAM wurde der Auftrag weiterhin vor ComfyUI abgewiesen. Das kann bei gemeinsamem CPU-/GPU-Speicher auftreten, obwohl ComfyUI/ROCm noch auslagern kann.

Verwaltete ComfyUI-Aufträge umgehen jetzt ausschließlich die physische RAM-Zulassungsgrenze des gemeinsamen Planers. FIFO-Reihenfolge, maximale Parallelität und GPU-Exklusivität bleiben aktiv. Andere Laufzeiten und der native Bildadapter behalten ihre RAM-Prüfungen. Die direkt betroffenen Bild-Engine- und Ressourcenplaner-Tests, Frontend-Produktionsbuild, optimierter Rust-/Tauri-Build, Installer, portables Archiv und signierte Update-Metadaten sind bestanden. Version 0.36.5 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.5 öffentlich als Latest verfügbar; Tag `v0.36.5` verweist auf Release-Commit `359b678`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen.

# Release 0.36.4 veröffentlicht – RAM-Vorprüfung für ComfyUI korrigiert (2026-09-26)

Die gemeinsame Ressourcenplanung hat bisher für jeden Bildauftrag die vollständige Checkpoint-Dateigröße plus 1 GiB als freien System-RAM verlangt. Zusammen mit der allgemeinen 512-MiB-Sicherheitsreserve wurden WAI Illustrious und ähnlich große Checkpoints auf dem ROG Ally deshalb bereits vor dem ComfyUI-Start abgewiesen.

Für ComfyUI reserviert Local Studio nun 512 MiB Arbeits-RAM und behält die vorhandene allgemeine Reserve sowie die serielle GPU-Sperre bei. ComfyUI/ROCm verwaltet den tatsächlichen gemeinsamen CPU-/GPU-Speicher und kann bei einer real zu großen Konfiguration eine konkrete Laufzeitmeldung liefern. Der native Adapter bleibt unverändert streng. Die direkt betroffenen Bild-Engine- und Ressourcenplaner-Tests, der Frontend-Produktionsbuild, der optimierte Rust-/Tauri-Build, Installer, portables Archiv und die signierten Update-Metadaten sind bestanden. Version 0.36.4 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.4 öffentlich als Latest verfügbar; Tag `v0.36.4` verweist auf Release-Commit `3ad6545`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen.

# Release 0.36.3 veröffentlicht – Local-Studio-Modelle in ComfyUI (2026-09-26)

Die falsche NVIDIA-Sperre bei einem heruntergeladenen WAI-Illustrious-Checkpoint entstand durch einen Laufzeitwechsel: Das Modell lag im Local-Studio-Modellordner, während ComfyUI ausschließlich seinen eigenen Checkpointordner kannte. Die Prüfung fiel deshalb auf den nativen `stable-diffusion.cpp`-Vulkan-Adapter zurück, dessen aktueller Pfad NVIDIA voraussetzt.

Beim verwalteten Start erzeugt Local Studio nun eine begrenzte `comfy-extra-model-paths.yaml` und übergibt sie mit ComfyUIs offiziellem `--extra-model-paths-config`. Sie gibt ausschließlich den eingestellten Local-Studio-Modellordner als zusätzlichen Checkpointpfad frei. Die Gewichte bleiben an ihrem Ort; verschachtelte Downloadnamen werden relativ an `CheckpointLoaderSimple` übergeben. Fünf gezielte ComfyUI-Tests, Frontend-Produktionsbuild und optimierter Rust-/Tauri-Release-Build sind bestanden. Version 0.36.3 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.3 öffentlich als Latest verfügbar; Tag `v0.36.3` verweist auf Release-Commit `fbf89b8`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen.

# Release 0.36.2 veröffentlicht – automatische Modellübernahme nach Download (2026-09-26)

Der bislang fehlende Übergang zwischen Downloadverwaltung und Modellbibliothek ist geschlossen. Sobald alle Dateien vollständig übertragen, gehasht und atomar veröffentlicht wurden, untersucht die Bibliothek ausschließlich die ausgewählten lokalen Dateien und trägt erkannte Modelle direkt ein. Die Modellansicht und die Studio-Kataloge lesen denselben SQLite-Bestand. Bereits abgeschlossene Downloads werden beim Start nachgetragen; nicht erkannte Begleitdateien bleiben gespeichert, erzeugen aber keinen falschen Modelleintrag.

Sechs gezielte Download-Integrationstests, TypeScript-/Vite-Produktionsbuild und optimierter Rust-/Tauri-Release-Build sind bestanden. Version 0.36.2 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.2 öffentlich als Latest verfügbar; Tag `v0.36.2` verweist auf Release-Commit `64c3fbc`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen.

# Release 0.36.1 veröffentlicht – Downloadfortschritt in der Titelleiste (2026-09-26)

Unter dem kompakten Download-Symbol zeigt eine schmale Leiste den gemeinsamen Fortschritt aller laufenden Downloads in der eingestellten Akzentfarbe. Bekannte Downloadgrößen werden nach übertragenen Bytes gewichtet zusammengefasst. Sobald ein laufender Schritt noch keine Gesamtgröße meldet, wechselt die Leiste in einen laufenden unbestimmten Zustand. Die Statusabfrage läuft dafür auch bei geschlossenem Downloadfenster in einem reduzierten Intervall weiter.

Sechs gezielte Komponententests, TypeScript-/Vite-Produktionsbuild und optimierter Rust-/Tauri-Release-Build sind bestanden. Version 0.36.1 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.1 öffentlich als Latest verfügbar; Tag `v0.36.1` verweist auf Release-Commit `d27a227`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen.

# Release 0.36.0 veröffentlicht – lokaler Diagnosebericht und GitHub-Fehlermeldung (2026-09-26)

Unter **Hilfe → Fehler melden …** steht ein neuer echter Diagnoseablauf bereit. Er sammelt App-Version und Installationsmodus, sämtliche nicht geheimen Local-Studio-Einstellungen, Windows-/CPU-/RAM-/GPU-/Treiber-/Laufwerksinformationen, aggregierte Auftragszustände, ComfyUI- und Update-Status sowie begrenzte lokale Start- und App-Protokolle. Vor dem Speichern ist der vollständige Bericht sichtbar.

Der Bericht wird als Markdown-Datei in einem lokalen `bug-reports`-Ordner gespeichert. Persönliche Pfadbestandteile werden ersetzt; Tokens, Cookies, Passwörter, Prompts, Medien, Projektinhalte, Modellgewichte und Datenbankinhalte werden nicht aufgenommen. Ein vorausgefülltes Issue für `ScopeBotlul/Local-Studio` öffnet sich im Standardbrowser. GitHub verlangt dort die Anmeldung und den abschließenden Klick auf **Submit new issue**; ohne einen separaten Empfangsdienst oder eine registrierte GitHub-OAuth-App darf die Anwendung kein Entwickler-Token enthalten und kann das Issue nicht selbst absenden. Frontend-Build, zwei gezielte Rusttests, Rust-/Tauri-Compilercheck, optimierte EXE, Installer, portables Archiv und signierte Update-Metadaten sind geprüft. Version 0.36.0 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.0 öffentlich als Latest verfügbar; Tag `v0.36.0` verweist auf Release-Commit `e7dd703`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen.

# Release 0.35.5 veröffentlicht – AMD-Startmodus für den ROG Ally (2026-09-26)

Das echte Startprotokoll von einem ROG Ally belegt einen nativen Zugriffsfehler in `amdhip64_7.dll`, ausgelöst durch ComfyUIs AOTriton-Kompatibilitätstest in `model_management.py`. Hardware und ROCm werden davor korrekt als `gfx1103`, ROCm 7.2 und PyTorch 2.9.1 erkannt.

Local Studio erkennt das offizielle AMD-Portable-Paket an dessen `run_amd_gpu.bat` und startet es automatisch mit `--use-split-cross-attention`. ComfyUI überspringt damit den abstürzenden AOTriton-Test und verwendet einen kompatiblen Attention-Pfad. NVIDIA-, Intel- und CPU-Pakete bleiben unverändert. Das lokale Startprotokoll kennzeichnet den aktiven AMD-Kompatibilitätsmodus. Der gezielte ComfyUI-Test, Frontend-Produktionsbuild, Rust-Release-Build, Installer, portables Archiv und signierte Update-Metadaten sind geprüft. Version 0.35.5 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.35.5 öffentlich als Latest verfügbar; Tag `v0.35.5` verweist auf Release-Commit `f4b9fb8`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen.

# Release 0.35.4 veröffentlicht – portabler ComfyUI-Start und Diagnose (2026-09-26)

Local Studio startete die portable ComfyUI-Engine ohne das vom offiziellen NVIDIA-, AMD- und CPU-Startskript verwendete Argument `--windows-standalone-build`. Der Prozess verwendet jetzt den offiziellen Aufruf mit `python.exe -s`, behält die lokalen API-/Sicherheitsargumente bei und bleibt ohne Konsolenfenster.

Standardausgabe und Fehlerausgabe werden nicht länger verworfen, sondern ausschließlich lokal in `comfy-runtime.log` geschrieben. Ein vor Erreichen der Loopback-API beendeter Prozess wird sofort als Startfehler erkannt. In den ComfyUI-Einstellungen lässt sich das letzte Startprotokoll aufklappen; damit werden insbesondere ROCm-, Treiber- und fehlende Laufzeitfehler auf dem ROG Ally sichtbar. Frontend-Build, 12 direkt betroffene Frontendtests, Rust-/Tauri-Compilercheck, optimierte EXE, Installer, portables Archiv und signierte Update-Metadaten sind geprüft. Version 0.35.4 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.35.4 öffentlich als Latest verfügbar; Tag `v0.35.4` verweist auf Release-Commit `259c6d1`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen.

# Release 0.35.3 veröffentlicht – unsichtbare ComfyUI-Archivprozesse (2026-09-26)

Die ComfyUI-Installation startete `System32\tar.exe` für Dateilistenprüfung und Extraktion ohne Windows-Erstellungsflag. Dadurch erschien auf dem ROG Ally während der langen Archivverarbeitung ein scheinbar untätiges Konsolenfenster. Beide Prozesse verwenden jetzt denselben `CREATE_NO_WINDOW`-Pfad wie die übrigen lokalen Hilfsprozesse. Phase und Fortschrittszustand bleiben im Einrichtungsdialog sichtbar. Version 0.35.3 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.35.3 öffentlich als Latest verfügbar; Tag `v0.35.3` verweist auf Release-Commit `188c9f0`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen.

# Release 0.35.2 veröffentlicht – offizielles AMD-Archiv vollständig geprüft (2026-09-26)

Die erneute ROG-Ally-Meldung wurde mit dem vollständigen offiziellen AMD-Paket `ComfyUI_windows_portable_amd.7z` aus Release v0.37.0 reproduziert. Downloadgröße und SHA-256 `563da2462a866f8fdf8ccd091a8c0e185e785394408735f8e99647593a67dd79` stimmen mit der offiziellen GitHub-API überein. Der konkrete Auslöser sind 3.666 AOTriton-/ROCm-Kerneldateien mit einem einzelnen `*` im 7z-Dateinamen. Windows `tar.exe` extrahiert dieses Zeichen deterministisch als `＊`.

Die Vorprüfung erlaubt diese Besonderheit ausschließlich für `.aks2`-Dateien unter dem offiziellen `python_embeded/Lib/site-packages/torch/lib/aotriton.images`-Pfad, mit genau einem Sternchen und ansonsten gültigem Windows-Namen. Wildcards in Custom Nodes oder anderen Archivbereichen sowie mehrere Sternchen bleiben gesperrt. Alle 69.154 Einträge des echten AMD-Archivs bestehen die korrigierte Prüfung; der vollständig entpackte Baum enthält 69.154 Elemente, keine Reparse Points und die erwartete portable ComfyUI-Struktur. Version 0.35.2 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.35.2 öffentlich als Latest verfügbar; Tag `v0.35.2` verweist auf Release-Commit `b4b5bed`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen.

# Release 0.35.1 veröffentlicht – ComfyUI-Archivprüfung korrigiert (2026-09-26)

Die Installation des offiziellen portablen ComfyUI-Pakets wurde fälschlich mit `comfy_archive` abgewiesen. Ursache war die Wiederverwendung der 220-Zeichen-Grenze für komplette Modelldownloadpfade. Das offizielle Paket enthält sichere verschachtelte Python-/PyTorch-Pfade, die einschließlich des Archivwurzelordners länger sind.

Die Archivprüfung begrenzt den Gesamtpfad jetzt separat und prüft jeden Windows-Pfadbestandteil einzeln. Absolute Pfade, Laufwerkspräfixe, `..`, ungültige Zeichen, leere Bestandteile und reservierte Gerätenamen bleiben gesperrt. Die vorhandene Installation bestätigt den realen Auslöser; der gezielte Rusttest deckt lange sichere Pfade, eine nicht als UTF-8 ausgegebene Windows-Listung und die Sicherheitsgrenzen ab. Version 0.35.1 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.35.1 öffentlich als Latest verfügbar; Tag `v0.35.1` verweist auf Release-Commit `0638db8`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen.

# Release 0.35.0 veröffentlicht (2026-09-26)

Das Update-Center kann den offiziellen stabilen Core-Updater einer portablen ComfyUI-Installation jetzt direkt nach einem bewussten Klick ausführen. Eine von Local Studio gestartete Engine wird vorher beendet und danach wieder gestartet. Währenddessen zeigt der Dialog den laufenden Zustand und das lokale Updater-Protokoll; parallele Bildaufträge und extern gestartete Instanzen werden abgewiesen.

Der Updater läuft mit der eingebetteten Python-Laufzeit und dem zur Installation gehörenden offiziellen `update.py`. Der Prozess ist an den Lebenszyklus von Local Studio gebunden und auf 30 Minuten begrenzt. Erforderliche ComfyUI-Core-Abhängigkeiten können durch den offiziellen Updater angepasst werden. Custom Nodes werden nicht aktualisiert. Die automatische Startprüfung installiert weiterhin nichts ohne Nutzeraktion.

Gezielte Quellprüfungen für Frontend, Update-Dialog, Rust/Tauri und ComfyUI sind bestanden. Optimierte EXE, Inno-Installer, portables Archiv, Prüfsummen und signierte Update-Metadaten wurden erstellt und lokal vollständig geprüft. Version 0.35.0 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.35.0 öffentlich als Latest verfügbar; Tag `v0.35.0` verweist auf Release-Commit `1964498`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen, und Signatur, Größen, Hashes sowie alle fünf Asset-Digests stimmen. Ein reales Update der persönlichen ComfyUI-Installation und eine anschließende Inferenz wurden nicht ausgeführt.

# Release 0.34.0 veröffentlicht (2026-09-26)

Das Update-Center zeigt Local Studio und ComfyUI jetzt in getrennten Spalten. Die vorhandene Einstellung für die automatische Startprüfung gilt für beide: Sie prüft die signierten Local-Studio-Metadaten und das offizielle ComfyUI-GitHub-Release und öffnet das Center, wenn mindestens eine neue Version vorliegt. Eine Installation startet nie allein durch die Suche.

Die installierte ComfyUI-Version wird als Datenwert aus der lokalen Versionsdatei oder der laufenden Loopback-API gelesen. Bei einem verfügbaren Update öffnet eine bewusste Nutzeraktion den offiziellen Updater-Ordner der portablen Installation. Local Studio führt keine Custom-Node-Updates oder zusätzliche Abhängigkeitsinstallationen aus.

Windows-EXE, Inno-Installer, portables Archiv, Prüfsummen und signierte Update-Metadaten sind unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.34.0 öffentlich als Latest verfügbar. Tag `v0.34.0` verweist auf Release-Commit `754fd37`. Installer und portables Archiv wurden vollständig zurückgeladen; Signatur, Größen, Hashes und alle fünf GitHub-Asset-Digests stimmen.

# Release 0.33.1 veröffentlicht (2026-09-26)

Der ComfyUI-Installationsbutton dient während des laufenden Vorgangs jetzt selbst als Fortschrittsanzeige. Er zeigt die Ermittlung des offiziellen Releases, den echten prozentualen Bytefortschritt, die Prüfsummenprüfung und das Entpacken an. Der Status wird auch während des lang laufenden Desktop-Befehls regelmäßig aktualisiert. Nach erfolgreicher Installation übernimmt Local Studio den Pfad automatisch und startet die eingerichtete Engine wie bereits in 0.33.0 implementiert.

Windows-EXE, Inno-Installer, portables Archiv, Prüfsummen und signierte Update-Metadaten für 0.33.1 sind unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.33.1 öffentlich als Latest verfügbar. Tag `v0.33.1` verweist auf Release-Commit `8af7bc4`. Installer und portables Archiv wurden vollständig zurückgeladen; Signatur, Größen, Hashes und alle fünf GitHub-Asset-Digests stimmen.

# Release 0.33.0 veröffentlicht (2026-09-26)

Version 0.33.0 integriert die Installation von ComfyUI Portable in den Einrichtungsdialog. Local Studio bietet die offiziellen Pakete für NVIDIA, NVIDIA CUDA 12.6, AMD und Intel an, zeigt Download und Installation im vorhandenen Download-Menü und speichert den eingerichteten Engine-Pfad automatisch. Mit **Nach Installation suchen** kann eine bestehende portable Installation in typischen lokalen Ordnern gefunden werden; die manuelle Auswahl bleibt verfügbar.

Der Download wird ausschließlich aus dem offiziellen ComfyUI-GitHub-Release auf erwarteten GitHub-Auslieferungsservern angenommen. Größe und SHA-256-Digest stammen aus der Release-API; Hash, Archivpfade, Reparse Points und die erwartete Portable-Struktur werden vor der Übernahme geprüft. Custom Nodes und zusätzliche Modellabhängigkeiten werden nicht automatisch installiert.

Windows-EXE, Installer, portables Archiv, Prüfsummen und signierte Update-Metadaten sind unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.33.0 öffentlich als Latest verfügbar. Tag `v0.33.0` verweist auf Release-Commit `d4f2421`. Installer und portables Archiv wurden vollständig von GitHub zurückgeladen; Update-Signatur, Größen, lokale Hashes und alle fünf GitHub-Asset-Digests stimmen. Ein vollständiger ComfyUI-Download mit anschließender Inferenz bleibt als End-to-End-Prüfung offen.

# Release 0.32.0 veröffentlicht (2026-09-26)

Version 0.32.0 entfernt auf ausdrücklichen Nutzerwunsch die lokale 18+-Sperre vollständig aus Oberfläche und öffentlicher Desktop-IPC. Altersabfrage, PIN/Passwort, Neustartsperre, gesperrte Platzhalter und Backend-Abbrüche sind entfernt. Alte Kennzeichnungsfelder bleiben ausschließlich zur Formatkompatibilität lesbar und haben keine Sperrwirkung. 18+-Angaben von Hugging Face und Civitai bleiben als reine Metadaten beziehungsweise Suchfilter sichtbar.

Die bereits vorhandene automatische Startprüfung ist zusätzlich abgesichert: Wenn **Beim Start automatisch nach Updates suchen** aktiv ist und der signierte Kanal eine neuere Version meldet, öffnet sich der Update-Dialog automatisch. Er bietet **Abbrechen** und in installierten Ausgaben **Update installieren**; andere modale Dialoge werden abgewartet. Portable Ausgaben bleiben beim manuellen ZIP-Update.

Windows-EXE, Installer, portables Archiv, Prüfsummen und signierte Update-Metadaten für 0.32.0 sind erstellt und unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.32.0 öffentlich als Latest verfügbar. Tag `v0.32.0` verweist auf Release-Commit `a88c198`. Die fünf öffentlichen Assets wurden vollständig von GitHub zurückgeladen; Update-Signatur, Größen, lokale Hashes und GitHub-Digests stimmen. Die gezielten und direkt betroffenen Prüfungen stehen in TEST_MATRIX.md.

# Release 0.31.0 veröffentlicht (2026-09-26)

Version 0.31.0 integriert die Civitai-Modellsuche in die Modellbibliothek. Suche, Filter, Versionen, Dateigrößen, SHA-256- und Scanstatus sind sichtbar; geeignete öffentliche Safetensors-Dateien können über die vorhandene Warteschlange in passende ComfyUI- oder lokale Modellordner geladen werden. Die bislang fehlenden Tauri-Berechtigungen für ComfyUI, GIF-Studio, Civitai und Danbooru sind für das lokale Hauptfenster ergänzt.

Der optimierte Windows-Build, Installer und das portable Archiv sind erstellt und unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.31.0 öffentlich als Latest verfügbar. 55 Frontendtests, sechs Civitai-Rusttests, zehn Downloadtests, Compilercheck und ein nativer Lauf der exakten Release-EXE sind bestanden. Die native Prüfung hat eine echte öffentliche Civitai-Suche samt Modelldetail sowie den zuvor blockierten ComfyUI-Statusbefehl ausgeführt. Paketbytes und alle vier Runtime-Manifeste stimmen. Die fünf öffentlichen Assets wurden vollständig geprüft; Signatur, Größen, lokale Hashes und GitHub-Digests stimmen. Release-Tag `v0.31.0` verweist auf Commit `852a791`.

# Release 0.30.0 veröffentlicht (2026-09-26)

Version 0.30.0 enthält die neue kompakte Hauptnavigation und die kontextbezogene Create-Leiste für Bildgenerierung, Bildeditor, Videoschnitt und GIF-Studio. Die finale Windows-EXE, der Installer, die portable ZIP, Prüfsummen und signierten Update-Metadaten sind unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.30.0 öffentlich als neuester Release verfügbar. Tag und Release verweisen auf Commit `94a7a97`.

Gezielte Abnahme: 54/54 Frontendtests bestanden. Die exakte paketierte EXE bestand 16/16 native Prüfungen in einem isolierten Profil, einschließlich direktem Create-Navigationstest und Tastaturwechsel; keine unbehandelten Frontendfehler. Paket und vier Runtime-Verzeichnisse wurden bytegenau geprüft. Die fünf öffentlichen Assets wurden vollständig von GitHub zurückgeladen; Signatur, Größen, lokale Hashes und GitHub-Digests stimmen. Unveränderte Rust-, KI-, Netzwerk- und Installer-Lebenszyklustests wurden nicht allein wegen der Navigationsänderung wiederholt.

# Release 0.29.0 veröffentlicht (2026-09-26)

Version 0.29.0 ist als finale Windows-EXE, Installer und portable ZIP gebaut und unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.29.0 öffentlich als neuester Release verfügbar. Der Tag verweist auf Release-Commit `2e3b38a`. Der isolierte native Lauf der exakten Release-EXE bestand 15/15 Prüfungen; Paketinhalt, Runtime-Hashes, Installeridentität und Prüfsummen sind bestätigt. Die Update-Metadaten sind mit dem vorhandenen Ed25519-Schlüssel signiert. Installer, portables Archiv, Prüfsummen, `update.json` und `update.sig` wurden vollständig von GitHub zurückgeladen und stimmen mit den lokalen Paketen überein.

Automatisierte Abnahme: 54/54 Frontendtests sowie 178 Rusttests bestanden, 0 fehlgeschlagen; ein Windows-Symlinktest blieb wegen fehlender Developer-Mode-Berechtigung planmäßig ignoriert. Der native Test verwendete ein isoliertes portables Profil und keine persönlichen Daten. Echte ComfyUI-Inferenz mit beliebigen Nutzergewichten sowie Live-Civitai-/Danbooru-Netzantworten bleiben wie in den Release-Hinweisen offengelegt.

# TODO-Arbeitspaket nach 0.28.0 (2026-09-26)

Der Arbeitsstand aus `TODO` ist als zusammenhängender Quellstand umgesetzt und in Version 0.29.0 paketiert.

- Modelle lassen sich nach einer zweiten Warnung dauerhaft vom Datenträger löschen. Pfad, Dateiidentität und unveränderte Metadaten werden unmittelbar vor dem Löschen erneut geprüft; Verknüpfungen und geänderte oder laufend verwendete Dateien werden abgelehnt.
- Die Navigation kann dauerhaft auf Symbole reduziert werden. Das Bildstudio enthält rechts eine echte Galerie; ihr aktueller Ordner ist zugleich das Speicherziel. Modellnamen im Auswahlfeld werden ohne `.safetensors` gezeigt.
- Neue Bildaufträge verwenden standardmäßig einen kryptografisch zufällig gewählten Seed. Ein absichtlich fester Seed bleibt möglich. Bereits vollständig geschriebene, gültige PNGs werden nach einem späten Worker-/Speicherfehler als Ergebnis erhalten.
- Portable ComfyUI-Installationen werden erkannt und können in den Einstellungen ausgewählt, lokal gestartet und beendet werden. Beim ersten Start ohne Installation erscheint ein Einrichtungsdialog mit dem offiziellen Download. Der enthaltene Updateordner kann geöffnet werden; Local Studio führt weder Updater noch Modellcode oder Custom-Node-Installer automatisch aus. Der reale ComfyUI-Pfad unterstützt SDXL-Checkpoint, Prompt, Negativ-Prompt und bis zu acht LoRAs. Die API wird ausschließlich über `127.0.0.1:8188` angesprochen und anhand von `/system_stats` geprüft.
- LoRAs werden im Studio aus der lokalen Bibliothek oder per Dateiauswahl ergänzt, gewichtet, vor Queue/Resume erneut gebunden und gehasht. ComfyUI akzeptiert nur LoRAs unter dessen eigenem `models/loras`-Ordner. Lose UNet-/CLIP-/VAE-Komponenten bleiben sichtbar, werden aber noch nicht zu einer vermeintlich universellen Pipeline verbunden; dafür braucht jede Modellfamilie einen expliziten Workflow.
- Die Modellansicht zeigt laufend im RAM/VRAM verwendete Bild-, Sprach- und Chatmodelle. Der Assistent hat einen lokalen Programmiermodus ohne Studio-Werkzeuge und ohne automatische Codeausführung.
- Das GIF-Studio erzeugt echte lokale GIF-Dateien aus 1–200 Bildern und speichert sie im aktuellen Galerieordner. Unterschiedliche Framegrößen werden an den ersten Frame angepasst. Dafür ist kein KI-Modell nötig.
- Prompt und Negativ-Prompt haben eine gemeinsame Strg+F-Suche mit Trefferwahl und Markierung im jeweiligen Textfeld.
- Civitai ist als eingeschränkter interner Kind-WebView eingebunden. Auf einer Bildseite können Prompt, Negativ-Prompt, Referenzbild sowie gemeldete Modelle/LoRAs übernommen beziehungsweise über die offizielle Downloadadresse geöffnet werden. Eine zusätzliche jugendfreie LoRA-Suche unterstützt Suchtext und optionale Basisfamilie, etwa Wai-Anima plus SDXL. Downloads werden nicht ungefragt installiert oder als kompatibel behauptet.
- Der Tag-Importer besitzt einen internen Danbooru-Browser. Nur exakte Postseiten aktivieren die Übernahme; Kategorien, Fragezeichen, Mengenangaben und Unterstriche werden entfernt und die Tags in Character, Body, Position, Camera und Miscellaneous gruppiert. Für Rule34 und andere Seiten steht der lokale Einfügeweg bereit. Die neue Einstellung entfernt bekannte Zensur-Tags.

Grenzen: Ein echter ComfyUI-Lauf mit Nutzercheckpoint/LoRAs, öffentliche Civitai-/Danbooru-Netzantworten und die native Positionierung der neuen Kind-WebViews sind noch nicht Ende-zu-Ende geprüft. Civitai-Modelldownloads öffnen die geprüfte offizielle Adresse und werden anschließend über die bestehende lokale Modellsuche aufgenommen; ein direkter Download mit fremden Cookies/Token wurde bewusst nicht behauptet. Separate FLUX/Wan/SDXL-Komponenten brauchen weiterhin familienbezogene Workflowprofile. Die allgemeinen Civitai- und Danbooru-Ansichten teilen sich einen gehärteten Kind-WebView und sollten nicht gleichzeitig geöffnet werden.

# Version 0.28.0 veröffentlicht (2026-09-19)

Nach ausdrücklicher Nutzerbestätigung Quellstand f1e850a66d1a5ba110f25e3329a0760167be6840 nach main gepusht und Release v0.28.0 öffentlich als Latest freigegeben. Der Tag verweist auf diesen Quellstand. Installer, Portable, Prüfsummen und signierte Update-Metadaten sind verfügbar: https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.28.0. Die App kann damit 0.28.0 über den bestehenden Updatekanal finden. Die frühere Freigabeblockade ist erledigt; Prüflücken bei großer Bildgenerierung bleiben wie in den Release-Hinweisen offengelegt.

# Historisch: Build 0.28.0 erstellt, Veröffentlichung vorbereitet (2026-09-19)

Auf Nutzerauftrag neue Windows-EXE, Installer und portable ZIP erzeugt. Enthalten sind Update-Popup, Startseiten-Projekte, Projektformularlayout, Prompt/Negativ-Prompt, eigene Größen bis vier Megapixel und HF-Bereichsfilter. Alle fünf Versionsdateien sind auf 0.28.0 gesetzt. Native gezielte UI-Abnahme und Paketprüfung erfolgreich; Update-Metadaten mit dem bestehenden Schlüssel signiert. Details und offene Grenzen in TEST_MATRIX.md und docs/RELEASE_0.28.0.md. Keine Wiederholung unveränderter Gesamtregressionen. Der Upload erfolgt zunächst als GitHub-Entwurf: Die automatische Freigabeprüfung hat Commit und direkten Push des Quellstands nach main blockiert, weil sie die bisherige Zustimmung nur für 0.27.0 anerkennt. Für diese Quellcode-Veröffentlichung steht eine zusätzliche ausdrückliche Freigabe aus. Bis dahin wird der Release nicht öffentlich einem unpassenden alten Quellstand zugeordnet. Ältere Hinweise auf noch nicht veröffentlichte Änderungen darunter sind historische Zwischenstände.

# Modell-Suchfilter nach Bereich – Quellcode nach 0.27.0 (2026-09-19)

Die Hugging-Face-Modellsuche zeigt sichtbare Bereiche Alle, Bild, Video, Audio & Musik, Sprache, Text & Chat und Analyse. Ein Bereich wählt eine passende Standardaufgabe; im Aufgabenfeld sind die zugehörigen Unteraufgaben auswählbar (insgesamt 20 offizielle Pipeline-Tags). Suchen startet wie bisher über Modelle suchen; Name, Aufgabe und Sortierung werden serverseitig kombiniert. Filterwechsel leeren alte Ergebnisse und Cursor, Weitere Modelle lädt mit denselben Filtern nach. Beschriftungen sind auf Deutsch und Englisch verfügbar; die Treffer zeigen verständliche Aufgabennamen.

Die Rust-Whitelist wurde um die entsprechenden Aufgaben erweitert; unbekannte Aufgaben bleiben unzulässig. Hinweise unterscheiden aktuelle SDXL-/GGUF-/Whisper-Pfade von derzeit nur such-/herunterladbaren Aufgaben. Der alte Platzhalterfilter Nur ausführbare Modelle, der immer alle Treffer verbarg und fälschlich fehlende Adapter behauptete, ist durch einen funktionierenden Verweis auf die lokale Modellbibliothek ersetzt. Klassische Editorfunktionen ohne KI-Modell erhalten keine erfundenen Hub-Tags. Die lokale Bibliothek behält ihre bestehenden Bereichsfilter. Kein neuer Desktop-Build oder Release.

# Neues-Projekt-Formular: Layout korrigiert (2026-09-19)

Der Dialog aus Datei → Neues Projekt verwendete ein unformatiertes Inline-Label mit dem Eingabefeld direkt daneben. Beschriftung und Eingabe stehen jetzt untereinander mit festem Abstand; das Feld nutzt die verfügbare Breite. Dialogtext und Aktionsbuttons haben getrennte Abstände. Das Formular auf der Startseite nutzt dieselbe Feldformatierung. Reine Layoutänderung; bestehende Projektaktionen bleiben erhalten. Kein neuer Build oder Release.

# Startseiten-Projekte und eigene Bildgrößen – Quellcode nach 0.27.0 (2026-09-19)

Startseite mit aktuellem Projekt und den bis zu zwölf zuletzt geöffneten Projektdateien. Auswahl per Radiozeile/Tastatur, Neues Projekt mit Namen, Durchsuchen im bestehenden Windows-Dateidialog und Ausgewähltes Projekt öffnen. Erfolgreiche Aktionen führen ins Studio; abgebrochene/fehlgeschlagene Aktionen bleiben auf der Startseite. Bestehende Projektcontroller erhalten Speicher-/Verwerfbestätigungen, Recovery- und Sperrregeln. Fehlende Dateien sind gekennzeichnet; ein noch ungespeichertes aktives Projekt bleibt erreichbar. Keine automatische Laufwerkssuche.

Eigene SDXL-Größen: Obergrenze auf 4.194.304 Gesamtpixel und 4096 Pixel je Seite erhöht; Mindestgröße 256 und 64er-Raster bleiben bestehen. Frontend, Rust-Zulassung und Referenzhinweise sind konsistent. Ungültige Größen erklären jetzt konkret Bereich, Raster oder Pixelbudget. Ein expliziter Übernehmen-Button bietet passende Maße an, beispielsweise 1920 × 1088 statt 1920 × 1080; keine stillschweigende Änderung der Ausgabegröße. Zusätzlich steht der Sperrgrund beim Generieren-Button. Über zwei Megapixel warnt die Oberfläche vor höherem VRAM-/Zeitbedarf und möglichem Speicherabbruch. Die bestehende RAM-Zulassung sowie die begrenzte PNG-Dekodierung bleiben erhalten. Das ist keine hardwareübergreifende Zusage für große Generierungen. Kein neuer Desktop-Build oder Release.

# Studio-Beschriftung – Quellcode nach 0.27.0 (2026-09-19)

Das Eingabefeld heißt auf Deutsch und Englisch Prompt statt Deine Bildidee/Your image idea. Der Negativ-Prompt ist beim Öffnen des Studios standardmäßig ausgeklappt und bleibt manuell einklappbar. Kein neuer Desktop-Build oder Release.

# Update-Popup beim Start – Quellcode nach 0.27.0 (2026-09-19)

Bei aktivierter automatischer Updatesuche öffnet ein neues signiertes Release nach der bestehenden Startverzögerung den Updatedialog statt eines kurzlebigen Hinweises. Andere modale Dialoge werden abgewartet; manuelles Öffnen der Updatesuche beendet eine noch ausstehende automatische Benachrichtigung. Die installierte Ausgabe bietet Abbrechen und Update installieren. Ein Klick lädt das Paket herunter und ruft ausschließlich nach dem Backend-Status ready den bestehenden sicheren Beenden-/Installationsablauf auf. Abbrechen/Escape verhindert diesen Übergang auch bei einer verspäteten Downloadantwort. Portable bleibt beim GitHub-ZIP-Download. Kein neuer Desktop-Build oder Release für diese Änderung; veröffentlichte Version weiterhin 0.27.0. Gezielte Prüfnachweise stehen separat in TEST_MATRIX.md.

# GitHub-Release 0.27.0 veröffentlicht (2026-09-19)

Neue Builds werden auf Nutzerwunsch standardmäßig auf GitHub hochgeladen; die Regel steht in AGENTS.md. [Release 0.27.0](https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.27.0) ist öffentlich und als neuester Release markiert. Er enthält Installer, portable ZIP, Prüfsummen und signierte Update-Metadaten. Alle fünf Assets sind vollständig hochgeladen; Größen und GitHub-SHA256 stimmen mit den lokalen Dateien überein. Der Nutzer hat zusätzlich Commit und direkten Push der 54 vorbereiteten Quellcode-/Dokumentationsdateien nach main sowie die Veröffentlichung ausdrücklich bestätigt. Tag und Release verweisen auf den Quellcode-Commit 9808736affcd7dadf26b60d16899cfb44a4e3c09. Keine neuen Funktionstests oder Builds ausgeführt. Die verbleibende RAM-bedingte Prüflücke ist in docs/RELEASE_0.27.0.md offengelegt.

# Historischer Stand: lokaler Build 0.27.0 (2026-09-19)

Tests und neuer Build wurden ausdrücklich wieder freigegeben. Windows-EXE, Installer und portable ZIP sind unter `releases/` erstellt; in diesem Auftrag wurde kein GitHub-Release veröffentlicht. Die früheren Hinweise „nicht getestet/gebaut“ darunter beschreiben historische Zwischenstände. Aktuelle Ergebnisse und verbleibende Grenzen stehen oben in TEST_MATRIX.md.

Enthalten sind die gemeinsame Titel-/Menüleiste, der separate Projektbereich unter Ansicht, das Canvas-Bildstudio mit eigenen Auflösungen, automatische Modellvorprüfung und lokale 18+-Metadaten sowie die Bibliothek mit getrennten Modellen, Erweiterungen, technischen Komponenten und unbekannten Funden.

Bei der Abnahme behoben: ein JSX-Syntaxfehler in der Studio-Tastaturnavigation sowie durch native HTML-Dialoge blockierte Menü-/Fensterknöpfe. Die unveränderte Chrome-DOM wird während modaler Dialoge in den aktiven Dialog versetzt; Titelhöhe und Menükoordinaten bleiben auch bei 125 % UI-Skalierung erhalten. Die Menüs verwenden weiterhin native Windows-Popups und die bestehenden Aktionen. Die Testautomation wurde auf Popup-Tastennavigation, Datei-Menü-Wiederherstellung und einklappbare Referenzeinstellungen angepasst.

**Eingeschränkte Abnahme:** Die echte SDXL-Generierung und damit der vollständige native Sperrtest sind auf diesem Rechner aktuell durch `resource_memory` blockiert. Der Ressourcenwächter wurde nicht gelockert. Der lokale Build ist vorhanden, aber eine vollständige Freigabe der Generierungs-/Sperrstrecke wird nicht behauptet. Installer-/ZIP-Byteprüfung und native Funktionsabnahme werden getrennt dokumentiert.

# Historischer Arbeitsstand: Bibliothek nach Einsatzzweck (2026-09-19)

Quellcode umgesetzt, **nicht getestet oder gebaut**. Die Nutzersperre für Tests, Checks, App-Start und Build gilt weiter.

- Bibliotheksnavigation: Alle Modelle, Bild, Video, Sprache, Audio & Musik, Erweiterungen, Technische Komponenten, Nicht eindeutig erkannt, ausgeblendete Funde. Standardsicht enthält keine erkannten technischen Komponenten oder Erweiterungen. Suche nach Name/Familie/Format mit passenden Zählern und Pagination; Wartung/Updates/Benchmarks einklappbar.
- Neues optionales typisiertes Profil in bestehenden lokalen Modelleinträgen, rückwärtskompatibel beim Lesen. Rolle, Zweck, Familie, Basisfamilie für deklarierte LoRAs, Verpackung, Erkennungsgrund, Unterstützungsstatus und SDXL-Bestandteile. Alte Einträge werden beim Lesen beschrieben, kein Neuscan nötig.
- Passive Safetensors-Strukturerkennung (u. a. SDXL, LoRA, ControlNet, VAE, CLIP, T5, Transformer); begrenzte config.json-/modelspec-Metadaten und GGUF-Architekturmetadaten. Dateinamen/übliche Modellordner nur als ausdrücklich vorläufige Hinweise. GGUF wird nicht pauschal als Sprachmodell behandelt. Unbekannte Architekturen bleiben sichtbar.
- Begrenzter Profilcache, abhängig von Pfad, Status, erfassten Dateigrößen/-zeiten und config.json; 64-MiB-Lesebudget pro Snapshot, größere Bibliotheken werden schrittweise beschrieben. Kein Modellcode und keine Downloads. Die Profile sind Hinweise und ersetzen niemals die separaten Integritäts-/Runtime-/Zulassungsprüfungen.
- Studio-Aktion nur bei strukturell geprüftem vollständigem SDXL-Checkpoint. SDXL-UNet/CLIP-L/CLIP-G/VAE werden als eingebettet zugeordnet und vom bestehenden Worker verwendet. Fehlende eingebettete Teile werden konkret aufgelistet. Lose externe Komponenten werden weiterhin **nicht** zu einer vermeintlich ausführbaren Pipeline verbunden; dafür fehlt der passende Adapter. FLUX/Wan/Z-Image und Erweiterungen bleiben als nicht unterstützt bzw. bei reinen Hinweisen als ungeklärt sichtbar. LLM-GGUF verweist auf den separaten Assistentenimport, ohne Ausführbarkeit zu behaupten.

Beschreibung und Grenzen: docs/MODEL_LIBRARY.md. Frühere Einträge darunter dokumentieren Zwischenstände.

# Noch nicht veröffentlicht: Hilfskomponenten in der Modellbibliothek (2026-09-19)

Quellcodeänderung, nicht getestet/gebaut: Standardfilter „Modelle“ blendet erkannte Hilfskomponenten aus; eigener Filter „Hilfskomponenten · Encoder, VAE, LoRA“. Komponenten bleiben verwaltbar, haben aber keinen direkten Bildstudio-Startknopf. Bestehende LoRA-Strukturerkennung ergänzt um bekannte TAESD/TAEF-Dateinamen, VAE/T5-Namen und etablierte models-Unterordner (VAE, Textencoder, LoRA, ControlNet etc.). Gruppierung greift auch bei alten Bibliothekseinträgen ohne Neuscan. Keine vollständige semantische Architekturerkennung; unbekannte Komponenten können noch als Modelle erscheinen. Dateien bleiben erhalten.

# Noch nicht veröffentlicht: Bildstudio mit Canvas (2026-09-19)

Quellcode umgesetzt, **noch nicht getestet oder gebaut**. Nutzeranweisung gegen Tests/Builds bleibt bestehen; veröffentlichte Version weiterhin 0.26.0.

- Bildstudio: seitliche Modell-/Prompt-/Formatsteuerung, große Canvas-Ergebnisansicht mit Einpassen/Zoom/100 %/Ziehen, echter Auftragsfortschritt und horizontaler Verlauf. Technische Informationen, Referenz/Inpainting und erweiterte Parameter einklappbar. Vorhandene Speicher-/Projekt-/Abbruch-/Wiederherstellungsaktionen erhalten. Studio-Navigation mit Symbolen und Pfeiltasten/Home/End; Theme und schmale Fenster berücksichtigt, noch nicht visuell geprüft.
- Neuer typisierter, nur lokal für main erlaubter IPC `image_model_catalog`: vollständige SDXL-Tensorstruktur erforderlich, nicht nur Dateiendung. Komponenten/LoRAs/andere Familien bleiben im allgemeinen Bestand. Dateibindungsabhängiger, begrenzter Kompatibilitätscache ist nur eine Auswahlhilfe, keine Sicherheitsfreigabe.
- Modellwahl löst Vorprüfung automatisch aus; positive/negative UI-Auskunft bleibt bis zu 60 Sekunden im Speicher. Manueller Recheck in Details; Queue-Zulassung und Integritäts-/Runtimeprüfungen bleiben unverändert verbindlich. Windows-Pfadpräfix nur für die Darstellung entfernt; interne Dateireferenzen erhalten.
- Eigene SDXL-Abmessungen: 256–2048 je Seite, Vielfache von 64, höchstens 2.097.152 Pixel. Zahlenfelder, echte Formatvorlagen und Seitenwechsel; identische Grenzen im Backend, auch PNG-Referenzen/Masken. Mehr Speicherbedarf möglich, keine automatische Qualitätsreduktion und keine Zusage für andere Adapter.
- Lokale automatische 18+-Zuordnung anhand expliziter Safetensors-Metadaten und begrenzter JSON-/Civitai-Begleitdateien. Keine Onlineabfrage, kein Gewichtscode, keine Ableitung aus Prompts/Trainingscaptions oder pauschal aus Modellnamen. Fehlende Angaben sind unbekannt, keine SFW-Garantie. Manuelle Korrektur nur entsperrt, gespeichert mit Dateiidentität; bekannte geschützte Modelle bleiben geschützt. Vorhandene HF-Downloadtags bleiben berücksichtigt.

Weitere Abnahme und konkrete offene Prüffälle: TEST_MATRIX.md. Frühere ungetestete Titel-/Menüleistenänderungen bleiben enthalten.

# Unveröffentlichter Arbeitsstand: gemeinsame Titel-/Menüleiste

Nutzeranweisung vom 19.09.2026: **keine Tests und keinen Build bis zur erneuten ausdrücklichen Aufforderung**. Deshalb nur Quellcode geändert; keine neue Version, kein Installer, kein Paket und keine Veröffentlichung erstellt. Der zuletzt geprüfte und veröffentlichte Stand bleibt 0.26.0.

Implementiert, noch nicht ausgeführt/verifiziert: rahmenlose Windows-Hauptansicht mit gemeinsamer Titel-/Menüleiste, App-Logo links, Datei/Bearbeiten/Ansicht/Hilfe daneben, zentriertem „Projektname – Local Studio“ beziehungsweise „Local Studio“ und Fensterknöpfen rechts. Native Popupmenüs verwenden dieselben vorhandenen Aktionen; Windows-/Taskleisten-Titel, Sprach-/Themewechsel, Stern für ungespeicherte Änderungen, Tastaturzugriff und Ziehen/Doppelklick sind angeschlossen. Gesperrte Projekte geben ihren Namen nicht im Titel aus.

Die dauerhaft sichtbare Projektleiste entfällt. Erstellen/Öffnen/Speichern bleiben im Datei-Menü. Projektmedien, Umbenennen, Modellzuordnung und Wiederherstellung sind bedarfsweise über **Ansicht → Projektmedien und Details** erreichbar. Der bisherige Arbeitsbereich bleibt erhalten und ist über „Zurück zum Arbeitsbereich“ wieder sichtbar. Fehlermeldungen und Recovery-Hinweise bleiben auch bei geschlossener Detailansicht erreichbar. Eingebetteter HF-Browser wird während der Detailansicht ausgeblendet.

Ausstehende Verifikation steht oben in TEST_MATRIX.md. Gesamter SPEC-Umfang bleibt erhalten.

# Aktueller Stand 0.26.0: lokale 18+-Sperre

Der zusätzliche Nutzerauftrag zur 18+-Sperre ist implementiert. Der gesamte Masterprompt bleibt weiterhin in Arbeit. Bedienung und Grenzen stehen in [docs/PRIVACY.md](docs/PRIVACY.md); tatsächliche Prüfungen separat in TEST_MATRIX.md. [Version 0.26.0 mit Installer und portabler ZIP](https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.26.0) ist veröffentlicht und öffentlich verifiziert. Die vorherige 0.25.0 erkennt das signierte Update; die neue Version meldet den Kanal als aktuell. Bei portablen Updates alle vier Runtime-Ordner ersetzen und Local-Studio-Data vollständig behalten.

Standardmäßig ausgeschalteter Modus mit Altersbestätigung, lokaler PIN oder Passwort, gesalzener Ableitung und persistenter Versuchsbremse. Neustartsperre standardmäßig aktiv, optionales Merken, Passwortwechsel und manuelles Sperren/Ausschalten. Keine Klartext-Zugangsdaten. Lokale Modellkennzeichnung und Übernahme eindeutiger HF-Tags bei Downloadplanung; Kennzeichnung bleibt beim App-Modellumzug erhalten.

Gesperrte Bildarbeitsbereiche, Aufträge, Galerieeinträge, Suchresultate, Details und Protokollzugriffe liefern keine privaten Vorschauen oder Eingaben an die Oberfläche. Bereits laufende Generierungen bleiben aktiv. Herkunft bleibt bei App-Kopien, Editorvarianten, Kompositionen und Exporten erhalten; keine manuelle Kennzeichnung gewöhnlicher Medien. Projekte mit privatem Inhalt werden als Ganzes geschützt und im Format 5 transportiert. Einfache Chats bleiben nutzbar; gekennzeichnete Chatmodelle und betroffene Verläufe sind geschützt. Backend-Prüfung auch für direkte IPC und Medienprotokolle; verspätete Leseantworten werden bei einer Sperrung ungültig.

Die Sperre verschlüsselt keine Datenträgerdateien und ist keine Inhalts- oder Altersprüfung. Gemischte ältere Verwaltungs- und Verlaufsansichten verlangen vorsorglich eine Entsperrung, sobald geschützte Daten existieren. Noch nicht vorhandene Erweiterungsadapter, visuelle Analyse und semantischer Index bleiben offen; ihre spätere Einbindung in den Schutz ist Teil der unveränderten SPEC. Alle weiteren Meilensteine bleiben erhalten.

## Vorheriger Stand 0.25.0


## Arbeitsstand 0.25.0 – Gesamtauftrag weiterhin in Arbeit

Der Nutzerauftrag umfasst den gesamten verbleibenden Masterprompt. **Noch keine vollständige Umsetzung oder Abnahme.** Der unveränderte Umfang ist in [REQUIREMENTS_STATUS.md](REQUIREMENTS_STATUS.md) nachvollziehbar; alle offenen Meilensteine bleiben erhalten. [0.25.0 mit Installer und portabler ZIP](https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.25.0) ist veröffentlicht und öffentlich verifiziert. Die vorherige 0.24.0 erkennt das signierte Update, die neue Version meldet den öffentlichen Kanal als aktuell. Bei portablen Updates alle vier Runtime-Ordner ersetzen und Local-Studio-Data behalten.

Implementiert: gemeinsame begrenzte Ressourcenvergabe für Bild, Chat/Laden, Transkription, Videoexport und Medienvorbereitung; optional parallele CPU/GPU-Verarbeitung; optionale echte Live-Hardwarewerte, Windows-Akzentfarbe und Weiterlaufen im Infobereich. Bestätigtes Verschieben erfasster Modelldateien mit SHA-256-Kopierprüfung, exklusiven Handles, Abbruch, Konfliktschutz und nachgelagerter Entfernung der Originale; Chat-/Speech-Registrierungen werden nach erfolgreicher Prüfung umgestellt. Alte Projekt-/Studio-Modellpfade müssen bisher anschließend neu ausgewählt werden. HF-Cache-Verknüpfungen und nicht erfasste Begleitdateien werden nicht automatisch migriert.

Modellupdates: abschaltbare automatische Metadatenprüfung für abgeschlossene HF-Downloads gegen main, Vergleich der tatsächlich ausgewählten Dateien, fehlende Dateien als Prüfbedarf; bewusste gemeinsame Downloadvorschau und Queue-Start. Neue Revisionen erhalten eigene Ordner, alte Dateien bleiben erhalten. Keine automatische Installation oder Modellauswahl; externe unbekannte Quellen werden nicht erfunden. Bis 100 Varianten pro Prüfung und 16 gemeinsam vorbereitete Updates.

Bildgenerierungen schreiben lokale Messwerte (Modellhash, Parameter, Laufzeit ohne Ressourcenwartezeit, Windows-Worker-Spitzenspeicher). Unbekannte VRAM-Spitzen bleiben null. Separate lokale gelernte Modell-/Parameterpräferenzen, Bearbeiten, einzelnes Löschen und Reset; explizite aktuelle Nutzerwahl hat Vorrang. Der Assistent erhält nur begrenzte Lese-Tools für Messwerte und Präferenzen.

SDXL-Bild-zu-Bild mit geprüfter eigener Referenzkopie pro Auftrag, Stärke und Hashbindung; zunächst statische 8-Bit-PNG mit 512/768/1024 Pixeln je Achse. Projektformat 4 bettet Referenzbilder und Masken ein und stellt ihren Pfad nach Öffnen auf die Projektkopie um. Alte Formate bleiben lesbar; Referenzprojekte werden nicht als mit älteren Builds kompatibel ausgegeben. Maskiertes Inpainting erhält schwarze Bereiche einschließlich Alpha pixelgenau; graue Bereiche werden gewichtet überblendet. Stapel mit 1–20 Bildern und expliziter Seed-Folge, wählbare CPU-VAE und tatsächlich gemessene Sampling-Schrittzahl. Maskenexport nutzt denselben Ebenenrenderer; Galerie-PNGs können direkt als Referenz übernommen werden. Aufträge speichern eigene Eingabepfade; aktive oder pro Modell gemerkte Eingaben sind vor Temporärbereinigung geschützt. Weitere Eingabeformate und übrige SPEC-Funktionen bleiben offen. Zusätzlich: kleine Maskenvorschauen behalten ihre exakten Pixel; kanonische Windows-Pfade werden bei Galerieübergabe korrekt verbunden. Der lokale OAuth-Rückruf toleriert einzelne Read-Timeouts innerhalb seiner begrenzten Headerfrist und bleibt gegen falschen State geschützt. Tatsächliche Prüfungen stehen ausschließlich in TEST_MATRIX.md.


## Weiterhin enthalten: 0.24.0

- Echter lokaler DE/EN-Chat mit Qwen-GGUF und llama.cpp auf CPU. Modellauswahl, explizites Laden/Entladen, Abbruch, persistenter Verlauf und bestätigtes Leeren. Nach Neustart keine automatische Modellaktivierung.
- Vier fest definierte Werkzeuge: tatsächliche Hardware, vorhandene Modellbibliothek, Galerie-Metadaten und Vorbereitung geprüfter SDXL-Parameter. Explizite Übernahme ins Bild-Studio, Generierung separat. Keine Shell, freien Skripte oder autonomen Downloads.
- Lokale Whisper-Transkription des ausgewählten Audio-/Videoclips; Zeiten berücksichtigen Ausschnitt, Clipstart und Geschwindigkeit. Text-/Zeitprüfung, Übernahme als ein Undo-Schritt, SRT und Speicherung im Projekt. Fortschritt/Abbruch und persistente Aufträge.
- Gemeinsamer vorhandener Downloadmanager mit bewusstem Start, Katalogrevision/Größe/SHA-256, Import eigener Modelle und tatsächlicher Dateiprüfung vor Nutzung. Separate CPU-Prozesse mit Windows-Jobobjekten, Speichergrenzen und Beendigung mit dem Elternprozess. Installer/Portable enthalten jetzt vier gepinnte Runtimes mit Lizenzhinweisen; keine Modellgewichte beigepackt.

[Release 0.24.0 mit Installer und portabler ZIP](https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.24.0) ist veröffentlicht und öffentlich verifiziert. Die vorherige 0.23.0 erkennt das signierte Update; die neue Version meldet denselben Kanal als aktuell. Portable: alle vier Runtime-Ordner ersetzen und Local-Studio-Data behalten.

[Einrichtung, Bedienung und Grenzen](docs/ASSISTANT.md). Prüfnachweise separat in [TEST_MATRIX.md](TEST_MATRIX.md). M5/M6/M8 bleiben teilweise umgesetzt: kein visueller Inhaltsindex, keine Diarization/KI-Videoerzeugung, keine Online-Modellberatung oder gelernten Präferenzen. Kleine Modelle können falsche Antworten/Transkripte liefern. CPU ist der erste Ausführungspfad; vollständige Ressourcenkoordination und 18+-Schutz bleiben offene SPEC-Anforderungen. Unübernommene Transkript-Korrekturen sind nur im aktuellen UI-Entwurf gespeichert. Der gesamte zukünftige Umfang bleibt erhalten.

## Vorheriger Stand 0.23.0: direkter Schnitt und Medienvorbereitung

- Einzelbilder am Abspielkopf aus echten Originalen oder geprüften Proxies, einschließlich Effekten, Keyframes und Untertiteln. Veraltete Anfragen werden abgebrochen; die bisherige gerenderte Ton-/Videowiedergabe bleibt verfügbar.
- Lokale, abbrechbare Proxy-Erzeugung (automatisch/halb/viertel/eigene Breite) und Audio-Wellenformen aus dekodiertem Ton. Persistente Caches, Status unter Aufträge, Originale für sämtliche Exporte.
- Mausgriffe an Clipkanten, Strg/Umschalt-Mehrfachauswahl, gemeinsame Bewegung/Duplizieren/Entfernen, Snapping und ein Undo pro Geste. Sperren und Quellzeit-Zuordnung bleiben erhalten.
- Bildeditor: Skalier-/Drehgriffe, Pinselkontur; beide Editoren übernehmen vorhandene Projektmedien ohne erneute Quellkopie.
- Bestehende Speicherbereinigung erfasst registrierte Render-, Proxy- und Wellenform-Dateien. Aktive Projektcaches, laufende Aufträge, Originale und Galerieausgaben geschützt; Identität, Größe und SHA-256 vor Löschung geprüft. Hauptfenster-exklusive typisierte IPC und isolierte FFmpeg-Prozesse.

[Release 0.23.0 mit Installer und portabler ZIP](https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.23.0) veröffentlicht und öffentlich verifiziert. Die vorherige 0.22.0 erkennt das signierte Update; die neue Version meldet denselben Kanal als aktuell. Beim portablen Update Local-Studio-Data behalten. [Bedienung und Grenzen](docs/CREATIVE_EDITORS.md), Prüfnachweise separat in [TEST_MATRIX.md](TEST_MATRIX.md). Einzelbildvorschau ist keine garantierte Echtzeitwiedergabe; Proxies dienen dieser Vorschau. Keine automatische Transkription, KI-Videoerzeugung, HDR/ICC-Abnahme oder vollständige M4/M8-Abnahme. Unregistrierte Altcaches/Absturzreste werden nicht pauschal gelöscht. Übriger SPEC-Umfang bleibt erhalten.

## Vorheriger Stand 0.22.0: Ebenen/Masken und erste Video-Timeline

- Drei Studio-Bereiche: Bildgenerierung, Ebeneneditor, Videoschnitt. Lokaler gemeinsamer Arbeitsstand mit Undo/Redo, Projektformat 3, Originalschutz und expliziter Recovery.
- Echte Ebenenkomposition mit Maskenpinsel/Rechteck/Ellipse, Gruppenauswahl, Sperre, freier Transformation, Ausrichtung, Mischmodi und relativen Korrekturen; PNG/JPEG-Export und Vorschau.
- Klassischer lokaler Video-/Audio-Mehrspurschnitt mit Trimmen/Teilen, Geschwindigkeit, Fades, linearen Keyframes, Effekten und manuellen Untertiteln/SRT. Echte FFmpeg-Vorschau sowie MP4/H.264/AAC und WebM/VP9/Opus; begrenzte, abbrechbare isolierte Prozesse und unveränderliche Renderaufträge.
- Gepinnte separate Video-Runtime mit Integritätsprüfung, Entwickler-Bootstrap und Lizenz-/Quellhinweisen; in Installer und Portable enthalten. Typisierte Hauptfenster-IPC; keine frei übergebenen Filter/Shellbefehle.

[Release 0.22.0 mit Installer und portabler ZIP](https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.22.0) veröffentlicht und öffentlich verifiziert. Update über Hilfe; portable Programmdateien einschließlich beider Runtime-Ordner ersetzen und Local-Studio-Data behalten.

[Bedienung und Grenzen](docs/CREATIVE_EDITORS.md). Implementierung hier, Nachweise in [TEST_MATRIX.md](TEST_MATRIX.md). Erste 8-Bit-Pfade: kein RAW/HDR-Farbmanagement, keine KI-Videoerzeugung, keine automatische Transkription/Proxies/Tracking. Video-Renderordner werden noch nicht automatisch bereinigt. M4 und M8 sind teilweise umgesetzt, der gesamte weitere SPEC-Umfang bleibt erhalten.

## Vorheriger Stand 0.21.0: Bildkorrekturen, bearbeitbare Projekte und Stapelverarbeitung

- Helligkeit, Kontrast, Sättigung und relative Farbtemperatur von −100 bis +100 im Bildeditor. Angewendete Korrekturen sind rückgängig/wiederholbar; Vorher/Nachher zeigt Original und aktuellen Stand nebeneinander. Vorschau und Export verwenden dieselbe begrenzte Rust-Verarbeitung.
- **Bearbeitung ins Projekt übernehmen** kopiert das Original samt aktiven Bearbeitungsschritten in den lokalen Projektarbeitsstand. Weitere Übernahmen aus demselben geöffneten Editor aktualisieren diesen Eintrag. Nach Schließen des Editors schreibt Projekt speichern/Strg+S die transportable Datei. Projektmedien lassen sich direkt im Editor weiterbearbeiten und als neue Galerievarianten exportieren, auch ohne ursprüngliche Galeriedatei.
- Projektcontainer mit Rezepten verwenden Version 2; Projekte ohne Rezepte bleiben Version 1. Alte Anwendungen weisen Version 2 ausdrücklich zurück. Quellen werden gegen SHA-256 geprüft, veraltete Rezeptänderungen abgewiesen. Rezepte enthalten ausschließlich typisierte passive Operationen.
- Galerie-Mehrfachauswahl → **Bilder korrigieren …**: gemeinsame Korrekturen, Vorschau des ersten Bildes, PNG/JPEG und Qualität, sequentielle Verarbeitung, Fortschritt und Einzelfehler. Abbruch endet nach dem aktuellen Bild; fertige Varianten bleiben erhalten, Originale werden nicht überschrieben. App-Beenden wartet auf das aktuelle Bild und startet kein weiteres.

[Release 0.21.0 mit Installer und portabler ZIP](https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.21.0) veröffentlicht. Ab 0.20.0 über Hilfe → Nach Updates suchen erreichbar; portable Programmdateien manuell ersetzen und Local-Studio-Data behalten. [Bildeditor](docs/IMAGE_EDITOR.md), [Projekte](docs/PROJECTS.md). Implementierung hier; tatsächliche Prüfnachweise separat in [TEST_MATRIX.md](TEST_MATRIX.md). Relative 8-Bit-RGB-Korrekturen sind keine Kelvin-Weißabgleich-/ICC-Farbmanagementlösung. Lokaler Undo/Redo-Entwurf bleibt getrennt vom transportierten aktiven Rezept. Keine automatische Fortsetzung abgebrochener Stapel. Ebenen, Masken, RAW/HDR, KI-Bearbeitung und übrige M3–M12-Anforderungen bleiben offen.

## Vorheriger Stand 0.20.0: Menüleiste und signierte GitHub-Updates

- Native Windows-Menüleiste Datei / Bearbeiten / Ansicht / Hilfe; Sprache, Theme und sichtbare Tastenkürzel folgen den Einstellungen. Projektaktionen verwenden den vorhandenen Controller einschließlich Konflikten, Recovery und gemeinsamen Speicherbestätigungen. Zuletzt geöffnete Projekte als Untermenü. Bildansicht und Undo/Redo arbeiten im aktiven Galerie-/Editorkontext; während anderer Dialoge sind unpassende Aktionen deaktiviert.
- Lokale Anleitung und Versionsdialog. Die bisherige Projektleiste bleibt für Status, Medien und Details erhalten; häufige Dateiaktionen stehen zentral im Menü. Neue Projektkürzel sind in Einstellungen anpassbar.
- Abschaltbare automatische Updateprüfung einmal nach dem Start und manuelle Prüfung unter Hilfe. Fester öffentlicher GitHub-Kanal, Ed25519-signiertes Manifest, exakte Repository-/Tag-/Asset-URLs, begrenzte Größen und SHA-256. Manipulierte Signaturen/Pakete und Downgrades werden abgewiesen. Typisierte IPC ausschließlich im lokalen Hauptfenster.
- Installierte Ausgabe: bewusster Download mit Fortschritt/Abbruch; anschließend bestätigter Neustart über den vorhandenen Beenden-/Speicherpfad. Kopierter Helfer wartet auf das Prozessende, prüft Paket und Originalziel erneut, führt den Inno-Installer aus und startet die App am bisherigen Ort. Portable erkennt Releases und öffnet den manuellen Download, installiert aber selbst nichts.
- Lokales Signierwerkzeug; privater Schlüssel durch Windows DPAPI geschützt und aus Git/Release ausgeschlossen. Öffentlicher Schlüssel in der App. Installer kennzeichnet die installierte Distribution. Medien, Prompts, Modelle und App-Daten werden nicht übertragen oder in Pakete aufgenommen.

[Bedienung, Grenzen und Release-Verfahren](docs/UPDATES.md). Erste Nutzung: ältere Builds einmal manuell durch 0.20.0 ersetzen. **Local-Studio-Data behalten.** [GitHub-Downloads](https://github.com/ScopeBotlul/Local-Studio/releases/latest). Implementierung und Verifikation sind getrennt; Prüfnachweise in [TEST_MATRIX.md](TEST_MATRIX.md).

Grenzen: kein Resume abgebrochener Update-Downloads, keine automatische Bereinigung alter Updateordner und kein Windows-Authenticode-Zertifikat. Installationsfehler stehen im lokalen Updateprotokoll; der Helfer startet nach einem fehlgeschlagenen Installationsversuch die bestehende App erneut, soweit diese noch vorhanden ist. Zweit-PC-, umfassende Accessibility- und Langzeitabnahme bleiben Teil von M12; alle übrigen offenen Meilensteine bleiben erhalten.

## Vorheriger Stand 0.19.0: erster Bildeditor

- Galerie → **Bild bearbeiten** öffnet einen deckenden Editor mit großer Vorschau. 90° links/rechts, horizontal/vertikal spiegeln, rechteckiger Zuschnitt per Ziehen oder Pixelwerten, Resize mit optionalem Seitenverhältnis. Gemeinsame begrenzte Rust-Transformation für Vorschau und Export auf einem Hintergrundthread.
- Undo/Redo mit einstellbarem Verlaufslimit, Standard Strg+Z/Y und zentral änderbaren Kürzeln. Verzweigte Bearbeitungen entfernen den verworfenen Redo-Zweig. Mausradzoom, mittlere Maustaste zum Verschieben, Einpassen und Ansicht in Bildpixelgröße.
- Angewendete Rezepte bleiben als lokale Entwürfe an die genaue Quelle gebunden; nach Neustart ausdrücklich fortsetzen oder verwerfen. Editor-Schließen schützt noch nicht exportierte Änderungen. Gemeinsamer App-Beenden-Dialog berücksichtigt den Entwurf und wartet auf laufende Verarbeitung.
- PNG-/JPEG-Export als neue Datei im Originalordner; kein Überschreiben. PNG-Alpha, JPEG-Qualität und weißer Transparenzhintergrund. Quelle bleibt unverändert. Herkunft und Bearbeitungsschritte werden vor Veröffentlichung in SQLite registriert; Varianten bleiben eigenständige Medien.
- Statische 8-Bit-PNG/JPEG/BMP, begrenzte Dateigröße/Pixel/Schritte/Arbeitsmenge. EXIF-Orientierung wird eingerechnet, EXIF/GPS entfernt, RGB-ICC-Profil bytegleich erhalten; andere Profile/Bit-Tiefen und animiertes PNG werden ausdrücklich abgewiesen. Haupt-WebView-exklusive typisierte IPC, Pfad-/Versions-/Identitätsprüfung und gesperrte Quell-/Elternpfade.

[Bedienung und Grenzen](docs/IMAGE_EDITOR.md). M4 bleibt teilweise umgesetzt: Ebenen/Masken, Text/Vektor, RAW/HDR, umfassendes Farbmanagement, KI-Bearbeitung, Batch und transportable Projektrezepte bleiben offen. Entwürfe liegen lokal im WebView-Profil, nicht im Projektcontainer; externe Umbenennung/Pfadwechsel werden noch nicht für Entwürfe migriert. Vorschau maximal 1.600 Pixel; Export volle eingestellte Auflösung.

[Portable ZIP](releases/Local-Studio-0.19.0-hub-portable.zip), [Installer](releases/Local-Studio-0.19.0-hub-setup.exe). Verifikation separat in [TEST_MATRIX.md](TEST_MATRIX.md). **Local-Studio-Data beim Update behalten.**

## Vorheriger Stand 0.18.0: Video-Miniaturen, Herkunft und Projektzugriff

- Lokale Video-Miniaturen aus einem tatsächlich decodierten Frame, höchstens 320 Pixel, über die vorhandenen WebView/Windows-Codecs. Nur sichtbare Karten, begrenzte Parallelität, Zeitlimit und Abbruch. Der vorhandene Cache prüft Quellversion und PNG-Grenzen; Originalmedien bleiben unverändert. Kein zusätzlicher Video-Runtime-Download.
- Echte rekursive Windows-Ordnerbenachrichtigungen aktualisieren die Galerie mit kurzem Debouncing. 30-Sekunden-Abgleich ergänzt den Watcher; bei Ausfall greift die bisherige 3-Sekunden-Prüfung. Änderungen während einer Auswahlaktualisierung sperren Karten sichtbar, statt Klicks still zu ignorieren.
- **Kopie als Variante anlegen** erstellt eine separate geprüfte Datei und speichert ihre tatsächliche Quelle/Versionsgruppe. Herkunftskette mit Original/Import, bekannter lokaler Generierung und Kopie; vorhandene Modell-/Prompt-/Auftragsdaten bleiben nachvollziehbar. Neueste verfügbare Version als Standard-Hauptversion, bewusste andere Hauptversion und direkte Navigation. Umbenennen wird über Dateiidentität erkannt; fehlende/geänderte/endgültig gelöschte Quellen bleiben reine Metadateneinträge ohne versteckte Medienkopien. Andere Varianten werden nicht mitgelöscht.
- Bis zu zwölf zuletzt erfolgreich geöffnete/gespeicherte Projektdateien, nicht erreichbare Dateien gekennzeichnet, Listeneintrag unabhängig von Datei entfernbar. Installer registriert `.localstudio` im Benutzerbereich ohne eine bestehende andere Standardzuordnung zu überschreiben; Deinstallation räumt eigene Zuordnungen auf. Portable Ausgabe registriert nichts.
- Dateiargumente werden sowohl beim Kaltstart als auch über eine bereits laufende Instanz angenommen. Genau eine Projektdatei, keine Ausführung anderer Argumente. Die bestehende Archivprüfung und Bestätigung ungespeicherter Änderungen bleiben wirksam. Begrenzte Öffnungswarteschlange wartet während Dialogen; portable Installationsordner bleiben voneinander isoliert.

[Portable ZIP](releases/Local-Studio-0.18.0-hub-portable.zip), [Installer](releases/Local-Studio-0.18.0-hub-setup.exe). **Local-Studio-Data beim Update behalten.** [Galerie](docs/GALLERY.md), [Projekte](docs/PROJECTS.md), [Installer](docs/INSTALLER.md). Verifikation separat in [TEST_MATRIX.md](TEST_MATRIX.md).

Grenzen: Video-Codecs hängen von Windows/WebView ab; unlesbare Clips behalten Symbolkarten. Herkunft wird aus bekannten Aufträgen und bewussten Variantenkopien erfasst, nicht aus Bildähnlichkeit erfunden. Das Raster zeigt weiterhin einzelne echte Dateien; automatische Gruppenkarten, weitere Editor-/KI-Ableitungen und Transport zusätzlicher Galeriebeziehungen in Projektcontainern bleiben offen. Externe Identitätssuche ist begrenzt. M3 ist nicht vollständig abgenommen; Bildeditor und M4–M12 bleiben erhalten.

## Vorheriger Stand 0.17.0

### 0.17.0: Medienübernahme, Recovery und Bereinigung

- Studio-Ergebnisse und aktuelle Galerieauswahl direkt ins Projekt kopieren; ohne aktives Projekt wird ein unbenanntes angelegt. Galeriequelle wird anhand Wurzel, Dateiidentität und Version geprüft; fertige Bildaufträge anhand Status und gebundener Ausgabe. Originalbytes bleiben erhalten. Modellgewichte werden weiterhin nicht eingebettet.
- Native Datei-Drops auf Projektleiste und Galerie. Ziel anhand tatsächlicher Position und Windows-Skalierung; während Dialogen/gesperrten Aktionen blockiert. Ein nachfolgendes Drag-Leave verwirft keine schon eingegangene Drop-Aktion. Galerie verwendet den bestehenden Kopierimport mit Teilergebnis; Projektimport bleibt begrenzt.
- Projekte umbenennen, entfernte Projektmedien lokal zurückholen (Standard 100, einstellbar bis 1.000); gespeicherter Container enthält nur aktive Medien. Bis zu 20 lokale Recovery-Stände über alle Projekte, automatische Vorgänger und explizite Wiederherstellungspunkte. Wiederherstellen prüft Medienhashes und schreibt die Projektdatei erst beim nächsten Speichern.
- Speicherübersicht für bekannte Projektarbeitskopien und temporäre Bildaufträge: konkrete Pfade, freigebbare/geschützte Bytes, Bestätigung, sichtbare Teilfehler. Kurzlebige einmal verwendbare Vorschau; Schutzstatus, Pfad und gebundene Dateiidentität werden direkt vor dem Löschen erneut geprüft. Keine rekursive Ordnerlöschung.
- Automatische Bereinigung standardmäßig aktiv, sieben Tage Aufbewahrung (1–365), nach Start und höchstens stündlich. Aktives Projekt, letzte drei Recovery-Stände, jüngere Stände, laufende/pausierte Aufträge und ungespeicherte fertige Bilder geschützt. Temporäre PNG-Duplikate benötigen eine unveränderte byteidentische Galerieausgabe. Modelle, Downloads, Galerieoriginale, Papierkorb und unbekannte Dateien bleiben erhalten.
- Typisierte IPC und Berechtigungen ausschließlich für die lokale Haupt-WebView. Bestehende Projekte bleiben Formatversion 1; alte Einstellungen erhalten den Cleanup-Standard, individuelle Werte bleiben erhalten.

[Portable ZIP](releases/Local-Studio-0.17.0-hub-portable.zip), [Installer](releases/Local-Studio-0.17.0-hub-setup.exe). **Local-Studio-Data beim Update behalten.** Bedienung und Grenzen: [Projekte](docs/PROJECTS.md), [Einstellungen](docs/SETTINGS.md). Prüfung separat in [TEST_MATRIX.md](TEST_MATRIX.md).

Grenzen: Speicherübersicht ist keine gesamte Laufwerksanalyse. Unregistrierte alte Arbeitskopien werden nicht pauschal entfernt; leere Arbeitsordner können verbleiben. Bis zu 1.000 Dateien pro Bereinigung. Recovery-Historie ist kein allgemeines Editor-Undo/Redo und direkte Übernahme überträgt noch keine zusätzlichen Herkunfts-/Tagbeziehungen. Watcher, Video-Thumbnails, Dateiassoziation, vollständige Modellreferenzen, Zweit-PC-Abnahme und M4–M12 bleiben offen.

## Vorheriger Stand 0.16.0

### 0.16.0: Lokale Projektdateien

- Echte `.localstudio`-Container mit aktuellen Bild-Studio-Eingaben und explizit eingebetteten Bild-/Video-/Audiomedien. Anlegen, Öffnen, Speichern, Speichern unter, Schließen, Strg+S und dessen zentrale Umbelegung. Genau ein aktives Projekt; projektloses Arbeiten bleibt möglich.
- Lokale Arbeitskopie im konfigurierten Recovery-Ordner, SQLite-Zustand und ausdrückliches Fortsetzen nach Neustart. Gemeinsamer Beenden-Dialog mit Projekt-Speicheroption. Der Projekte-Pfad dient als Vorgabe für Save As.
- Modellreferenz per Dateiname/SHA-256, keine eingebetteten Gewichte oder absoluten Modellpfade im Container. Originalmodell nach identischer Prüfsumme zuordnen; Öffnen startet weder Downloads noch Generierungen.
- Medienliste und echte Bild-/Video-/Audiovorschau über ein auf Haupt-WebView und aktive Manifest-IDs beschränktes Protokoll. Medien entfernen und Container neu schreiben, Kopien mit ursprünglichen Namen in Galerie exportieren; Teilergebnisse sichtbar, Originale unverändert.
- Begrenzte ZIP32-Importe, feste Archivpfade, Größen-/Versions-/Prüfsummenprüfung. Geänderte und fremde Zieldateien werden nicht überschrieben. SQLite-Speicherjournal für Wiederherstellung nach unterbrochenem Dateiaustausch.

[Portable ZIP](releases/Local-Studio-0.16.0-hub-portable.zip), [Installer](releases/Local-Studio-0.16.0-hub-setup.exe).

Umfang, Bedienung und offene Grenzen: [Projekte](docs/PROJECTS.md). Verifikation separat in [TEST_MATRIX.md](TEST_MATRIX.md). M3 und M4–M12 bleiben offen; keine simulierten Medienfunktionen. Recovery-Historie/Bereinigung, Dateiassoziation, Undo, vollständige HF-Modellreferenzen und Editorstände sind weiterhin geplante Arbeit.

## Vorheriger Stand 0.15.0

### 0.15.0: Speicherorte, Tastenkürzel und Bildansicht

- Zehn einzeln einstellbare Speicherpfade mit Standard-Rücksetzung, Schreibprüfung, Pfad-/Overlap-/Junction-Prüfung und kompatibler Migration vorhandener Einstellungen. Galerie, Cache, Downloadplanung und drei Modellordner verwenden die effektiven Pfade. Keine automatische Dateiverschiebung. Projekte, Recovery und Proxies bleiben vorbereitete Ziele für noch offene Arbeitsabläufe; bestehende Datenbanken bleiben im Konfigurationsordner.
- Neue Bildaufträge erhalten einen eigenen unveränderlichen temporären Arbeitsordner. Queue, Recovery, Vorschau, Galerie-Speichern und gezieltes Verwerfen/Papierkorblöschen berücksichtigen alte und neue Pfade. Unbekannte Dateien werden nicht rekursiv entfernt.
- Zentrale, gespeicherte Belegung für elf aktive Aktionen: Bild generieren/einreihen, Galerieauswahl, Umbenennen, Papierkorb, Vergleich, Einpassen/100 %/Rücksetzen und UI-Zoom. Aufnahme per Tastendruck, Konflikt-/Reservierungsprüfung im Frontend und Backend, Entfernen und Gesamtrücksetzung. Eingabefelder/Modale behalten ihre kontextbezogene Bedienung; bestehende Löschbestätigungen gelten weiter.
- Galerie-Bildvorschau mit vollständigem Hochformat-Einpassen, tatsächlicher 100-%-Ansicht unter UI-Skalierung, Zoom und Mausverschiebung. Vergleich übernimmt konfiguriertes Einpassen/Rücksetzen und bleibt ein relativer synchroner Ansichtsvergleich.

[Portable ZIP](releases/Local-Studio-0.15.0-hub-portable.zip), [Installer](releases/Local-Studio-0.15.0-hub-setup.exe). **Local-Studio-Data beim Update behalten.**

Die Gesamtanforderung ist **noch nicht vollständig umgesetzt**. M0 ist wegen Einrichtung/Recovery und weiterer Worker-Abnahme weiter offen; M1–M3 behalten ihre Restpunkte. Projekte, vollständiger Bildeditor, Assistent, Analyse, Video, Audio und Workflows sind keine fertigen Funktionen dieses Builds. [Bedienung und Grenzen](docs/SETTINGS.md). Verifikation separat in [TEST_MATRIX.md](TEST_MATRIX.md).

---

# Aktueller Stand 0.14.0: Bildvergleich und Galeriebedienung

- Vergleich für zwei bewusst ausgewählte Originalbilder: nebeneinander, Wipe mit direkt ziehbarer bzw. per Tastatur bedienbarer Trennlinie, A/B-Tausch, gemeinsamer Zoom bis 800 % relativ zur eingepassten Ansicht und synchroner Ausschnitt per Maus/Tastatur. Deckender modaler Dialog mit Theme und UI-Skalierung; Esc erhält die Galerieauswahl. Keine Änderungen an Originalen.
- Neuer typisierter lokaler `gallery_compare`-Befehl prüft Galeriewurzel, zwei verschiedene Dateiidentitäten, aktuelle Versionen, Bildformat, Dateigröße und Bildmaße. Versionierte Medienadressen prüfen die Quelle am geöffneten Handle erneut. Grenzen: je 32 MiB/32 Megapixel/16.384 Pixel pro Achse. Fehler werden angezeigt; keine simulierten Bilddaten.
- Globale Sortierung vor Pagination nach Name, Änderungsdatum oder Dateigröße, jeweils auf-/absteigend mit eindeutigem Pfad als Gleichstandsregel. Auswahl/Seite werden bei Wechsel zurückgesetzt; Sortierpräferenz lokal über Neustarts gespeichert. Die bisherigen Such-/Typ-/Tagfilter bleiben kombinierbar.
- Galerie-Tastaturaktionen: Strg+A, Esc, Links/Rechts mit optionaler Umschalt-Bereichsauswahl, F2 zum Umbenennen und Entf für den bestehenden Papierkorb-Bestätigungsdialog. Eingabefelder, Mediensteuerung und offene Dialoge werden nicht abgefangen.

Grenzen: bewusst gewählter A/B-Vergleich, keine automatische Herkunft/Versionsbeziehung, pixelgenaue Registrierung, HDR-/ICC-Referenz oder Animationssynchronisierung. AVIF-/Video-Vergleich und vollständige Versionsgruppen bleiben offen. Sortierung bleibt innerhalb der bisherigen Scan-/Seitengrenzen. Kein frei konfigurierbares Shortcut-System. Watcher, Drag-and-drop, Video-Miniaturen, Projekte und weitere M3-Funktionen bleiben im Plan.

[Portable ZIP](releases/Local-Studio-0.14.0-hub-portable.zip), [Installer](releases/Local-Studio-0.14.0-hub-setup.exe), [Bedienung](docs/GALLERY.md). **Local-Studio-Data beim Update behalten.** Verifikation separat in [TEST_MATRIX.md](TEST_MATRIX.md).

---

# Aktueller Stand 0.13.0: Größeres Galeriepaket

- Strg-Klick für einzelne Auswahl, Umschalt-Klick für Bereiche, Strg/Umschalt für additive Bereiche; normale Klicks öffnen die Vorschau. Bis zu 50 sichtbare Medien, Raster-/Listenwechsel erhält Auswahl.
- Suche nach Modell sowie positivem/negativem Prompt; Viewer mit verfügbaren Bildmaßen, Modellhash, Runtime, Datum, Auftrag und vollständigen bisherigen Bildparametern. Neue gespeicherte Bilder haben eine Identitäts-/Zeitstempelbindung; Migration alter Zuordnungen ist ausdrücklich pfadbasiert. Keine erfundenen Metadaten für Importe.
- Echtes Umbenennen, Sammelverschieben innerhalb der Galerie und Sammelverschieben in den lokalen App-Papierkorb. Windows-Dateihandles und Elternordner bleiben gepinnt, Ziele werden nicht überschrieben. Auswahl wird vorab geprüft; spätere Teilfehler werden ausdrücklich gemeldet. SQLite-Vorgangsprotokoll gleicht bereits ausgeführte Schritte nach Abbruch ab.
- Papierkorbliste mit Vorschau, Originalpfad, Löschzeit und Größe; Wiederherstellen ohne Überschreiben; separate Bestätigung für endgültiges Löschen und Leeren. Keine automatische Leerung. Galerieansichten schließen den reservierten Papierkorb aus; dessen Medienprotokoll erlaubt nur registrierte Dateien.
- Bildauftragspfade folgen app-internen Dateiaktionen. Endgültiges Löschen entfernt bekannte temporäre Bildkopien und Miniaturcache; Metadaten bleiben erhalten, Bildausgabe und erneutes Speichern werden gesperrt. Unbekannte Zusatzdateien und externe Originalquellen bleiben erhalten.
- Vier neue typisierte IPC-Befehle mit Berechtigungen ausschließlich in der lokalen Haupt-WebView. Modale Dialoge mit deckendem, an hell/dunkel/System angepasstem Hintergrund. Bestehende Datenbanken werden um Katalog-/Papierkorb-/Journal-Tabellen ergänzt.

Grenzen: keine laufwerksübergreifenden Dateiaktionen, keine reine Groß-/Kleinschreibungsumbenennung, keine seitenübergreifende normale Auswahl; keine atomare Transaktion über mehrere Dateisystemänderungen. Wiederherstellen benötigt den ursprünglichen vorhandenen Ordner. Leeren bis 20.000 Einträge. Externe Verschiebungen, Datenstammwechsel und alte pfadbasierte Metadatenzuordnungen bleiben eingeschränkt. Watcher, Drag-and-drop, Video-Miniaturen, Aufbewahrungsregeln, Versionen/Vergleich und Projekte bleiben im M3-Plan.

[Portable ZIP](releases/Local-Studio-0.13.0-hub-portable.zip), [Installer](releases/Local-Studio-0.13.0-hub-setup.exe), [Bedienung](docs/GALLERY.md). **Local-Studio-Data beim Update behalten.** Verifikation separat in [TEST_MATRIX.md](TEST_MATRIX.md).

---

# Aktueller Stand 0.12.0: Mehrfachauswahl und Sammelmarkierungen

- Auswahlkästchen für Bilder, Video und Audio in Raster und Liste. **Alle auf dieser Seite auswählen**, Auswahlzähler und **Auswahl aufheben**. Die große Medienvorschau bleibt eine getrennte Einzelauswahl. Raster-/Listenwechsel erhält die Mehrfachauswahl.
- Für 1–50 ausgewählte Medien gemeinsam Favoriten setzen/aufheben oder einen Tag hinzufügen/entfernen. Individuelle andere Tags bleiben erhalten. Tag-Normalisierung und Grenzen gelten wie bei Einzelaktionen; doppelte Tags werden nicht angelegt.
- Eine SQLite-Transaktion für die ganze Auswahl. Jede Datei wird bis zum Abschluss mit ihren Vorfahren gepinnt; Galeriepfad, Datei-ID, vollständige Dateiversion und Markierungsrevision müssen noch stimmen. Konflikt, fehlende/ersetzte Datei, Taglimit oder Schreibfehler brechen die gesamte Aktion ohne Teiländerungen ab. Neuer typisierter IPC ausschließlich für die lokale Haupt-WebView.
- Auswahl wird nach Aktion, Such-/Filter-/Ordner-/Seitenwechsel aufgehoben. Geänderte oder nicht mehr angezeigte Dateien fallen aus der Auswahl. Während noch aktuelle Listendaten fehlen oder eine Sammelaktion läuft, sind Auswahlkästchen gesperrt. Dateien ohne stabile Kennung bleiben sichtbar, aber nicht für Sammelmarkierungen auswählbar.
- Originalmedien und Generierungsmetadaten werden nicht geschrieben. Bestehende Favoriten/Tags bleiben in derselben lokalen Datenbank; keine Migration oder Löschung erforderlich.
- Erfolgsmeldungen werden bei einer neuen Auswahl ausgeblendet. Vorschaufehler sind an das jeweilige Medium und seine Dateiversion gebunden; verspätete Fehler eines vorherigen Mediums erscheinen nicht bei der neuen Vorschau.

Grenzen: Auswahl auf die aktuelle Seite mit maximal 50 Medien begrenzt; keine Auswahl über Seiten/Filter hinweg, keine Shift-Bereichsauswahl und keine Sammel-Dateiaktionen (Verschieben, Kopieren, Löschen). Mehrere Hardlinks auf dieselbe Datei nicht gemeinsam ändern; Alle auswählen berücksichtigt je Identität nur einen Eintrag. Modell-/Prompt-Suche, Video-Thumbnails, Watcher, Papierkorb, Herkunft und Projekte bleiben offen. M3 ist nicht abgeschlossen.

[Portable ZIP](releases/Local-Studio-0.12.0-hub-portable.zip), [Installer](releases/Local-Studio-0.12.0-hub-setup.exe), [Bedienung](docs/GALLERY.md). **Local-Studio-Data beim Update behalten.** Prüfnachweise separat in [TEST_MATRIX.md](TEST_MATRIX.md).

---

# Aktueller Stand 0.11.0: Rasteransicht und lokale Bildminiaturen

- Galerie zwischen **Rasteransicht** und **Listenansicht** umschalten; Auswahl bleibt erhalten, Ansichtspräferenz lokal über Neustarts gespeichert. Rasterkarten zeigen Dateiname, Pfad, Typ/Größe und vorhandene Favoriten/Tags. Die große Vorschau lädt nur das ausgewählte Medium.
- PNG, JPEG, WebP, GIF und BMP werden tatsächlich auf höchstens 320 × 320 Pixel verkleinert, mit Seitenverhältnis, Alpha und EXIF-Ausrichtung. Kleine Bilder werden nicht vergrößert. GIF-/WebP-Miniaturen sind statisch; AVIF, Video und Audio haben vorerst Symbolkarten. Diese können weiterhin im bestehenden Viewer geöffnet werden.
- Sichtbare Karten fordern Miniaturen über IntersectionObserver an. Frontend und Backend begrenzen die parallele Arbeit auf zwei; ausgehängte Karten verwerfen wartende Anfragen und späte Antworten. 50 Medien pro Seite statt Laden sämtlicher Originale. Dekodierung läuft außerhalb des UI-Threads. Grenzen: 64 MiB Quelldatei, 16.384 Pixel je Achse, 32 Megapixel und 128 MiB dekodierte Bilddaten; zusätzliche Codec-Allokationsgrenze ist best effort.
- Neu aufbaubarer SQLite-Cache unter cache/gallery-thumbnails-v1.sqlite3. Schlüssel enthält Galeriewurzel, Pfad, Windows-Dateiidentität, Dateigröße und vollständigen Änderungs-/Erstellungszeitstempel. Jede Anfrage prüft zuerst die bestehende Quelldatei und Version. Beschädigte Cacheeinträge werden neu erzeugt; ein nicht beschreibbarer Cache verhindert die Miniatur nicht. Höchstens 2.000 Einträge und 64 MiB PNG-Nutzdaten, ältere zuletzt benutzte Einträge werden verworfen. SQLite-Verwaltungs-/Freiseiten können zusätzlichen Platz belegen.
- **Vorschaubilder neu aufbauen** leert nur den Miniaturcache und erzeugt sichtbare Miniaturen neu. Originale und Favoriten/Tags bleiben unberührt. Fehlerhafte oder zu große Bilder bleiben als anklickbare Karten mit Hinweis sichtbar. Thumbnail-IPC nur für die lokale Haupt-WebView.

Grenzen: keine Video-Frames/Audio-Wellenformen, AVIF-Miniaturen, vollständige Listenauflösung/Modellspalten, ICC-/HDR-Farbabnahme, Dateisystem-Watcher oder unbegrenzte Galerievirtualisierung. Pagination und sichtbarkeitsabhängiges Laden sind die derzeitige Begrenzung. Gezielte Inhaltsänderungen unter Beibehaltung aller Dateikennungen/Zeitstempel brauchen manuellen Cache-Neuaufbau; der Cache ist kein Integritätsnachweis. Modell-/Prompt-Suche, Sammelaktionen, Papierkorb, Drag-and-drop, Herkunft und Projekte bleiben im Plan. M3 ist nicht abgeschlossen.

[Portable ZIP](releases/Local-Studio-0.11.0-hub-portable.zip), [Installer](releases/Local-Studio-0.11.0-hub-setup.exe), [Bedienung](docs/GALLERY.md). **Local-Studio-Data beim Update behalten.** Verifikation separat in [TEST_MATRIX.md](TEST_MATRIX.md).

---

# Aktueller Stand 0.10.0: Favoriten und Tags

- Alle erkannten Galerie-Medien haben **Zu Favoriten hinzufügen/entfernen** und frei vergebene Tags. Hinzufügen per Enter/Button und Entfernen am Tag werden sofort lokal gespeichert. Eine noch nicht hinzugefügte Eingabe ist kein gespeicherter Tag.
- **Nur Favoriten**, ein genauer Tagfilter und der Medientyp lassen sich kombinieren. Die Textsuche findet zusätzlich zu Dateiname/Pfad auch Tags, ohne Beachtung der Groß-/Kleinschreibung. Filter greifen vor der Pagination; die Tagauswahl enthält nur Tags tatsächlich gefundener Dateien im aktuellen Ordnerumfang.
- Markierungen liegen in config/gallery.sqlite3, getrennt von Originalmedien und Generierungsmetadaten. Bis zu 32 Tags je Datei, jeweils 64 Zeichen. Äußere/mehrfache Leerzeichen und doppelte Tags werden normalisiert; Steuerzeichen und Kommas sind ausgeschlossen.
- Zuordnung nutzt den vollständigen 128-Bit-Windows-Dateibezeichner mit Volume- und Erstellungskennung, getrennt nach Galeriepfad. Umbenennen/Verschieben innerhalb derselben Galerie auf NTFS erhält die Markierungen. Ersetzen des alten Pfads durch eine neue Datei übernimmt sie nicht. Datei-ID und Revision werden beim Schreiben erneut geprüft; Schreibfehler oder veraltete Änderungen überschreiben den gespeicherten Stand nicht.
- Der neue Schreibbefehl ist ausschließlich für die lokale Haupt-WebView erlaubt. Dateien ohne verwendbare Identität bleiben sichtbar/abspielbar, ihre Markierungen sind mit einem Hinweis deaktiviert.

Grenzen: keine automatische Übertragung der Tags auf Kopien, andere Laufwerke, andere PCs oder geänderte Galerie-Wurzelpfade. Änderungen am Inhalt derselben Datei behalten ihre Dateimarkierungen; diese sind kein Inhalts-/Hashnachweis. Hardlinks derselben Datei im gleichen Galerieordner teilen die Markierungen. Suche nach Modell/Prompt, Thumbnail-Raster, Sammelaktionen, Papierkorb, Drag-and-drop und Projekte bleiben separat offen. M3 ist nicht abgeschlossen.

[Portable ZIP](releases/Local-Studio-0.10.0-hub-portable.zip), [Installer](releases/Local-Studio-0.10.0-hub-setup.exe), [Bedienung](docs/GALLERY.md). **Local-Studio-Data beim Update behalten.** Prüfnachweise separat in [TEST_MATRIX.md](TEST_MATRIX.md).

---

# Aktueller Stand 0.9.0: gemeinsame Galerie auf echten Dateien

- Die Galerie hat eine eigene Medienansicht für Bilder, Video sowie Audio/Musik. Sie liest den tatsächlichen Galerieordner einschließlich optionaler Unterordner; gespeicherte Bildgenerierungen und extern abgelegte Dateien erscheinen gemeinsam. Audio und Musik bleiben eine gemeinsame Kategorie, ohne erfundene Inhaltsklassifikation.
- Ordner öffnen/anlegen, zum übergeordneten Ordner wechseln, Dateiname/Pfad suchen, nach Medientyp filtern und Seiten mit jeweils 50 Dateien sind vorhanden. Während die Galerie sichtbar ist, wird alle 3 Sekunden erneut gelesen. Das ist begrenztes Polling, noch kein Dateisystem-Watcher oder dauerhafter Inhaltsindex.
- **Dateien kopieren …** importiert 1–100 bewusst ausgewählte Medien. Originale bleiben erhalten. Temporär kopieren, SHA-256 gegen Quelle prüfen, dann atomar ohne Überschreiben veröffentlichen; Namenskollisionen erhalten einen eindeutigen neuen Namen. Teilfehler werden mit Dateinamen angezeigt. Ordner und enthaltene Dateien lassen sich im Explorer öffnen.
- Ein Medienviewer lädt nur die ausgewählte Datei. Bilder: Zoom, Einpassen, Scrollen und Vollbild. Video/Audio: native WebView-Wiedergabesteuerung, kein Autoplay; unterstützte Codecs hängen von Windows/WebView ab. Beschädigte oder nicht abspielbare Dateien bleiben in der Liste mit verständlicher Vorschaufehlermeldung.
- Lokal erzeugte Bilder behalten **Einstellungen wiederherstellen**, solange der Galeriepfad der gespeicherten Datei dem Auftrag zugeordnet bleibt. Der neue Dateibrowser hängt für normale Medien nicht von der Bildauftragshistorie ab.
- Medienzugriff erfolgt über ein eigenes lokales Protokoll, auf die Haupt-WebView und den aktuellen Galerieordner begrenzt. Relative Pfade werden geprüft; UNC, Pfadtraversal und Reparse-Points sind ausgeschlossen. Nur erlaubte passive Medienformate werden ausgeliefert, keine HTML-/SVG-Dateien. Audio/Video lesen begrenzte Bytebereiche statt ganze Filme in IPC-Nachrichten.

Grenzen dieses ersten Galeriepakets: maximal 20.000 besuchte Einträge pro Suche, 32 Unterordnerebenen, 200 Ordnerbuttons; Begrenzungen werden angezeigt. Bildvorschau bis 32 MiB Datei, Kopierimport bis 8 GiB pro Datei. Keine Raster-Thumbnails, Tags/Favoriten, Mehrfachaktionen, Umbenennen/Verschieben, Drag-and-drop, Papierkorb, Bildvergleich, Projekte oder dauerhafter Metadatenindex. Manuell verschobene/umbenannte Generierungen benötigen später eine stabile Metadatenzuordnung. Ein abgebrochener Import kann eine nicht veröffentlichte .tmp-Datei hinterlassen; Quellen bleiben erhalten. Der volle M3-Umfang bleibt im Plan erhalten.

[Bedienung](docs/GALLERY.md), [Portable ZIP](releases/Local-Studio-0.9.0-hub-portable.zip), [Installer](releases/Local-Studio-0.9.0-hub-setup.exe). Beim Update **Local-Studio-Data behalten**. Konkrete Verifikation separat in [TEST_MATRIX.md](TEST_MATRIX.md).

---

# Aktueller Stand 0.8.0: Bildwarteschlange und Einstellungen wiederherstellen

- Während einer Generierung lassen sich weitere Bilder vorbereiten und einreihen. Ein gemeinsamer FIFO-Scheduler führt genau einen Bildauftrag gleichzeitig aus; bis zu 20 weitere dürfen warten. Jeder Auftrag hält eigene Modellwahl, Prompts, Parameter, Modellhash und Runtime-/GPU-Angaben. Einreihen prüft die Modellbytes; die Datei bleibt bis zum Auftragsende gegen Schreiben und Löschen geöffnet. Kein automatischer Modelldownload.
- Studio und Aufträge zeigen wartende Positionen, laufenden Fortschritt und Abbruch. Abbruch eines wartenden Auftrags entfernt nur diesen. Änderungen im Formular verändern vorhandene Aufträge nicht. Fehler einer Generierung beenden diesen Auftrag und lassen den nächsten beginnen; ein Datenbankfehler hält die Warteschlange an.
- Beim regulären Beenden werden wartende Bilder pausiert; nach unerwartetem Ende geschieht das beim Start. Keine automatische Wiederaufnahme. **Erneut einreihen** prüft Modellhash und Runtime/GPU gegen den ursprünglichen Auftrag, bevor dieser wieder warten darf. Unterbrochene Inferenz wird nicht fortgesetzt. Ein durch Speicherfehler angehaltener Scheduler erfordert einen App-Neustart nach Beheben des Speicherproblems.
- **Einstellungen wiederherstellen** übernimmt aus einem Bildauftrag oder gespeicherten Galeriebild Modellpfad, beide Prompts und sämtliche Parameter ins Studio. Es entsteht kein Auftrag. Vor der neuen Generierung muss die aktuelle Modelldatei erneut geprüft werden.

Die vom Nutzer in der Entwicklungsphase erzeugten Bilder gelten als entbehrliche Testdaten. Das ändert weder den Schutz von Modellen/Einstellungen noch die regulären Speicher-/Verwerfen-Optionen des Programms. Keine pauschale Löschung bestehender Medien.

[Portable ZIP](releases/Local-Studio-0.8.0-hub-portable.zip), [Installer](releases/Local-Studio-0.8.0-hub-setup.exe). App schließen, Programmdateien samt `image-runtime` ersetzen und **Local-Studio-Data behalten**. Verifikation separat in [TEST_MATRIX.md](TEST_MATRIX.md). Vollständige M2-/M3-Abnahme, weitere Adapter, Galerie-Dateiverwaltung, automatische Bereinigung, Benchmarks, 18+-Sperre und alle späteren Meilensteine bleiben offen.

---

# Aktueller Stand 0.7.1: deckender Beenden-Dialog

Der Bild-Beenden-Dialog verwendete die nicht definierte CSS-Variable `--surface`, wodurch der Hintergrund transparent blieb. Er verwendet jetzt die vorhandene deckende Theme-Farbe `--panel` und den gemeinsamen Dialogschatten. Gleichartige Verweise in Promptfeldern, Loganzeige und Bildverlauf verwenden nun die passenden vorhandenen Feld-/Panel-Farben. Hell, Dunkel und Windows-Systemmodus bleiben verfügbar; Beenden-/Speicherlogik unverändert.

[Portable ZIP](releases/Local-Studio-0.7.1-hub-portable.zip), [Installer](releases/Local-Studio-0.7.1-hub-setup.exe). Vor dem Update eigene Bilder speichern und die App regulär schließen. Programmdateien einschließlich `image-runtime` ersetzen; **Local-Studio-Data behalten**. Prüfnachweise separat in [TEST_MATRIX.md](TEST_MATRIX.md).

---

# Aktueller Stand 0.7.0: Studio-Auswahl, Bildaufträge und Ergebnis-Lebenszyklus

- Das Studio bietet erkannte lokale Safetensors mit Größe in GB zur Auswahl. Fehlende/defekte Dateien sind gesperrt; Ausführbarkeit wird am ausgewählten Modell geprüft. Auswahl allein lädt keine Gewichte und bestätigt keine unterstützte Architektur.
- Prompt und Formular bleiben beim Ansichtswechsel erhalten. Modellwechsel über Auswahl oder Dateiauswahl merkt sich die jeweiligen Parameter und behält den Prompt. Arbeitsstand und bis zu 256 Modellpräferenzen liegen lokal in SQLite.
- **Aufträge** führt Bildgenerierungen und SHA-256-Prüfungen gemeinsam nach Erstellungszeit auf: tatsächlicher Phasenfortschritt, Fehler, Abbruch, unveränderliche Parameter und Öffnen des konkreten Ergebnisses im Studio. Navigation und globale Anzeige berücksichtigen laufende Bilder. Die Historie lässt sich schrittweise erweitern; ältere ungespeicherte Bilder fallen nicht mehr hinter einer 50-Aufträge-Grenze weg.
- Ein gemeinsamer Beenden-Dialog bietet Speichern aller fertigen Bilder, Verwerfen oder Abbrechen und berücksichtigt laufende Bilder, Downloads, Dateiprüfungen sowie ungespeicherte Einstellungen. Abbrechen verändert keine laufende Generierung. Nach Bestätigung wird der Worker zuerst beendet/abgewartet; inzwischen fertig gewordene Bilder werden ebenfalls behandelt. Speicherfehler verhindern den Abschluss.
- **Einstellungen → Studio beim Start**: leere Sitzung ist Standard. Bei Wiederherstellung kann der Bild-Arbeitsstand samt ungespeicherten Ergebnissen ausdrücklich behalten werden. Nach unerwartetem Beenden wird unabhängig davon Recovery angeboten. Keine Fortsetzung unterbrochener Inferenz. Ein vollständig geschriebenes, validiertes PNG wird auch erkannt, wenn der Prozess vor dem finalen Auftragseintrag abstürzte.
- Verwerfen betrifft nur bekannte temporäre Dateien im eigenen UUID-Auftragsordner. Löschabsicht wird vorher persistiert und kann nach einem Fehler wiederholt werden. Keine rekursive Löschung; Galerie, Modelle und unbekannte Benutzerdateien bleiben erhalten. Auftragsmetadaten bleiben im Verlauf. Der eingebettete Website-WebView wird während des Beenden-Dialogs verborgen und bei Abbrechen wieder eingeblendet.

Weiter offen: automatische 7-Tage-Bereinigung und drei geschützte Recovery-Punkte, vollständige Projekt-/Medien-Recovery, Galerie-Dateiverwaltung, Warteschlange für mehrere Bildgenerierungen, Erweiterungen, Benchmarks, 18+-Sperre und weitere Adapter. Bildhistorie wird noch vollständig aus SQLite gelesen; große Bestände benötigen später Datenbank-Pagination/Thumbnails. M2/M3 sind insgesamt weiterhin offen. Konkrete Prüfnachweise stehen separat in [TEST_MATRIX.md](TEST_MATRIX.md).

[Portable ZIP](releases/Local-Studio-0.7.0-hub-portable.zip), [Installer](releases/Local-Studio-0.7.0-hub-setup.exe). Alte App schließen, Programmdateien einschließlich `image-runtime` ersetzen und **Local-Studio-Data behalten**.

---

# Aktueller Stand 0.6.1: weniger falsche Treffer bei der Modellsuche

Die bisherige Vollsuche übernahm Dateiendungen zu großzügig. Dadurch erschienen unter anderem Python-Pfaddateien, übersetzte Vim-Texte, ONNX-Dateien installierter Programme, Bibliothekstests und lokale Testartefakte gemeinsam mit eigenen Modellgewichten.

- Schnell- und Vollsuche überspringen Papierkorb/System Volume Information, Windows-/Program-Files-Verzeichnisse an der Laufwerkswurzel sowie `site-packages`, `dist-packages`, `node_modules`, `.git`, `.svn`, `__pycache__` und `.artifacts`. Übersprungene Bereiche werden mit Grund gezählt/protokolliert. Eine gezielte Ordnersuche bleibt für bewusst ausgewählte Spezialablagen möglich.
- Als PyTorch-Kandidaten gefundene reine Textdateien werden anhand eines begrenzten Dateianfangs ausgeschlossen. Keine Deserialisierung oder Ausführung von Python/Pickle. Es gibt keinen pauschalen Mindestgrößenfilter, der kleine LoRAs oder echte kleine Modelle aussortiert.
- Safetensors erhalten zusätzlich eine konservative Erkennung üblicher Gewichts-/Bias-/LoRA-Schlüssel. Strukturell gültige Tensorcontainer ohne solche Schlüssel bleiben unbestätigte Kandidaten, etwa Trainings-Zwischendaten. Andere Namensschemata bleiben zur Prüfung erreichbar; dies ist keine universelle Architekturvalidierung.
- Die lokale Liste zeigt standardmäßig erkannte Modellformate. Unbestätigte Kandidaten und ausgeblendete alte Treffer sind getrennt auswählbar, mit maximal 50 Karten pro Seite. Bekannte Modelldateien bleiben auch bei späterer Beschädigung/Abwesenheit sichtbar.
- Beim ersten Start wird die bestehende Modellbibliothek anhand der neuen Regeln eingeordnet. Alle vorhandenen Referenzen bleiben gespeichert; kein Modell und keine andere Quelldatei wird gelöscht oder verschoben. Alte Vollsuchen werden am gespeicherten Laufwerkswurzelpfad erkannt. Bewusst gewählte Modellordner bleiben berücksichtigt.

[Portable ZIP](releases/Local-Studio-0.6.1-hub-portable.zip), [Installer](releases/Local-Studio-0.6.1-hub-setup.exe). Portable App schließen, Programmdateien samt `image-runtime` ersetzen und **Local-Studio-Data behalten**. Die Einordnung der alten Liste erfolgt beim nächsten App-Start. [Prüfnachweise](TEST_MATRIX.md). M1/M2 und alle späteren Anforderungen bleiben im dokumentierten Umfang offen.

---

# Aktueller Stand 0.6.0: Schnellsuche und echte lokale SDXL-Bilder

- **Modelle → Lokal gespeichert → Schnellsuche** durchsucht bekannte Modellablagen und HF-Caches, entfernt überlappende Wurzeln und erhält die vorhandene Bibliothek bei Abbruch. Eine eng begrenzte HF-Snapshot-zu-Blob-Dateiverknüpfung wird unterstützt; allgemeine Verzeichnislinks bleiben ausgeschlossen.
- **Im Studio prüfen → Ausführbarkeit prüfen** prüft ein einzelnes SDXL-Safetensors-Modell auf Struktur, UNet/CLIP-L/CLIP-G/VAE, eine unveränderte Bildruntime und NVIDIA/Vulkan. Fehlende Bestandteile werden konkret benannt. Die Vorprüfung verspricht keinen erfolgreichen Modelllauf und keine geklärte Modelllizenz.
- **Studio** führt reale Text-to-Image-Aufträge im separaten, an den App-Prozess gebundenen `sd-cli.exe` aus. Modellbytes werden gehasht und während des Auftrags schreibgeschützt geöffnet. Prompts/Parameter werden als unveränderlicher Auftrag gespeichert; Fortschritt stammt aus Hashbytes und Denoising-Schritten. Abbruch, begrenzte Logs, validierte PNG-Vorschau und unterbrochene Aufträge nach Neustart sind vorhanden.
- **In Galerie speichern** legt eine separate PNG-Datei plus vollständige Auftragsmetadaten im Galeriepfad an. Die erste Galerieansicht zeigt gespeicherte Bilder der letzten 50 Aufträge und liest gespeicherte Kopien unabhängig vom temporären Original. Jede Generierung startet/lädt einen eigenen Worker und beendet ihn anschließend.
- Installer und Portable enthalten die festgelegte, hashgeprüfte Vulkan-Runtime einschließlich Lizenzhinweisen. Kein Modell wird mitgeliefert. Keine Python- oder modellseitige Abhängigkeitsinstallation. Lokale Main-Window-IPC für alle neuen Aktionen; der HF-Website-WebView erhält keine Bild- oder Scanberechtigung.
- Auftragsreihenfolge richtet sich auch nach Neustart nach der Erstellungszeit. Der lokale OAuth-Callback setzt akzeptierte Windows-Verbindungen explizit auf blockierendes Lesen mit Zeitlimit, damit kurz verzögerte Requestbytes nicht vorzeitig als ungültiger Callback behandelt werden.

M1/M2/M3 bleiben teilweise offen: weitere Architekturen/Komponenten, allgemeine Runtime-Verwaltung, unabhängige vollständige Galerie, automatische Entwurfsbereinigung, individuelle Medien-Recovery, 18+-Sperre, lokale Benchmarkverwaltung und breitere Hardware-/Fehlerabnahme. Aktuelle Entwürfe bleiben erhalten; dies wird im Studio ausdrücklich angezeigt. Nur der hier beschriebene SDXL-Einzeldatei-Pfad ist implementiert. [Bedienung und Grenzen](docs/IMAGE_GENERATION.md).

[Installer](releases/Local-Studio-0.6.0-hub-setup.exe), [Portable ZIP](releases/Local-Studio-0.6.0-hub-portable.zip). Beim portablen Update `image-runtime` mit übernehmen und **Local-Studio-Data behalten**. Implementierung und konkrete Verifikation sind getrennt: [TEST_MATRIX.md](TEST_MATRIX.md), [Modellnachweise](MODEL_COMPATIBILITY.md). SPEC und Originalprompt bleiben unverändert.

---

## Historische Implementierungsstände

# Aktueller Stand 0.5.1: Button für vollständige PC-Suche

**Modelle → Lokal gespeichert → Vollständige Suche** startet bewusst die Suche über alle von Windows gemeldeten lokalen Laufwerksbuchstaben. Interne, Wechsel-, optische und RAM-Laufwerke werden berücksichtigt; gemappte Netzlaufwerke ausgeschlossen. Die bisherige gezielte Ordnersuche bleibt verfügbar.

Die Oberfläche zeigt Modus, Laufwerke, bearbeitete Laufwerke, aktuellen Pfad, besuchte Pfade, Funde und übersprungene Pfade. Abbruch verwirft den laufenden Suchlauf und erhält die bisherige Bibliothek. Unzugängliche Orte und Reparse-Points werden übersprungen; bis zu 50 konkrete Hinweise werden aufbewahrt. Originaldateien bleiben am Speicherort. Der neue Command ist ausschließlich für die lokale Hauptansicht erlaubt.

Die Traversierung hält Ordneriteratoren statt ganzer Verzeichnisbäume im Speicher. Die Vollsuche hat keine 100.000-Pfade-Grenze der Ordnersuche; Ressourcenlimits sind 10.000 Funde, 20.000 Dateireferenzen und 128 Unterordnerebenen. Erreichte Grenzen werden ausdrücklich als **Suche unvollständig** dargestellt. Die bestehende begrenzte Format-/Strukturprüfung gilt unverändert; vollständige Suche bezeichnet den Suchbereich, keine vollständige Modellvalidierung.

Schnellsuche, Ersteinrichtungsfrage, Volumes ohne Laufwerksbuchstaben, HF-Cache-Symlinks, Verschieben und Runtime-/Modellvalidierung bleiben offen. [Details](docs/MODEL_IMPORT.md), Verifikation getrennt in [TEST_MATRIX.md](TEST_MATRIX.md).

[Installer](releases/Local-Studio-0.5.1-hub-setup.exe), [Portable ZIP](releases/Local-Studio-0.5.1-hub-portable.zip). SPEC und Originalprompt unverändert.

---

# Aktueller Stand 0.5.0: lokale Modellordner einbinden

- **Modelle → Lokal gespeichert → Modelle vom PC einbinden** durchsucht einen bewusst gewählten lokalen Ordner samt Unterordnern. Originaldateien bleiben unverändert; nur Referenzen und Prüfergebnisse werden lokal in SQLite gespeichert.
- Einträge zeigen vorhandene Dateigröße in GB, Format, Pfad, gegebenenfalls Modellfamilie und erkannte Zusatzkomponenten. Safetensors erhalten eine begrenzte Strukturprüfung. Gewichtsindizes bündeln Teil-Dateien und melden fehlende Teile. GGUF wird am Kopf erkannt; andere unterstützte Dateiendungen bleiben ungeprüfte Kandidaten.
- Wiederholte Suche aktualisiert dieselben Referenzen. Solange die Ansicht offen ist, werden bekannte Pfade regelmäßig auf fehlende oder veränderte Dateien geprüft. **Erneut prüfen** aktualisiert die Strukturprüfung; **Aus Liste entfernen** lässt Originaldateien erhalten.
- Suche im Hintergrund mit Abbruch, sichtbaren Grenzen und übersprungenen Pfaden. Abgebrochene Suchen übernehmen keine neuen Ergebnisse. Keine Modellcode-Ausführung, keine Netzwerkanfrage, keine automatische Abhängigkeitsinstallation. Neue IPC nur für die lokale Hauptansicht.
- Buildskript ergänzt den installierten Windows-SDK-Pfad für den Ressourcencompiler, wenn `rc.exe` im gestarteten Prozess fehlt.

[Prüfumfang und Grenzen](docs/MODEL_IMPORT.md). **Dateistruktur geprüft** bestätigt keine vollständige Runtime, Lizenz oder Ausführbarkeit. M1 bleibt teilweise offen: PC-Schnellsuche/alle Laufwerke, weitere Quellen, sichere Modell-/Runtime-Installation, Verschieben/Reparatur/Updates und private/gated Fälle. M2-Inferenz ist noch nicht implementiert. Der vollständige Umfang von M0–M12 bleibt erhalten.

[Installer](releases/Local-Studio-0.5.0-hub-setup.exe), [Portable ZIP](releases/Local-Studio-0.5.0-hub-portable.zip). Für ein portables Update die App schließen, Programmdateien ersetzen und **Local-Studio-Data behalten**. Installer übernimmt den Windows-App-Modus beim Start wie in 0.4.2.

Verifikation separat in [TEST_MATRIX.md](TEST_MATRIX.md). SPEC.md und Originalprompt bleiben unverändert.

---

# Aktueller Stand 0.4.2: Installer folgt Windows

Inno Setup ersetzt NSIS im regulären Desktop-Build. Setup und Deinstallation wählen beim Start den Windows-App-Modus. Der Build prüft den offiziellen Compiler und den Microsoft-WebView2-Bootstrapper. Portable Ordner und alte NSIS-Installationen werden vor Änderungen erkannt; eine alte NSIS-Installation benötigt den dokumentierten manuellen Wechsel. Keine automatische Datenmigration oder rekursive Datenlöschung.

[Installer-Verhalten, Build und Grenzen](docs/INSTALLER.md). Testnachweise separat in TEST_MATRIX.md. App-Inferenz und signierte automatische Updates bleiben offen.

---

# Aktueller Stand 0.4.1: Modellgrößen in GB

- Suchkarten laden die Gesamtgröße der Dateien der aufgelösten Revision im Hintergrund nach (drei Abrufe pro aktiver Warteschlange). Beschriftung **Repository gesamt**; umfasst auch alternative Varianten. Keine Schätzung aus Parameterzahlen oder HF-Speicherverbrauch einschließlich Historie.
- Details zeigen dieselbe Gesamtgröße. Dateiauswahl, Downloadvorschau und lokale Dateiliste zeigen die Größe ihrer konkreten Dateien in dezimalen GB (1 GB = 1.000.000.000 Bytes); Dateizeilen behalten zusätzlich die feinere bisherige Einheit.
- Fehlende/unvollständige Größen oder fehlgeschlagene Abrufe erscheinen als unbekannt. Kleine positive Dateien erscheinen als **< 0,01 GB**, niemals irreführend als null. Leere Auswahl bleibt null. Lokale Größe bezeichnet die gespeicherte Dateiauswahl laut Download-Metadaten, keine aktuelle Dateisystem-Belegungsmessung.
- Größenabruf verwendet vorhandene HF-Host-/Token-/Antwortgrößengrenzen. Keine Model Card und keine Gewichtsdatei wird dafür geladen. Queued Requests werden bei Ansicht-/Suchwechsel verworfen; bereits laufende Antworten ändern die neue Ansicht nicht. Neuer Command nur für lokale Hauptansicht freigegeben.

[Portable Update](releases/Local-Studio-0.4.1-hub-portable.zip), [Installer](releases/Local-Studio-0.4.1-hub-setup.exe). Programm schließen, drei Programmdateien ersetzen, **Local-Studio-Data behalten**. M1 und Inferenz bleiben im unten dokumentierten Umfang offen.

Prüfergebnisse separat in TEST_MATRIX.md. Originalprompt/SPEC unverändert.

---

# Aktueller Stand 0.4.0: Downloads und lokale Dateiliste

Stand: 17. September 2026. Der Nutzer bestätigt den integrierten App-Login aus 0.3.1 ausdrücklich mit „okay login klappt“. Diese Bestätigung gilt dem echten App-Login; Refresh, Kontowechsel und gesonderte Website-Sitzungspersistenz bleiben eigene Prüffelder.

## Implementiertes Arbeitspaket

- **Modelle → Details**: ausdrückliche Dateiauswahl ohne Vorauswahl, native Downloadvorschau mit exaktem Commit, Größe, konservativem zusätzlichem Speicherbedarf, Lizenz/Zugang und Ziel. Erst **Auswahl herunterladen** startet die Übertragung.
- **Downloads**: echte Bytes/Fortschritt/Geschwindigkeit/Restmenge/abschätzbare Restzeit, Queue, Pause, unterstützte Range-Fortsetzung, Abbruch mit behaltenen Teil-Dateien, Retry, bestätigter Neustart ab Byte 0, Priorität und pausierte Wiederherstellung nach App-Neustart. Beim App-Schließen wird auf laufende Downloads hingewiesen und sauber pausiert.
- **Modelle → Lokal gespeichert**: heruntergeladene Dateiauswahlen mit Quelle, Lizenz/Aufgabe, Commit, Dateien, Ziel und Prüfsummen. Erneute lokale Prüfung erkennt Korruption oder fehlende Dateien. Die Liste behauptet keine Runtime-Vollständigkeit oder Ausführbarkeit.
- Hashprüfung gegen HF-Quellhashes, separate geprüfte Zielkopie und abschließender Rename. Keine fremden Modellskripte/Abhängigkeiten ausgeführt. Tokens nur für den exakten HF-Host, keine Weitergabe an CDNs; keine Tokens/signierten URLs in SQLite. Teil-Dateien bleiben bei Fehler/Abbruch erhalten.

## Verifikation

- Frontend-/Tauri-/NSIS-Build, **34 Rusttests**, **8 Frontendtests** bestanden.
- [Native Prüfung der paketierten EXE](.artifacts/native-1789610509905/report.json): **34/34 bestanden**. Alle bisherigen Core-/HF-/Browser-/OAuth-Prüfungen plus fünf Downloadprüfungen.
- Echte HF-Dateien aus `hf-internal-testing/tiny-random-gpt2`, Commit `71034c5d8bde858ff824298bdedc65515b97d2b9`: `config.json` (807 Bytes, Git-Blob-Prüfung) und `model.safetensors` (453.864 Bytes, SHA-256 `8111d5afb0715dbf5a31396d31432cb56370ba23f6650a035ea0fc8a20b4e500`). Nur Byte-/Downloadtest; kein Inferenzmodell integriert oder ausgeführt.
- Native UI-Vorschau ohne automatische Auswahl, geprüfte Übernahme, lokale Dateiliste, Erkennung einer gleich großen beschädigten Testkopie, Wiederherstellung/erneute Prüfung, ungültige Pfade/verbrauchte Plan-IDs/Duplikate und Persistenz nach Neustart bestanden. Der Website-WebView kann auch `download_list` nicht aufrufen; ACL-Ablehnung nativ bestätigt.
- Kontrollierte HTTP-Tests: Pause mit stabiler Teil-Datei, echte Range-Fortsetzung nach Wiederöffnung, nicht unterstützte Fortsetzung ohne Teilverlust, bestätigter Neustart, Cancel, Hashfehler ohne Veröffentlichung, Recovery und Queue-Priorität. Diese Tests sind vom echten öffentlichen HF-Download klar getrennt.
- Download-Vorschau und lokale Dateiliste anhand nativer Screenshots visuell geprüft; keine Überlappung in der geprüften Größe. Keine vollständige Accessibility-/Fenstergrößenabnahme.
- Ein früher nativer Lauf fand das öffentliche interne HF-Testrepo nicht über den Suchindex; der Test verwendet jetzt die vorhandene Website-zu-Modell-Übergabe. Der fehlgeschlagene Suchlauf wird nicht als bestandener Downloadtest gewertet.
- ZIP-CRC, genau drei Programmdateien, UTF-8-Anleitung, Identität mit der getesteten EXE und Paketprüfsummen bestätigt. Keine Modelle/Secrets/Testsitzungen mitgeliefert. Installer gebaut; Installation/Deinstallation nicht geprüft. Kein vollständiger Rust-Abhängigkeitsaudit.

## Pakete und nächste Grenze

[Portable ZIP](releases/Local-Studio-0.4.0-hub-portable.zip), [EXE](<releases/Local Studio Hub 0.4.0/Local Studio.exe>), [Installer](releases/Local-Studio-0.4.0-hub-setup.exe), [SHA-256](releases/SHA256SUMS-0.4.0.txt). App zum Update schließen, Programmdateien im bisherigen Ordner ersetzen und **Local-Studio-Data behalten**. Bestehende Nutzermodelle und Nutzeranmeldung wurden nicht verändert.

M1 ist weiter offen: PC-Suche/Import, vollständige Runtime-/Komponenten-Erkennung, Modellreparatur, Entfernen/Verschieben/Updates, weitere Quellen und private/gated Downloadfälle benötigen eigene Umsetzung/Tests. Downloads laufen aktuell einzeln; die Dateiliste ist keine vollständige Modellverwaltung. Inferenz und alle späteren M0–M12-Anforderungen bleiben erhalten. Details: [DOWNLOADS.md](docs/DOWNLOADS.md). SPEC und Originalprompt sind unverändert und bytegleich.

---

## Historischer Stand bis 0.3.1

# Aktueller Stand 0.3.1: App-Login im integrierten Browser

Auf ausdrücklichen Nutzerwunsch öffnet **Mit Hugging Face anmelden** jetzt die echte OAuth-Anmeldeseite im integrierten Browser von Local Studio. Ein noch nicht vorhandener WebView startet direkt mit dem Loginziel; ein vorhandener WebView wird dafür wiederverwendet. Abschluss und Abbruch führen zur Kontoansicht zurück. Während der Anmeldung nennt die Oberfläche ausdrücklich die Verbindung des App-Kontos.

PKCE, zufälliger State, temporärer Loopback-Listener, Windows Credential Manager und die strikte lokale WebView-Capability bleiben erhalten. Nur der exakte aktive Callback-Endpunkt darf während der Anmeldung zusätzlich navigiert werden. Abschluss/Abbruch entfernt diese Ausnahme; Website-Cookies und App-Tokens bleiben technisch getrennt. Keine Anmeldedaten werden aus der Website gelesen.

**Nachweise:** Frontend-/Tauri-/NSIS-Build, 8 Frontendtests, 26 Rusttests und [29 native Prüfungen](.artifacts/native-1789609392616/report.json) bestanden. Drei neue native Prüfungen belegen den Button-Wechsel zur echten HF-Passwortseite mit PKCE und verweigerter privilegierter IPC, die Ablehnung eines gefälschten States sowie eine gültige Ablehnungsantwort über den echten WebView-Callback, erneuten Versuch mit frischem State und Abbruch mit geschlossenem Port. Der native Screenshot der HF-Anmeldeseite wurde visuell geprüft. Keine erfolgreiche Kontoanmeldung simuliert.

Die paketierte EXE ist bytegleich mit der geprüften Kopie; ZIP-CRC/Inhalt, Anleitung und Prüfsummen stimmen. [Portable ZIP](releases/Local-Studio-0.3.1-hub-portable.zip), [EXE](<releases/Local Studio Hub 0.3.1/Local Studio.exe>), [Installer](releases/Local-Studio-0.3.1-hub-setup.exe), [SHA-256](releases/SHA256SUMS-0.3.1.txt). Für das Update App schließen, Programmdateien im bisherigen Ordner ersetzen und **Local-Studio-Data behalten**.

**Grenzen:** Den vollständigen internen Login samt echter Zustimmung/Tokenaustausch muss der Nutzer noch abschließen; seine vorherige Bestätigung galt dem externen Browserpfad. Refresh, Drittanbieter-SSO, echte Kontowechsel und Installer-Lebenszyklus sind weiterhin ungeprüft. Der gewünschte eingebettete User-Agent weicht von RFC 8252 §8.12 ab; Sicherheitsabwägung siehe [HUGGING_FACE.md](docs/HUGGING_FACE.md). Die Original-SPEC bleibt unverändert; die neue Nutzeranweisung ist hier als Verhaltensänderung festgehalten. Downloadmanager, lokale Modellverwaltung und Inferenz bleiben offen.

---

## Historischer Stand bis 0.3.0

# Projektstatus

Stand: 17. September 2026, **0.3.0 Core + Hugging Face mit integriertem Website-Browser**. M0 und M1 bleiben teilweise offen; keine KI-Inferenz und keine Modelldownloads. SPEC.md und Originalprompt bleiben bytegleich.

## Neues Ergebnis und Kontobestätigung

- Der Nutzer hat den erfolgreichen App-Login und die Konto-Prüfung bestätigt. Das ist ein Nutzerbericht, keine automatisierte Abnahme von Refresh, Kontowechsel oder privaten/gated Repositories.
- **Hugging Face → Website im Studio** zeigt die echte Website in einem nativen Kind-WebView. Eigener persistenter Profilordner, Navigation/Zurück/Vorwärts/Neuladen, externe HTTPS-Links im Standardbrowser, Übergabe erkannter Modellseiten an die bestehende Modellansicht.
- App-OAuth und Website-Login sind getrennt. Keine Token-/Cookie-Übertragung. Die Website hat keine privilegierten App-Capabilities. Website-Dateidownloads bleiben bis zum Downloadmanager deaktiviert.

## Verifikation 0.3.0

- Frontend-/Tauri-/NSIS-Build erfolgreich; **25 Rusttests und 8 Frontendtests bestanden**.
- [Native Prüfung der paketierten EXE](.artifacts/native-1789608618032/report.json): **26/26 bestanden**. 15 Core-Prüfungen, sechs reale öffentliche HF-/Kontostatus-Prüfungen, fünf Browser-Prüfungen. Isolierte Profile; keine Nutzermodelle oder Medien verwendet.
- Browser-Nachweise: echte HF-Website gerendert, vier privilegierte IPC-Aufrufe aus der Website tatsächlich durch ACL abgewiesen, externe Adresse in der Adressleiste abgewiesen, echte Modell-Details aus Website-Übergabe, Verbergen/Wiederöffnen und veraltete Owner-Bereinigung geprüft, Bounds bei UI-Zoom passend, synthetischer Cookie nach Neustart vorhanden bei weiterhin getrenntem App-Kontostatus.
- Hauptansicht und Website wurden im vorangegangenen Browserlauf separat visuell geprüft; CDP bildet native Kind-WebViews nicht im Screenshot der Hauptansicht ab. Keine vollständige Accessibility-/Fenstergrößenabnahme.
- Ein früher Gesamtlauf scheiterte an einer Testannahme: Der bereits angemeldete Standardbrowser schloss OAuth schneller ab als die Portprüfung. Die ausschließlich im isolierten Testprofil entstandene Anmeldung wurde wieder gelöscht. Der Systembrowser-Login-Test ist jetzt separat opt-in; der finale öffentliche API-Lauf verwendet ihn nicht. Historische Callback-/Abbruchnachweise aus 0.2.1 bleiben dokumentiert.
- Paket-CRC, genau drei Programmdateien, UTF-8-Anleitung, EXE-Identität und SHA-256 geprüft. Keine Profile/Secrets im ZIP. Installer gebaut, Installation/Deinstallation weiterhin ungeprüft; kein vollständiger Rust-Abhängigkeitsaudit.

## Aktuelle Pakete

[Portable ZIP](releases/Local-Studio-0.3.0-hub-portable.zip), [Direktstart](<releases/Local Studio Hub 0.3.0/Local Studio.exe>), [Windows-Setup](releases/Local-Studio-0.3.0-hub-setup.exe), [Prüfsummen](releases/SHA256SUMS-0.3.0.txt).

Für ein Update App schließen, die drei Programmdateien im bisherigen Ordner ersetzen und **Local-Studio-Data behalten**. Die bestehende Nutzerversion und deren Anmeldung wurden nicht verändert.

## Weiter offen

Echte Website-Anmeldung und deren Neustartpersistenz wurden nicht mit einem Konto getestet; der Cookie-Test belegt nur die Persistenzmechanik. Refresh, echter Kontowechsel, private/gated Zugriffe und erfolgreicher manueller Token-Login bleiben gesonderte Tests. Nächstes M1-Arbeitspaket: Downloadmanager und lokale Modellverwaltung. Alle weiteren Anforderungen aus M0–M12 bleiben in PLAN.md erhalten.

---

## Historischer Stand 0.2.1


Stand: 17. September 2026, **0.2.1 Core + Hugging Face**. M0 bleibt teilweise offen; der erste M1-Pfad für Suche, Modell-Details und Kontoanbindung ist implementiert. M1 ist insgesamt nicht abgenommen. SPEC.md und Originalprompt sind unverändert und bytegleich.

## Aktuelles Ergebnis 0.2.1

- Unter **Modelle**: echte Hugging-Face-Suche, Aufgaben-/Sortierfilter, Pagination, Repo-Metadaten, Lizenz-/Zugangshinweise, exakte Commit-Auflösung, Dateiliste mit bekannten Größen/Hashes und Model Card als sicherer Originaltext.
- Unter **Hugging Face**: Kontoanzeige, erweiterter Token-Anmeldepfad mit echter Online-Validierung, Windows-Anmeldespeicher, lokale Abmeldung und erneute Konto-Prüfung. Der native Testspeicher ist vom Nutzerprofil getrennt.
- OAuth-Codepfad mit Public Client, PKCE, zufälligem State, temporärem Loopback-Callback, Abbruch, Timeout und Refresh ist implementiert. **Browserlogin ist aktiviert.** Nach ausdrücklichem „ja“ wurde Local Studio einmalig bei Hugging Face registriert: Client-ID `322a729f-1375-4456-8b0e-d3dbea8b8d31`, Scope `openid profile read-repos`, Authentifizierung `none`, kein Client-Geheimnis. [Registrierungsdaten](docs/huggingface-oauth-client.json). Die zuvor abgelehnte Registrierung ist damit abgeschlossen.
- Keine Modelle heruntergeladen, installiert oder ausgeführt. Der Ausführbarkeitsfilter zeigt korrekt keine kompatiblen Modelle. Website-Links öffnen den Standardbrowser; der geforderte eingebettete Website-WebView bleibt offen.

## Nachweise 0.2.1

- Frontend-/Tauri-/NSIS-Build erfolgreich; **21 Rusttests**, **8 Frontendtests** bestanden.
- [Native Release-Prüfung](.artifacts/native-1789607515635/report.json): **22/22 bestanden**, an einer isolierten Kopie der tatsächlich paketierten EXE. Alle bisherigen 15 Core-Prüfungen plus sieben HF-Prüfungen.
- Echte HF-API: 40 unterschiedliche Suchtreffer über zwei Seiten, Aufgabenfilter für Spracherkennung, Modell `openai-community/gpt2` auf Commit `607a30d783dfa663caf39e06633721c8d4cfcd7e`, MIT-Lizenz, bekannte Dateigrößen und Model Card. Fehlende Revision und falscher Token abgewiesen. Keine Testtokens in SQLite oder Logs. Kein erfolgreicher Login simuliert.
- Windows Credential Manager: reale Speicherung/Wiederöffnung/Löschung eines synthetischen Credentials in separatem Testprofil. Lokaler HTTP-Callback nimmt passende Antworten an und weist gefälschte States/Hosts, Duplikate und falsche Methoden ab. Test für späten Login nach Abbruch, HTTPS-Redirect-Verweigerung, Antwortgrenzen und geheimnisfreie Fehler bestanden.
- Screenshots 05/06/07 des vorangegangenen 0.2.0-Laufs wurden visuell geprüft; das Layout blieb in 0.2.1 unverändert: Konto-/Such-/Dateiansicht lesbar, keine Überlappung in der geprüften Fenstergröße. Noch keine vollständige Accessibility-/Layoutabnahme.
- In der 0.2.0-Entwicklung scheiterte ein früher Lauf am Testvergleich von Playwright-Fehlern; ein weiterer fand beim Pfadtest eine andere geöffnete Ansicht vor. Testvergleich und explizite Navigation wurden korrigiert; diese Läufe gelten nicht als bestandene Produktprüfungen. Ein beim Bearbeiten entstandener UTF-8-Fehler wurde vor dem finalen Build behoben; der originale Hash-Referenzwert ist wieder bestätigt.
- `npm audit`: keine bekannten JavaScript-Schwachstellen. Vollständiger Rust-Abhängigkeitsaudit und Installer-Installation/-Deinstallation bleiben offen.

## Pakete 0.2.1

- [Portable ZIP](releases/Local-Studio-0.2.1-hub-portable.zip): 5.165.626 Bytes, SHA-256 `3187bc96b281ca4b15790758f245096695cd975715df265298f8e81eb25fe9b9`.
- [Windows-Setup](releases/Local-Studio-0.2.1-hub-setup.exe): 3.908.458 Bytes, SHA-256 `582f371370970ae828d7bece359e3a435fe69a7d579eb37e1bbb6e8a6a0ff1f0`.
- [Direktstart](<releases/Local Studio Hub 0.2.1/Local Studio.exe>) und [Prüfsummendatei](releases/SHA256SUMS-0.2.1.txt). ZIP-CRC, genau drei Programmdateien, UTF-8-Anleitung und EXE-Identität geprüft. Keine Profile oder Credentials im Paket.
- Update: bisherige App schließen, drei Programmdateien im bisherigen Ordner ersetzen, **Local-Studio-Data behalten**. Laufende Nutzerversionen wurden nicht beendet oder überschrieben.

## Nächste Schritte und Grenzen

Die Registrierung und das neue Paket sind abgeschlossen. Als nächsten Kontotest in 0.2.1 unter Hugging Face auf „Mit Hugging Face anmelden“ klicken und den Login/Zustimmung im Standardbrowser selbst abschließen. Der automatisierte Testlogin wurde abgebrochen und verwendet ein separates Profil. Positive Token-/OAuth-Anmeldung, echter Kontowechsel, Token-Erneuerung und gated/private Zugriffe sind noch nicht Ende-zu-Ende bestätigt. Keine Zugangsdaten im Chat anfordern.

Der native Test belegt den erfolgreichen Windows-Browseraufruf, einen während des Logins aktiven Loopback-Port, die Ablehnung eines gefälschten Callbacks und das Schließen des Ports bei Abbruch. Ein [anonymer Provider-Check](.artifacts/oauth-provider-0.2.1.json) belegt HTTP 302 zur HF-Loginseite und dort HTTP 200. Die Browsersteuerung war technisch nicht erreichbar; eine visuelle Prüfung der externen Seite wird daher nicht behauptet.

Danach Downloadmanager und lokale Modellverwaltung gemäß M1. Einzelpfade, Shortcut-Konfiguration und übrige offene M0-Anforderungen bleiben erhalten. Das komplette M0–M12-Ziel bleibt in PLAN.md und SPEC.md bestehen. Details der neuen Grenze: [HUGGING_FACE.md](docs/HUGGING_FACE.md).

---

# Historischer Stand 0.1.1 (nachfolgend unveränderte frühere Nachweise)

Stand: 17. September 2026, Core 0.1.1. Der erste M0-Core-Pfad ist implementiert und auf Windows nativ geprüft. M0 bleibt insgesamt teilweise offen; M1–M12 sind nicht abgenommen. Die vollständige Spezifikation wurde unverändert aus `prompt` nach `SPEC.md` übernommen; SHA-256 beider Dateien: `2e3232ef5a607123326d3732679e28a5758106a5d8db61a7420b2e47b71d4bdd`.

## Ergebnis dieses Arbeitspakets

Eine echte Windows-Anwendung mit Tauri 2, React/TypeScript, Rust und SQLite startet und bietet Einrichtung, Einstellungen, Hardwareinventar und Datei-Hashjobs. Der Hashjob läuft in einem eigenen Prozess, meldet tatsächlichen Fortschritt und unterstützt Abbruch. Einstellungen und Jobs bleiben über Neustarts erhalten; ein harter Abbruch wird als Recovery-Fall erkannt. Es wurden keine KI-Modelle heruntergeladen, integriert oder als kompatibel getestet.

| Bereich | Geplant | Implementierung | Prüfung |
| --- | --- | --- | --- |
| Vollständige SPEC und Meilensteine | Ja | Vorhanden | SPEC bytegleich mit Quelle per SHA-256 geprüft |
| Typisierter IPC-Vertrag | Ja | Rust und `src/types.ts` | Native Einrichtung, Settings und Jobbefehle im E2E geprüft |
| Windows-App und lokale Oberfläche | Ja | Implementierter Core-Pfad | Frontend-/Tauri-/NSIS-Build 0.1.1; 15/15 native Release-Prüfungen bestanden |
| SQLite-Einstellungen, Sprache, Theme, Akzent, Skalierung | Ja | Implementiert | DE/EN/Theme, Zoom/Reset, ungültiges Speichern und Neustartpersistenz nativ bestanden; neue Regression für konkurrierendes Speichern/Zoom und Schließen während Speicherung/Pfadaktualisierung bestanden |
| Datenstamm und abgeleitete Unterordner | Ja | Implementiert; Einzelpfade noch offen | Rusttests für Speicherbaum/Reparatur; native Einrichtung und Stammwechsel bei erhaltenem Originalordner/stabiler DB geprüft |
| CPU/RAM/GPU/VRAM/Laufwerksinventar | Ja | Implementiert | Windows 11, Ryzen 9 9950X3D und RTX 4080 nativ erkannt; unbekannte VRAM-Werte als unbekannt |
| Hintergrund-Hashjob, Status, Abbruch, Fehler | Ja | Eigener Prozess, Queue, Abbruch, Timeout, Fehler; alle aktiven Jobs bleiben sichtbar | Echter SHA-256 gegen Referenz; fehlende Datei abgewiesen; wartender und laufender Job abgebrochen; Ergebnis in UI; zwei neue Rusttests für Listenbegrenzung und Sortierung |
| Sessionmarker, unterbrochene Jobs, Logs | Ja | Implementiert | Sauberer Neustart und Crash-Recovery geprüft; keine vorgetäuschte Fortsetzung |
| Vollständige M0-Anforderungen | Ja | Teilumfang offen | Nicht vollständig abgenommen |
| Modelle, Downloadmanager und Hugging-Face-Login | Ja | Nicht implementiert | Nicht getestet |
| Bild/Video/Audio, Galerie/Projekte, Assistent/Analyse, Workflows | Ja | Nicht implementiert | Nicht getestet |
| 18+-Sperre und App-Updates | Ja | Nicht implementiert | Nicht getestet |
| Release-Installer/portable Ausgabe | Ja | Release-EXE und NSIS-Installer gebaut; portable Core-Verpackung | Release-EXE mit portable Marker nativ geprüft; ZIP-Inhalt/CRC/EXE-Identität geprüft; Installer nicht installiert/deinstalliert |

## Korrekturen und Nachweise für 0.1.1

Version 0.1.1 behebt zwei konkrete Zuverlässigkeitsfehler: Ältere aktive Aufträge bleiben auch bei mehr als 250 Einträgen sichtbar; nur abgeschlossene Historie wird auf 250 begrenzt. Während manuellem Speichern werden weitere Einstellungsänderungen und Zoom gesperrt, damit kein veralteter Stand gerade gespeicherte Einstellungen überschreibt. Das Schließen wartet außerdem auf die Speicherung und die Aktualisierung der Speicherpfade. Der Button heißt nun „Prüfsumme berechnen“; er berechnet SHA-256 und ist kein Virenscan oder Modell-Sicherheitscheck.

- `npm run build` und Tauri-/NSIS-Build 0.1.1: erfolgreich.
- `npm test`: 8/8 Frontendtests bestanden.
- Rusttests über `scripts/desktop.ps1 test` / `cargo test --manifest-path src-tauri/Cargo.toml`: 12/12 bestanden. Zwei neue Datenbanktests prüfen unter anderem 301 aktive plus 300 abgeschlossene Jobs, erhaltene aktive IDs/Abbruchfähigkeit, die Begrenzung der Historie und stabile Sortierung.
- [Release-E2E 0.1.1](.artifacts/native-1789605849765/report.json): 15/15 bestanden. Die paketierte EXE wurde als Kopie mit portable Marker, eigener Datenbank und eigenem WebView-Profil geprüft. Neu sind verzögertes Speichern mit konkurrierendem Zoom sowie Schließen während echter Speicherung und verzögerter Pfadaktualisierung, einschließlich Neustartpersistenz.
- [Reproduktion am alten 0.1.0-Release](.artifacts/native-1789605675623/report.json): Der gezielt verzögerte echte IPC-Transport reproduziert den Einstellungsverlust (`dark` statt gespeichertem `light`). Backenddaten werden nicht simuliert. Ein vorausgehender Testharness-Timeout zählt nicht als Produktfehler.
- Das portable ZIP enthält genau drei Programmdateien mit gültiger CRC, bytegleicher getesteter EXE und UTF-8-Anleitung für 0.1.1. Beide Paketprüfsummen stimmen mit `SHA256SUMS-0.1.1.txt` überein.
- Keine unbehandelten Frontend-Laufzeitfehler im nativen Test. Screenshot 04 des neuen Release-Laufs wurde visuell geprüft: die Beschriftung „Calculate checksum“ ist ohne Überlappung lesbar. Eine vollständige UI-/Accessibility-Abnahme bleibt offen.
- Der NSIS-Installer ist gebaut; Installation und Deinstallation sind weiterhin ungetestet.

Die [begrenzte Sicherheitsprüfung](docs/SECURITY_REVIEW.md) hält Umfang und Grenzen fest. Im geprüften Core wurde kein hoher oder kritischer Sicherheitsfehler bestätigt. `npm audit` meldete am 17. September 2026 keine bekannten JavaScript-Abhängigkeitsschwachstellen. Ein vollständiger Rust-Abhängigkeitsaudit wurde nicht durchgeführt. Hugging-Face-Login und KI-Funktionen sind weiterhin nicht implementiert.

## Historische Nachweise für 0.1.0

- `npm run build`: erfolgreich; Produktions-Frontend gebaut.
- `npm test`: 8 Frontendtests bestanden.
- `cargo test --manifest-path src-tauri/Cargo.toml`: 10 Rusttests bestanden, einschließlich Single-Instance-Sperre und Reparatur eines nicht verfügbaren Datenstamms.
- [Debug-E2E](.artifacts/native-1789604766537/report.json): 11/11 erfolgreich. [Release-E2E](.artifacts/native-1789604938456/report.json): 13/13 erfolgreich am 17. September 2026; zusätzlich Tastaturzoom/Reset und Datenstammwechsel mit erhaltenem Originalverzeichnis und stabiler Datenbank. Die tatsächliche Release-EXE lief als Kopie in einem isolierten Ordner mit `portable.marker`. Beide Berichte enthalten Hardware und den tatsächlich berechneten Referenzhash.
- Tauri-Release-Build und NSIS-Erstellung erfolgreich: `src-tauri/target/release/local-studio.exe` und `src-tauri/target/release/bundle/nsis/Local Studio_0.1.0_x64-setup.exe`. Der Installer wurde nicht installiert oder deinstalliert.
- Einrichtung und Einstellungen wurden anhand nativer Screenshots visuell geprüft; kein Überlauf in den geprüften Ansichten. Im E2E keine unbehandelten Frontend-Laufzeitfehler.

Die statische Backendprüfung führte zu Korrekturen: exklusiver Sessionlock vor DB-Öffnung, feste absolute NVIDIA-Probewege, serialisierter Jobstart/Abbruch, Dateiprüfung außerhalb des Worker-Locks, asynchrone native I/O-Commands, Worker-Bereinigung bei Fehlern und reparierbarer Start trotz fehlendem Datenstamm.

## Core 0.1.1 zum Ausprobieren

- [Portable ZIP](releases/Local-Studio-0.1.1-core-portable.zip), 3.784.957 Bytes: enthält ausschließlich `Local Studio.exe`, `portable.marker` und `LIESMICH.txt`. CRC-Prüfung erfolgreich; eingebettete EXE bytegleich mit der getesteten Release-EXE; UTF-8-Anleitung geprüft.
- [NSIS-Setup](releases/Local-Studio-0.1.1-core-setup.exe), 2.864.161 Bytes: erfolgreich gebaut; Installation und Deinstallation wurden nicht durchgeführt.
- [SHA-256-Prüfsummen](releases/SHA256SUMS-0.1.1.txt) für beide Pakete. Entpackter Direktstart: [Local Studio.exe](<releases/Local Studio Core 0.1.1/Local Studio.exe>).

Die vorhandene laufende 0.1.0-Anwendung und ihre Daten wurden nicht verändert. Zum Aktualisieren einer bestehenden portablen Kopie die Anwendung schließen und die drei Dateien aus dem ZIP im bisherigen Programmordner ersetzen; den Ordner `Local-Studio-Data` erhalten. Der separate Direktstartordner von 0.1.1 verwendet eine eigene portable Konfiguration.

Dies sind frühe Core-Builds ohne KI-Modelle. Die portable Anwendung benötigt Windows x64 mit WebView2 und einen beschreibbaren entpackten Ordner.

## Offene Grenzen und nächster Schritt

Der IPC-Vertrag umfasst noch keine Modelladapter, Inferenz, Downloadjobs, Projektcontainer oder Medieneditoren. Der Datei-Hashjob beweist diese Fähigkeiten nicht. `StoragePaths` beschreibt abgeleitete Verzeichnisse; freie Einzelpfadkonfiguration, frei belegbare Shortcuts mit Konflikterkennung sowie vollständige Einrichtung mit Hugging Face, Modellscan und Assistentenmodell bleiben offen. Undo- und Aufbewahrungswerte sind Einstellungen für spätere Funktionen; tatsächliche Medien-Undo-/Bereinigungsabläufe fehlen noch.

Die Recovery-Grundlage erkennt unterbrochene Jobs. Wiederherstellung von Ebenen, Medien, Prompts oder Timelinezuständen, periodische Recovery-Punkte und deren Schutzregeln sind noch nicht implementiert. Große Modelljobs, Offline-Inferenz, vollständige Ressourcenverwaltung, Accessibility-Abnahme und M12-Distribution sind nicht durch die Core-Tests abgedeckt.

Als Nächstes stehen die noch offenen M0-Punkte und anschließend M1 gemäß `PLAN.md` an. Die Core-Pakete sind erstellt und das portable Archiv ist geprüft. Installer-Installation/-Deinstallation, signierte Updates und vollständige M12-Abnahme bleiben offen. Es liegt derzeit keine dokumentierte Nutzerentscheidung als Blockade vor.

## 2026-09-19 – Downloadübersicht in der Menüleiste (Quellstand nach 0.28.0)
- Download-Symbol neben den Menüs öffnet ein kompaktes, deckendes Fenster mit allen aktiven Modell-Downloads und einem laufenden App-Update; abgeschlossene/pausierte Vorgänge und reine lokale Prüfaufträge werden nicht als laufende Downloads gezeigt.
- Fortschritt, Datenmenge, Geschwindigkeit und ungefähre Restzeit; Warteschlange, Prüfung und Übernahme haben eigene Statusangaben ohne erfundene Restzeiten. Updategeschwindigkeit wird aus tatsächlichen Byte-Differenzen zwischen Statusabfragen berechnet.
- Abfragen laufen nur bei geöffneter Übersicht, ohne Überlappung; verspätete Antworten nach Schließen/Privacy-Neumount werden verworfen. Fehler werden angezeigt und automatisch erneut abgefragt.
- Escape, Schließen, erneuter Symbolklick und Außenklick schließen die Übersicht; „Alle Downloads“ öffnet die bestehende Verwaltung. Bestehende modale Dialoge werden nicht überlagert. Kein neuer Installer/Release erstellt.

## 2026-09-26 – Kompakte Haupt- und Create-Navigation

- Die Hauptnavigation liegt als schmale, zentrierte Leiste am oberen Fensterrand. `Chat`, `Create`, Galerie und Modelle bilden die primären Arbeitsbereiche; Hugging Face, Downloads, Aufträge und Einstellungen bleiben rechts direkt erreichbar.
- Das App-Logo links öffnet die Startseite. Der vorhandene Kompaktmodus reduziert bei wenig Platz automatisch Logo- und Aktionsbeschriftungen, während die zentralen Arbeitsbereiche sichtbar bleiben.
- `Create` öffnet eine zweite, kontextbezogene Werkzeugleiste für Bild erstellen, Bild bearbeiten, Video bearbeiten und GIF erstellen. Die vorhandenen vier Studios und ihre Zustände werden weiterverwendet; es wurden keine funktionslosen Einträge ergänzt.
- Die frühere Breadcrumb-Leiste und der doppelte Studio-Umschalter im Seiteninhalt wurden entfernt, damit mehr Höhe für Canvas und Editoren verfügbar ist.
- Tastaturwechsel zwischen den Create-Werkzeugen mit Pfeiltasten sowie Pos1/Ende bleibt erhalten. Kein neuer Installer oder Release wurde für diese reine Quelländerung erstellt.

## 2026-09-26 – ComfyUI-Einrichtung in Local Studio

- Der Einrichtungsdialog lädt die portable Windows-Version jetzt innerhalb von Local Studio herunter und installiert sie in den lokalen App-Daten. Zur Auswahl stehen die vier offiziellen Release-Pakete für NVIDIA, NVIDIA CUDA 12.6, AMD und Intel.
- Local Studio liest Paketname, Größe und SHA-256-Prüfsumme aus dem offiziellen GitHub-Release, erlaubt nur die erwarteten GitHub-Auslieferungsserver und übernimmt das Paket erst nach erfolgreicher Hashprüfung. Archivpfade, Reparse Points und die erwartete ComfyUI-Verzeichnisstruktur werden vor der Einrichtung geprüft. Custom Nodes und weitere Modellabhängigkeiten werden nicht installiert.
- Download, Prüfung und Installation erscheinen mit echtem Bytefortschritt, Geschwindigkeit und Phase im vorhandenen Download-Menü. Nach erfolgreicher Installation wird der neue Pfad automatisch als ComfyUI-Engine gespeichert und der bereits vorhandene lokale Startpfad einmal ausgeführt.
- „Nach Installation suchen“ prüft typische lokale Verzeichnisse sowie eine begrenzte Suche in Benutzerordnern. Die manuelle Ordnerwahl bleibt für abweichende Installationsorte vorhanden. Die automatische schnelle Erkennung beim Programmstart bleibt aktiv.
- Windows-Release-EXE, Inno-Installer, portables Archiv, Prüfsummen und signierte Update-Metadaten wurden als Version 0.33.0 erzeugt und bytegenau geprüft. Ein vollständiger Download des rund 1,5–1,9 GB großen ComfyUI-Pakets und die anschließende reale Inferenz wurden in diesem Arbeitspaket nicht ausgeführt.

## 2026-09-27 – Modellquellen-Navigation und Civitai-Konto

- Die Modellbibliothek verwendet direkt unter der Hauptnavigation dieselbe kontextbezogene Leiste wie das Studio. `Lokal gespeichert`, `Hugging Face` und `Civitai` sind per Maus sowie Pfeiltasten, Pos1 und Ende erreichbar; die gewählte Quelle bleibt innerhalb der Sitzung erhalten.
- Civitai hat jetzt eine Konto- und Websitefläche im gleichen visuellen System wie Hugging Face. `Mit Civitai anmelden` öffnet die echte Civitai-Anmeldung im integrierten, dauerhaft getrennten Browserprofil. Die öffentliche Modellsuche funktioniert weiterhin ohne Konto.
- Die Civitai-Suche verwendet schnelle Typ-Schaltflächen für Checkpoints, LoRAs, VAEs, ControlNet, Upscaler und Embeddings. Ergebnisse zeigen Typ, Basisfamilie, Ersteller, Tags, Downloads und Bewertung; Detail-, Dateiprüfungs- und Downloadabläufe bleiben erhalten.
- Der gemeinsam verwendete Civitai-/Danbooru-WebView schneidet seine native Fläche beim Scrollen an den sichtbaren Fensterbereich, blendet sie außerhalb aus und stellt sie ohne Navigationsverlust wieder her. Offizielle Civitai-Authentifizierungs-Subdomains sind zugelassen; HTTP, Zugangsdaten in URLs und ähnlich aussehende Fremddomains bleiben gesperrt.
- Die Website-Sitzung wird bewusst nicht als App-API-Schlüssel ausgegeben oder in Downloadaufträgen gespeichert. Private oder anderweitig kontogebundene API-Downloads sind damit nicht als unterstützt ausgewiesen.
- Version 0.36.18 wurde als optimierte Windows-EXE, Installer und portables Archiv gebaut und unter `ScopeBotlul/Local-Studio` veröffentlicht. Paketbytes, 80 erlaubte Archivdateien, 77 Runtime-Dateien, Prüfsummen und signierte Update-Metadaten sind lokal sowie nach vollständigem öffentlichen Rückdownload verifiziert.

## 2026-09-27 – Rule34-Tagimport

- `Tags importieren` im Bildstudio bietet Rule34 jetzt als echte zweite Browserquelle neben Danbooru. Ein einzelner Post kann vollständig im integrierten Browser geöffnet und mit `Tags übernehmen` eingelesen werden.
- Die Tags werden direkt aus der bereits geladenen Post-Seite gelesen, nach den vorhandenen Kategorien gruppiert und anschließend durch denselben lokalen Tag-Parser wie eingefügte Listen verarbeitet. Es gibt keinen zusätzlichen HTML-Abruf und keine Speicherung von Website-Zugangsdaten oder API-Schlüsseln.
- Der neue typisierte IPC-Befehl akzeptiert ausschließlich exakte Rule34-Post-URLs über HTTPS, gleicht die angeforderte ID mit der tatsächlich geöffneten Child-WebView-Seite ab und begrenzt Anzahl, Länge und Gesamtgröße der übernommenen Tags.
- Das manuelle Einfügen von Taglisten sowie der Danbooru-Import bleiben erhalten. Version 0.36.19 wurde als Windows-Installer und portables Archiv unter `ScopeBotlul/Local-Studio` veröffentlicht; die öffentlichen Downloads, Prüfsummen und signierten Update-Metadaten wurden vollständig zurückgeladen und verifiziert.

## 2026-09-27 – Galerie-Speicherziel repariert

- Die lokale Diagnose zeigte vier zuletzt fertiggestellte, gültige temporäre PNG-Ergebnisse ohne neuen Galerieeintrag. Der Speicherweg scheiterte damit vor dem Kopieren in die Galerie; die persönlichen Bilder wurden nicht verändert.
- Das Studio merkt sich den geöffneten Galerie-Unterordner in der Sitzung. Existiert dieses Ziel später nicht mehr oder wird es als unsicherer Pfad abgewiesen, setzt `In Galerie speichern` den Zielordner jetzt auf die Galerie-Wurzel zurück und wiederholt den Vorgang genau einmal.
- Andere Fehler werden nicht automatisch wiederholt. Dadurch bleiben echte Schreib-, Bild- oder Datenbankprobleme sichtbar.
- Version 0.36.20 wurde als Installer, portables Archiv und signierte Update-Metadaten unter `ScopeBotlul/Local-Studio` veröffentlicht. Beide Pakete wurden vollständig öffentlich zurückgeladen und gegen Größen und SHA-256-Prüfsummen geprüft.

## 2026-09-27 – Bilder ohne Einzelordner in der Galerie speichern

- `In Galerie speichern` legt ein erzeugtes Bild unmittelbar im gewählten Galerieordner ab. Der eindeutige Dateiname `Local-Studio-<UUID>.png` verhindert Kollisionen, ohne pro Bild einen Ordner mit `image.png` und Metadaten anzulegen.
- Herkunft, Prompt und Modellbezug bleiben über die bestehende lokale Galerie-Datenbank und die gespeicherte Auftragsbindung erhalten. Bereits vorhandene ältere Galerieordner werden nicht verändert.

## 2026-09-27 – Blockierte obere Menüleiste

- Die Ursache war eine native Child-WebView-Fläche: Beim Scrollen begrenzte der gemeinsame Civitai-/Danbooru-/Rule34-Browser seine Oberkante auf Fensterkoordinate `0`. Da native Child-WebViews über dem React-Inhalt liegen, konnte die unsichtbar gewordene Fläche Klicks auf der weiterhin sichtbaren 36-Pixel-Menüleiste abfangen.
- Beide integrierten Browsersysteme schneiden ihre Flächen jetzt am echten `.window-content`-Rechteck ab und blenden zu kleine oder vollständig herausgescrollte Flächen aus. Das gilt auch für Hugging Face, dessen bisherige Offscreen-Behandlung eine alte native Position stehen lassen konnte.
- Rust verweigert für beide Browsercontroller jede Position oberhalb von 36 Pixeln. Die Menüöffnung erlaubt nach zehn Sekunden einen neuen Versuch, falls ein nativer Popup-Aufruf wider Erwarten nicht zurückkehrt.
- Version 0.36.21 wurde als Installer, portables Archiv und signierte Update-Metadaten unter `ScopeBotlul/Local-Studio` veröffentlicht. Beide Pakete wurden vollständig öffentlich zurückgeladen und gegen Größen, SHA-256-Prüfsummen und Signatur geprüft.

## 2026-09-27 – Studio-Galerie: Vorschauraster und Ordner

- Die rechte Studio-Galerie verwendet jetzt ein gemeinsames quadratisches Raster für Ordner und Medien. Ordnerkacheln haben damit dieselbe Größe wie Bildvorschauen und öffnen den jeweiligen Ordner direkt.
- Die Vorschau-Komponente erhält im Studio nun ihre erforderliche Positionierung und Größe; geladene Bildminiaturen füllen die Kachel zuverlässig aus. Der Ladevorgang und die bereits vorhandene lokale Thumbnail-Queue bleiben unverändert.
- Im Studio kann direkt ein Ordnername eingegeben und ein neuer Unterordner angelegt werden. Ungültige Namen und bestehende Namen werden weiterhin vom bestehenden sicheren Galerie-IPC abgewiesen.

## 2026-09-27 – Dynamisches Windows-App-Icon

- Das Akzent-Icon wird nun über Tauri sowohl am Hauptfenster als auch am Infobereich-Icon gesetzt. Dadurch aktualisiert Windows auch das für den gruppierten Taskleistenbutton verwendete Fensterklassen-Icon, statt nur eine Fenster-Nachricht zu erhalten.
- Bei aktivierter Windows-Akzentfarbe wird das Icon beim Start und bei der laufenden Akzentabfrage mit derselben Systemfarbe neu gesetzt. Zuvor änderte sich in diesem Modus nur das CSS.

## 2026-09-27 – Download- und Benachrichtigungsfenster an Menüleiste ausrichten

- Downloadübersicht und Benachrichtigungsfenster beginnen jetzt am oberen Rand des App-Inhalts direkt unter der Windows-Menüleiste. Der frühere zusätzliche 44-Pixel-Abstand ließ beide erst unter der Hauptnavigation erscheinen.
- Die gemeinsame Skalierung und die vorhandene Tastatur-/Außenklick-Behandlung bleiben unverändert.

## 2026-09-27 – Einheitliche Akzentfarbe für Titelleisten- und Windows-Icon

- Die wirksame Akzentfarbe wird jetzt beim App-Start zentral gesetzt. Das fest platzierte Logo links in der eigenen Titelleiste und das dynamische Windows-/Taskleisten-Icon erhalten damit dieselbe konfigurierte Farbe.
- Ist „Windows-Akzentfarbe verwenden“ aktiv, wird die Systemfarbe zentral in CSS und für das Windows-Icon aktualisiert. Die bisherige doppelte Aktualisierung nur innerhalb der Einstellungen wurde entfernt.

## 2026-09-27 – Studio-Kategorien fuer Video und Programmieren

- Der eigenstaendige Chat-Einstieg wurde aus der Hauptnavigation entfernt.
- Das Studio hat nun die Kategorien `Video erstellen` und `Programmieren`. Beide zeigen bewusst nur einen WIP-Hinweis; es werden keine simulierten Video- oder Coding-Funktionen angeboten.

## 2026-09-27 – Release 0.36.26 vorbereitet

- Portable Archiv und Windows-Installer wurden fuer 0.36.26 erzeugt. Die portable Anleitung verwendet nun die aktuelle Release-Version statt einer fest eingebauten alten Versionsnummer.
- Die signierte Update-Beschreibung nennt die beiden neuen WIP-Studio-Bereiche und stellt sie nicht als fertige KI-Video- oder Coding-Funktionen dar.
- GitHub-Release `v0.36.26` ist oeffentlich unter `ScopeBotlul/Local-Studio` verfuegbar. Er enthaelt Windows-Installer, Portable-ZIP, SHA-256-Pruefsummen sowie das Ed25519-signierte Update-Manifest.

## 2026-09-27 – Zusätzliche ComfyUI-LoRA-Ordner und Galerie-Rückfall

- Wählt ein Bildauftrag eine LoRA aus einem beliebigen lokalen Ordner, registriert Local Studio den kanonischen Elternordner dauerhaft als zusätzliche sichere ComfyUI-LoRA-Quelle. Mehrere unterschiedliche Ordner sind möglich; nicht erreichbare, umgeleitete oder unsichere Einträge werden nicht an ComfyUI weitergegeben.
- Die von Local Studio verwaltete ComfyUI-Engine wird nach einer neuen Registrierung einmal kontrolliert neu gestartet, damit sie die neue Quelle unmittelbar einliest. Eine extern gestartete Engine wird nicht angehalten; Local Studio fordert dort zu einem eigenen Neustart auf.
- Zeigt die Studio-Galerie einen inzwischen gelöschten oder nicht mehr sicheren Sitzungsordner, setzt sie die Auswahl sofort auf den Galerie-Hauptordner zurück. Dadurch verwendet auch der nächste Speichervorgang ohne weiteren Fehler das sichere Ziel.

## 2026-09-27 – Release 0.36.27 vorbereitet

- Version 0.36.27 enthält die automatische sichere Registrierung mehrerer externer ComfyUI-LoRA-Ordner und den sofortigen Rückfall der Studio-Galerie auf ihren Hauptordner.
- Installer, Portable-ZIP, Prüfsummen und signierte Update-Metadaten wurden erstellt. Der vollständige öffentliche Rückdownload und die GitHub-Veröffentlichung folgen als letzter Schritt.
# Version 0.36.32 — GIF-Studio-Arbeitsfläche (2026-09-30)

- Version 0.36.32 wurde unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.32 veröffentlicht. Installer, portable ZIP, Prüfsummen und signiertes Update-Manifest sind öffentlich verfügbar.
- Das GIF-Studio verwendet jetzt dieselbe dreiteilige Arbeitsfläche wie das Bildstudio: links Modell, Eingaben und Ausgabeparameter, mittig ein großer Canvas mit Vorschau und Zoom, rechts die gemeinsame Galerie mit Ordnern und Miniaturen. Beide Seitenleisten lassen sich in der Breite ändern; die Einstellung bleibt lokal gespeichert.
- Für KI-GIFs listet die Modellauswahl echte Wan-Safetensors- und GGUF-Dateien aus `ComfyUI/models/diffusion_models` auf. Startbilder lassen sich per Dateiauswahl oder Galerie übernehmen. Prompts, negative Prompts und der vorhandene Tag-Import bleiben verfügbar. Der Modus „Aus Bildern“ zeigt eine sortierbare Frameliste und verwendet den bestehenden lokalen GIF-Encoder.
- Der bisher nicht freigegebene IPC-Aufruf für die Wan-GIF-Erzeugung und die neuen Befehle für Modellliste und lokale Bildvorschau sind ausschließlich für das lokale Hauptfenster in Tauri registriert. Die Galeriekomponente bleibt im Bildstudio ohne Auswahlverhalten unverändert.
- Kein Modell, Prompt oder Medium wird für diese Funktionen an einen fremden Dienst übertragen. Der KI-Pfad setzt eine lokal laufende ComfyUI-Engine, ein Wan-Modell sowie passende Encoder- und VAE-Dateien voraus.
# Version 0.36.33 — Wan-VAE-Kompatibilität (2026-09-30)

- Version 0.36.33 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.33 veröffentlicht; Installer, portable ZIP, Prüfsummen und signierte Update-Metadaten wurden öffentlich verifiziert.
- Das ComfyUI-Protokoll des gemeldeten Auftrags zeigt einen echten Architekturfehler nach 20 Sampling-Schritten: Das Wan-2.1-Modell lieferte ein Latent mit 16 Kanälen, Local Studio hatte jedoch die zuerst gelistete Wan-2.2-VAE mit 48 Kanälen gewählt. Beide VAEs sind auf dem betroffenen PC installiert; die automatische Auswahl war falsch.
- Der GIF-Adapter wählt VAEs jetzt passend zur erkannten Wan-Version. Wan-2.1-Modelle verwenden `WanImageToVideo` und eine explizite Wan-2.1-VAE; Wan-2.2-Modelle verwenden die passende VAE und `Wan22ImageToVideoLatent`. Fehlt die passende VAE, stoppt der Auftrag vor dem Sampling mit einer konkreten Meldung. ComfyUI-Ausführungsfehler zu Kanalzahl und Grafikspeicher werden verständlich unterschieden.
- Bei unversionierten Wan-Dateinamen bleibt Wan 2.1 die konservative Zuordnung; das gemeldete GGUF-Modell wird von ComfyUI als WAN21 geladen. Für abweichend benannte Wan-2.2-Dateien kann die automatische Zuordnung noch nicht garantiert werden.

# Version 0.36.34 — bestätigter GIF-Export und Galerie-Kontextmenü (2026-09-30)

- Version 0.36.34 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.34 veröffentlicht; Installer, portable ZIP, Prüfsummen und signierte Update-Metadaten wurden öffentlich verifiziert.
- Erzeugte GIFs bleiben zunächst im lokalen temporären Arbeitsstand. Erst „In Galerie speichern“ übernimmt das gewählte Ergebnis in den aktiven Galerieordner. Beim Beenden werden vorhandene GIF-Ergebnisse zusammen mit ungespeicherten Bildern zum Speichern, Behalten oder Verwerfen angeboten.
- Gespeicherte GIFs heißen `Local-Studio-<UUID>.gif`. Wiederholte Generierungen können dadurch weder an einem doppelten Benutzernamen scheitern noch vorhandene Dateien überschreiben.
- Bild-zu-GIF akzeptiert jetzt einen leeren Prompt. Dafür bleibt ein Startbild Pflicht; die Auswahl führt kompatible Wan-I2V-/TI2V-Modelle und schließt eindeutig als T2V benannte Dateien aus. Unmarkierte, tatsächlich als I2V verwendete Wan-GGUFs bleiben kompatibel.
- Medien erhalten in der Hauptgalerie und der Studio-Galerie ein Rechtsklickmenü. „Löschen“ verschiebt das Medium nach Bestätigung in den vorhandenen wiederherstellbaren Local-Studio-Papierkorb.

# Version 0.36.35 — nativer Vulkan-Modus für Bild-zu-GIF (2026-09-30)

- Version 0.36.35 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.35 veröffentlicht; Installer, portable ZIP, Prüfsummen und signierte Update-Metadaten wurden vollständig von GitHub zurückgeladen und verifiziert.
- Das GIF-Studio bietet neben ComfyUI eine echte Vulkan-Engine. Sie verwendet die bereits mitgelieferte und vor jedem Lauf hashgeprüfte `stable-diffusion.cpp`-Runtime im Modus `vid_gen`; ComfyUI ist für diesen Pfad nicht erforderlich.
- Nutzer wählen ein einzelnes Wan-I2V-/TI2V-Diffusionsmodell, einen UMT5-Textencoder und die passende Wan-VAE als lokale Safetensors-/GGUF-Dateien. Reine T2V-Dateinamen werden für Startbilder abgewiesen. Die zuletzt gewählten lokalen Pfade bleiben ausschließlich lokal gespeichert.
- Diffusionsberechnung läuft auf dem automatisch erkannten Vulkan-Gerät. Auto-Fit darf Gewichte in den Arbeitsspeicher auslagern; die VAE dekodiert bewusst auf der CPU, um die VRAM-Spitze auf Handhelds zu senken. Der Adapter installiert keine Modellabhängigkeiten und führt keinen Modellcode aus.
- Die erzeugte Framefolge wird mit dem vorhandenen lokalen Encoder als temporäres GIF übernommen. Vorschau, UUID-Dateiname, ausdrückliches Galerie-Speichern und Verwerfen verhalten sich identisch zum ComfyUI-Pfad.

# Version 0.36.36 — Studio-Canvas und überlagerungsfreie Menüs (2026-10-01)

- Version 0.36.36 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.36 veröffentlicht. Installer, Portable-ZIP, Prüfsummen und signierte Update-Metadaten wurden vollständig öffentlich zurückgeladen und verifiziert.
- Beim Übernehmen eines Startbilds in den KI-Modus des GIF-Studios werden Breite und Höhe aus den echten Originalmaßen abgeleitet. Local Studio erhält das Seitenverhältnis, begrenzt beide Seiten auf 128–2048 Pixel und rundet auf Wan-kompatible 32er-Schritte.
- Bilder und GIFs werden im mittleren Canvas vollständig eingepasst. Die Vorschau nutzt die verfügbare Fläche bis zur begrenzenden Kante und wird auch bei abweichendem Seitenverhältnis nicht über den Canvas hinaus gezeichnet.
- Downloadübersicht und Benachrichtigungsfenster werden als modale Browser-Top-Layer direkt unter der eigenen Windows-Titelleiste geöffnet. Dadurch bleiben sie bei jeder UI-Skalierung vor Hauptnavigation, Canvas und nativen Inhaltsflächen.
- Das gemeinsame Galerie-Rechtsklickmenü wird außerhalb scrollender und skalierter Galeriecontainer gerendert. Es bleibt in Hauptgalerie, Bildstudio und GIF-Studio an der angeklickten Medienkachel und wird nicht mehr abgeschnitten.
- Während ein Bildauftrag läuft oder wartet, zeigt das Bildstudio den zusätzlichen großen Auftrags-/Fortschrittsblock unter dem Canvas nicht mehr. Canvas-Status, Auftragsseite und Verlauf bleiben verfügbar; der Ergebnisbereich erscheint weiterhin nach Abschluss zum Speichern oder Verwerfen.

# Version 0.36.37 — GIFs mit oder ohne Referenzbild (2026-10-03)

- Das Referenzbild im GIF-Studio ist jetzt optional und kann mit **Bild entfernen** aus dem Auftrag genommen werden. Ohne Referenzbild erzeugt das Studio ein GIF ausschließlich aus Prompt, negativem Prompt und den gewählten Parametern.
- ComfyUI verwendet für Wan 2.1 ohne Bild einen echten Text-zu-Video-Latent-Workflow. Mit Bild bleibt der Bild-zu-Video-Workflow aktiv. Wan 2.2 verwendet seinen kombinierten Latent-Knoten mit optionalem Startbild.
- Der lokale Vulkan-Pfad übergibt `--init-img` nur noch bei tatsächlich gewähltem Referenzbild. Damit kann dieselbe Oberfläche auch echte Wan-T2V-/TI2V-Modelle ohne ComfyUI starten.
- Die Modellliste kennzeichnet I2V, T2V und kombinierte beziehungsweise nicht eindeutig benannte Modelle. Eindeutige I2V- und T2V-Dateinamen werden vor dem Start gegen den gewählten Modus geprüft, damit ein unpassender Workflow nicht erst nach langer Inferenz scheitert oder unbrauchbare Ergebnisse erzeugt.
- Ohne Referenzbild ist ein Prompt Pflicht. Sämtliche Medien, Modellpfade und Prompts bleiben lokal; die Änderung installiert keine Modellabhängigkeiten und führt keinen Modellcode aus.
- Version 0.36.37 ist unter https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.36.37 veröffentlicht. Installer, Portable-ZIP, Prüfsummen und signierte Update-Metadaten wurden vollständig öffentlich zurückgeladen und verifiziert.

# Version 0.37.0 — lokales Video-Studio (2026-10-04)

- Studio > Video erstellen ersetzt WIP durch echte lokale Prompt-zu-Video- und Bild-zu-Video-Aufträge. Gemeinsame Wan-Inferenz mit dem GIF-Studio, eigener typisierter MP4-Auftrag; vorhandene ComfyUI- und Vulkan-Engines bleiben wechselbar.
- Modellwahl mit Größen und Moduskennzeichnung, Referenzbild/Entfernen und automatischen Abmessungen, Prompt/Tags/negativer Prompt, Auflösung/Vorlagen, Frames, FPS, Dauer, Schritte, Guidance und Seed. Canvas spielt MP4 ab; gemeinsame Galerie, bestätigtes Speichern, UUID-Namen, Verwerfen und Übergabe ins Projekt/Videoschnitt.
- SQLite speichert unveränderliche Auftragsparameter und Zustand; unterbrochene Generierungen werden beim Neustart erkannt. Navigation unterbricht den Auftrag nicht. Eigener Auftrag/Worker ist abbrechbar; Phasen/Laufzeit statt erfundener Prozentwerte.
- Hashgeprüfte FFmpeg-Runtime erzeugt H.264-MP4 ohne Ton. Generierungsdaten sind im MP4 eingebettet und bleiben nach Verschieben/Umbenennen erhalten. Ergebnisse liegen bis zum Speichern nur temporär und werden im Beenden-Dialog berücksichtigt.
- Bounded Wan-Modellheader erkennt echte T2V-/I2V-Eingänge; falsche Modi werden vor Inferenz abgewiesen. Wan 2.1 nutzt modellspezifisches Sampling und I2V zusätzlich CLIP Vision H; Wan 2.2 TI2V nutzt sein eigenes Sampling. Getrennte Wan-2.2-14B-High-/Low-Noise-Modelle bleiben gesperrt, bis ihr eigener Workflow existiert.
- Von Local Studio gestartetes ComfyUI erhält den Local-Studio-Modellspeicher auch für Diffusionsmodelle, Textencoder und VAE. Wan-Modellliste umfasst diesen Speicher und blendet Komponenten aus. Neue Downloads können einen Engine-Neustart benötigen.
- Keine Modellgewichte oder Abhängigkeiten beigepackt, keine Ausführung von Modellcode, kein Medien-/Prompt-Upload. Bedienung und Grenzen: docs/VIDEO_GENERATION.md. M7 ist teilweise umgesetzt; Animate/Motion und andere Architekturen bleiben erhaltene Zukunftsanforderungen.
- Version 0.37.0 veröffentlicht: https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.37.0. Installer, portable ZIP, Prüfsummen und signierte Update-Metadaten vollständig von GitHub zurückgeladen und verifiziert.

# Ergänzungen nach 0.37.0 — Referenzbild-Drop und unbegrenzte Generierungsdauer (2026-10-04)

- Referenzbilder können über die vorhandene native Tauri-Datei-Drop-Verarbeitung in die Referenzbereiche des Bild-, GIF- und Video-Studios gezogen werden. Aktives Ziel folgt der Akzentfarbe; der Hinweis benennt die Referenzübernahme. Bilder werden vor Übernahme mit den bestehenden Backend-Prüfungen validiert. Video/GIF übernimmt passende Abmessungen und I2V; Bildstudio behält seine PNG-Anforderungen. Originaldateien bleiben unverändert.
- Feste 10-/15-/30-Minuten-Inferenzlimits in Vulkan-Bild, Vulkan-Wan, ComfyUI-SDXL/Qwen/Wan entfernt. Gemeinsame Ressourcenwarteschlange wartet ohne Dauerlimit; Abbruch bleibt wirksam. Die MP4-Ergebniskodierung hat ebenfalls keine feste Laufzeitgrenze. Verbindungs-, Modellprüfungs-, Update- und reine Mediendiagnose-Timeouts bleiben bestehen.
- Diese Quelländerungen sind noch kein neuer veröffentlichter Installer. Release 0.37.0 bleibt unverändert.


# Bildstudio und KI-Bildbearbeitung (2026-10-04)

- Bildgenerierung zeigt Modell, Prompt, offenen Negativ-Prompt und Bildformat zuerst. LoRAs, Engineinformationen, Civitai-Import und Detailparameter sind aufklappbar; die anpassbaren Seitenleisten und Galerie bleiben erhalten. Referenzbild/Inpainting ist aus Bild erstellen entfernt.
- Bild bearbeiten enthält eine echte lokale SDXL/Vulkan-KI-Bearbeitung und den weiterhin verfügbaren Ebeneneditor. Import per Dateidialog, Drop und Studio-Galerie, Pinsel/Rechteck/Radierer, Rückgängig/Wiederholen, ganze Bildfläche oder markierte Bereiche, Veränderungsstärke und optional CPU-VAE verwenden den vorhandenen isolierten Inpainting-Worker.
- Neue typisierte lokale IPC-Kommandos erstellen einzigartige PNG-Arbeitskopien und geprüfte Masken. Originale werden nicht überschrieben; unmarkierte Pixel der gegebenenfalls angepassten Arbeitskopie bleiben im Ergebnis exakt erhalten. Kein automatisches Speichern von Ergebnissen.
- Getrennte lokale Bearbeitungseingaben und Markierungsentwürfe, gefilterte Auftragsverläufe sowie Weiterleitung aus Galerie/Auftragsübersicht. Alte Referenzeingaben werden in die Bearbeitung übernommen. Qwen/ComfyUI ist in diesem Bearbeitungspfad nicht unterstützt. Anleitung: docs/IMAGE_EDITING.md.
- Kein neuer Installer oder GitHub-Release in diesem Schritt; Version bleibt 0.37.0. Verifikation und GPU-Speichergrenze stehen separat in TEST_MATRIX.md.


# Release 0.37.1 — Paketierung (2026-10-04)

- Versionsdateien auf 0.37.1 angehoben. Die Bildstudio-Überarbeitung und der zuvor auf main enthaltene Referenz-Drop/Entfall fester Generierungslaufzeiten sind im optimierten Release-Build enthalten.
- Releasehinweise: docs/RELEASE_0.37.1.md. Der bestehende Update-Signaturschlüssel bleibt unverändert. Persönliche Dateien und Modellgewichte sind vom Paket ausgeschlossen.

- Veröffentlichung abgeschlossen: https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.37.1 ist Latest mit Installer, Portable-ZIP, SHA256SUMS, update.json und update.sig.


# Wan-LoRAs im GIF-Studio (2026-10-20)

- GIF erstellen / Mit KI hat einen LoRA-Bereich: Auswahl aus der lokalen Modellbibliothek oder Safetensors-Dateidialog, bis zu acht Einträge mit individueller Stärke (-2 bis 2), Entfernen und lokale Speicherung. Die gemeinsame Videooberfläche erhält dieselbe Auswahl; Videoaufträge speichern und restaurieren ihre LoRAs. Alte Anfragen ohne LoRAs bleiben kompatibel.
- ComfyUI registriert gewählte externe LoRA-Ordner über den vorhandenen Mechanismus und verbindet LoraLoaderModelOnly-Knoten vor ModelSamplingSD3. Der Textencoder wird unverändert verwendet. Extern gestartete Engines werden nicht eigenmächtig beendet; nötige Neustarts werden verständlich gemeldet.
- Vulkan prüft und sperrt ausgewählte lokale Safetensors-Dateien, kopiert sie unter neutralen Namen in einen temporären Auftragsordner und übergibt Stärken über LoRA-Promptmarker samt --lora-model-dir/--lora-apply-mode. Arbeitskopien werden wieder entfernt. Die vorhandene Bild-LoRA-Stagingfunktion wird gemeinsam verwendet.
- Nur zum gewählten Wan-Modell passende LoRAs verwenden; keine automatische Garantie der Architekturkompatibilität. Keine Modellabhängigkeiten installiert, keine Medien hochgeladen. Kein neuer Installer/Release in diesem Schritt.


# Release 0.37.2 (2026-10-20)

- Versionsdateien und Portable-Hinweise auf 0.37.2 aktualisiert. Enthält die Wan-LoRA-Auswahl und Engine-Anbindung aus Commit 97bd75d. Releasehinweise: docs/RELEASE_0.37.2.md. Bestehender Update-Signaturschlüssel unverändert.

- Veröffentlichung abgeschlossen: https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.37.2 ist Latest mit Installer, Portable-ZIP, Prüfsummen und signierten Update-Metadaten.

# IP-Adapter / Release 0.38.0 (2026-12-05)

- Bild erstellen bietet SDXL-IP-Adapter-Konditionierung mit eigenem Referenzbild, Adapter-/CLIP-Vision-Safetensors, Stärke, Samplingzeitraum und Motiv-/Stil-/Kompositionsmodus. Bewusstes Übernehmen/Deaktivieren; Vorschau und Wiederherstellung; Ausgabegröße unabhängig vom Referenzbild. Bild bearbeiten übernimmt keinen versteckten IP-Adapter-Zustand.
- Typisierte optionale Anfragedaten bleiben mit alten Aufträgen kompatibel. ComfyUI_IPAdapter_plus wird über feste, geprüfte Knoten angesprochen; IPAdapterAdvanced sitzt nach LoRAs vor KSampler. Kein frei importierbarer Workflow und keine automatische Installation von Modellcode oder Abhängigkeiten. Vulkan, Qwen, FaceID und IP-Adapter-Inpainting sind hier nicht unterstützt.
- Queue prüft sichere Safetensors-Struktur, SHA-256 und Dateisperren; Referenzbilder werden je Auftrag als lokale PNG-Kopie eingefroren. Lokale ComfyUI-Eingabekopie wird nach Ausführung/Abbruch entfernt. Verwaltete Engine registriert beliebig benannte zusätzliche Modellordner; externe Engines werden nicht beendet.
- Projekte mit IP-Adapter verwenden Format 6 und transportieren nur Referenzbilder; Gewichte bleiben externe Verweise. Auftragsmetadaten, Wiederaufnahme und Cache-Schutz berücksichtigen die zusätzlichen Referenzen. Anleitung und Grenzen: docs/IP_ADAPTER.md. Releasehinweise: docs/RELEASE_0.38.0.md.
- Implementierung vorhanden; kein vollständiger GPU-IP-Adapter-Lauf mit echten Adaptergewichten nachgewiesen. Veröffentlichung und Prüfnachweise werden separat dokumentiert.
- Veröffentlichung abgeschlossen: https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.38.0 ist Latest mit Installer, Portable-ZIP, SHA256SUMS und signierten Update-Metadaten. Beide öffentlichen Pakete vollständig zurückgeladen und verifiziert; keine Modellgewichte oder Nutzerdateien veröffentlicht.

# Comic Studio – Quellstand nach 0.38.0 (2026-12-05)

Nachtrag nach Release 0.39.0: Comic Studio besitzt nun das bisher fehlende Modell-Dropdown mit Größenanzeige. Gemeinsame Auswahlkomponente mit dem Bildstudio, bestehender `image_model_catalog`, Filter auf vollständige SDXL-Safetensors, Dateiauswahl bleibt bestehen. Katalog wird beim Aktivieren des Comic-Bereichs aktualisiert; gespeicherte oder manuelle Pfade bleiben sichtbar. Nur Quellstand angepasst, noch kein weiterer Distributionsbuild veröffentlicht.

Veröffentlichungsschritt auf ausdrücklichen Nutzerwunsch: Dropdown-Ergänzung als Version 0.39.1 gebaut, mit Inno-Installer und Portable-ZIP. Die frühere Quellstand-Notiz wird durch diesen Build ergänzt. Gezielte Releaseprüfung und Paketprüfung bestanden; Releasehinweise docs/RELEASE_0.39.1.md. Keine neue GPU-Qualitäts- oder Installationsabnahme.

Veröffentlichung abgeschlossen: https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.39.1 ist Latest mit Installer, Portable-ZIP, SHA256SUMS und signierten Update-Metadaten. Beide öffentlichen Pakete vollständig zurückgeladen, Prüfsummen und Signatur verifiziert. Keine Nutzerdateien oder Modellgewichte veröffentlicht.

Nachtrag zum gesperrten Comic-Formular: Ein Projekt im Wiederherstellungszustand hatte sichtbar geladene Comicdaten, aber deaktivierte Eingaben ohne Erklärung. Comic Studio zeigt nun einen lokalen Hinweis mit „Comic fortsetzen“; vorhandener Projekt-/Bildarbeitsstand-Recoverypfad wird wiederverwendet. Speichern/Neuanlegen bleibt bis zum Fortsetzen geschützt; keine automatische oder destruktive Wiederherstellung. Native Neustart-/Eingabeprüfung und Backend-Persistenzprüfung bestanden. Nur Quellstand korrigiert, noch kein weiterer Distributionsbuild.

Veröffentlichungsschritt nach erneutem Nutzerbericht: Korrektur als Version 0.39.2 gebaut, einschließlich Inno-Installer und Portable-Paketierung. Neustart-/Eingabeprüfung mit echter Release-EXE bestanden; lokale Fortschreibungen und Seeds bleiben erhalten. Releasehinweise docs/RELEASE_0.39.2.md; keine neue GPU-Qualitäts- oder Installationsabnahme.

Veröffentlichung abgeschlossen: https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.39.2 ist Latest mit Installer, Portable-ZIP, SHA256SUMS und signierten Update-Metadaten. Beide öffentlichen Pakete vollständig zurückgeladen und verifiziert; keine Nutzerdateien oder Modellgewichte veröffentlicht.

Nachtrag / Version 0.39.3: ExitDialog hatte bei geschützten schmutzigen Projekten eine unsichtbare, trotzdem intern aktivierte Projekt-Speicheroption. Initialisierung und Rückgabe prüfen nun, ob das Projekt tatsächlich speicherbar ist; App-Beenden berücksichtigt zusätzlich Projekt- und Bildarbeitsstand-Recovery. Normales Projektspeichern bleibt verfügbar. Lokale Projektarbeitskopie wird zum Beenden/Update nicht verworfen oder automatisch wiederhergestellt. Gezielter echter Release-Neustart-/Beenden-Test bestanden, Updatepaket/-Aktivierung kontrolliert ersetzt. Releasehinweise docs/RELEASE_0.39.3.md; kein neuer Installationsdurchlauf oder allgemeine Produktabnahme.

Veröffentlichung abgeschlossen: https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.39.3 ist Latest mit Installer, Portable-ZIP, SHA256SUMS und signierten Update-Metadaten. Beide öffentlichen Pakete vollständig zurückgeladen und verifiziert; keine Nutzerdateien oder Modellgewichte veröffentlicht.

Veröffentlichungsschritt auf ausdrücklichen Nutzerwunsch: Version 0.39.0 mit Comic Studio als optimierte Windows-App, Inno-Installer und Portable-ZIP gebaut. Update-Daten mit bestehendem Schlüssel signiert; geprüfte Pakete für ScopeBotlul/Local-Studio vorbereitet. Releasehinweise: docs/RELEASE_0.39.0.md. Die nachfolgenden Entwicklungsnotizen beschreiben den Stand vor diesem Build; die separate Releaseprüfung steht in TEST_MATRIX.md.

Veröffentlichung abgeschlossen: https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.39.0 ist Latest mit Installer, Portable-ZIP, SHA256SUMS und signierten Update-Metadaten. Beide öffentlichen Pakete vollständig zurückgeladen und verifiziert; keine Modellgewichte oder Nutzerdateien veröffentlicht. Comic-GPU-Qualitätsprüfung steht weiterhin aus.

- Architektur vor Erweiterung abgeglichen: bestehende ImageRequest-/Bildwarteschlange, IP-Adapter-Steuerung, lokale Projektmedien, Creative-Arbeitsstand/Undo und Ebenen-/Galerieexport werden weiterverwendet. Comic Studio sitzt unmittelbar rechts neben Bild erstellen; keine zweite Inferenz-, Projekt- oder Exportengine.
- Eigenständige Stil-, Charakter- und Kompositionsreferenzen mit Gewicht/Zeitraum; Charakterbibliothek mit festen Prompts; globale Stil-/Negativ-Prompts. Storyboard mit gespeicherten Seeds, Einzel-/Seriengenerierung, Stoppen, Duplizieren, Pfeil-/Drag-Sortierung, Ergebnisübernahme und Übergabe an die vorhandene KI-Bildbearbeitung. Projektbilder können Szenen zugewiesen werden.
- Serien laufen sequenziell über normale Bildaufträge und bleiben beim Bereichswechsel aktiv. Wechsel auf ein anderes Projekt stoppt die alte Serie. Jeder Auftrag friert seine Referenzbilder/Parameter ein und sperrt Adapter-/Encodergewichte. Mehrfachkonditionierung ergänzt das alte optionale Einzel-IP-Adapter-Feld kompatibel.
- ComfyUI-Graph nutzt feste Encoder-/Embeds-Knoten mit stabilen Referenz-/Gewichtsidentitäten; unabhängige Anwendungsgewichte verändern nicht das Encoding. Geteilte Modell-/Vision-Loader, keine parallele Serieninferenz und kein eigener unbegrenzter VRAM-Cache. Die tatsächliche Cachehaltung bleibt ComfyUI überlassen.
- Bestehender Projektcontainer erhält optionales Comic-Dokument und Format 7. Referenzen/Ergebnisse sind normale Projektassets mit Entfernungs-/Integritätsschutz; alte Dokumente ohne Comic bleiben lesbar. Kein fester kleiner Szenenzähler; paginierte Liste, 10.000 Medien / 2 GiB, Manifest 32 MiB / Bearbeitungsdaten 24 MiB als Ressourcenrahmen.
- Seitenraster mit bis zu 24 Panels; mehrere editierbare Sprechblasen pro Szene; lokale Schrift-/PNG-Overlay-Erzeugung, sichere typisierte Main-Window-IPC, bestehender Ebenenrenderer und PNG-/JPEG-Galerieexport. Einzel-/Mehrseitenexport, eigene UUID-Ausgaben und Overlay-Deduplizierung. Anleitung/Grenzen: docs/COMIC_STUDIO.md.
- Nur Entwicklungs-/Testbuild erzeugt, kein neuer Installer oder GitHub-Release. 0.38.0 bleibt der zuvor veröffentlichte Stand. Kein vollständiger GPU-Lauf mit echten Comic-Adaptern; keine Garantie regional getrennter Charakteridentität.
