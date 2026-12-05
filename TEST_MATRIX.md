# Version 0.36.36 — gezielte Studio- und Overlay-Prüfung (2026-10-01)

- `npm.cmd run build`: bestanden. TypeScript und Vite kompilieren die typisierte GIF-Vorschau, die Top-Layer-Dialoge und die Galerie-Portale.
- `npm.cmd test -- --run src/download-overview.test.ts src/notification-center.test.ts`: 7/7 bestanden.
- `scripts/desktop.ps1 check`: bestanden. Rust kompiliert die um Originalabmessungen erweiterte `gif_source_preview`-Antwort.
- `node scripts/check-gif-studio32.mjs`: bestanden. Die echte isolierte Windows-App bestätigte Originalmaße, automatische Größe 160 × 128 für das 64 × 48-Testbild, Canvas-Begrenzung, Download- und Benachrichtigungsdialoge im Top-Layer bei erhöhter UI-Skalierung sowie das am Medienklick verankerte Rechtsklickmenü. Nachweis: `.artifacts/gif-studio32-1790859630612`.
- Veröffentlichung: Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf öffentlichen Assets stimmen in Größe und SHA-256 mit den lokalen Dateien überein. Die Ed25519-Signatur von `update.json` wurde mit dem eingebetteten öffentlichen Schlüssel bestätigt. Nachweis: `.artifacts/github-release-verification-0.36.36.json`.
- Unveränderte Inferenz-, Modell-, Installer- und Datenschutzpfade werden für diese UI-/Vorschaukorrektur nicht erneut vollständig ausgeführt.

# Version 0.36.37 — gezielte GIF-Modusprüfung (2026-10-03)

- `scripts/desktop.ps1 check`: bestanden. Der Rust-Compiler akzeptiert die optionale, typisierte Referenz in ComfyUI- und Vulkan-Aufträgen.
- `cargo test --manifest-path src-tauri/Cargo.toml comfy::tests::wan_ --lib`: 3/3 bestanden. Geprüft sind Wan-Version/VAE-Zuordnung, Aufnahme von I2V- und T2V-Modellen in den Katalog sowie die Trennung eindeutiger I2V-, T2V- und TI2V-Dateinamen.
- `npm.cmd run build` im Release-Build: bestanden. TypeScript und Vite kompilieren die optionale Referenz, Moduskennzeichnung und typisierten IPC-Anfragen.
- `node scripts/check-gif-studio32.mjs`: bestanden. Die echte Windows-App entfernt das Referenzbild, zeigt den Prompt-zu-Video-Modus, verhindert einen Start ohne Modell und bestätigt weiterhin Canvas-Einpassung, temporäres Ergebnis, Speichern, Rechtsklickmenü und Panelgrößen. Nachweis: `.artifacts/gif-studio32-1791028611865`.
- Optimierter Windows-Build, Installer, Portable-ZIP, Paket-Hashes und Ed25519-signierte Update-Metadaten wurden lokal erfolgreich erzeugt und geprüft. Portable SHA-256 `07440764ddc24bdeb2c54e77530a88fcfa076dc3cd4e51ac4c3326e6b7bae205`; Installer SHA-256 `534d8c5cc56a9801f4532ea8209eae4813152eb0c27058b744096cf4c6aba850`.
- Grenze: Ein vollständiger Wan-T2V-/I2V-GPU-Lauf wird für diesen Build nicht automatisch angestoßen. Modellqualität hängt weiterhin vom tatsächlich passenden Wan-Modell, Encoder, VAE, Prompt und den Generierungsparametern ab.
- Veröffentlichung: Alle fünf Assets des öffentlichen GitHub-Releases `v0.36.37` stimmen in Größe und SHA-256 mit den lokalen Dateien überein. `update.json` und `update.sig` wurden mit dem eingebetteten Ed25519-Schlüssel verifiziert. Nachweis: `.artifacts/github-release-verification-0.36.37.json`.

# Release 0.36.31 publication verification (2026-09-30)

- Public installer and portable downloads passed size and SHA-256 verification. update.json and update.sig passed Ed25519 verification against the embedded public key; all five GitHub assets match the local release files. Evidence: .artifacts/github-release-verification-0.36.31.json.

# GIF Studio - targeted verification (2026-09-30)

- `npm.cmd run build`: passed. TypeScript and Vite compile the GIF Studio controls and typed IPC call.
- `scripts/desktop.ps1 check`: passed. Rust compiles the Wan workflow builder and GIF IPC path.
- `cargo test --manifest-path src-tauri/Cargo.toml gif_studio::tests --lib`: 2/2 passed, including a real two-frame GIF decode test.
- Limit: ComfyUI was not listening on local port 8188 during validation, so the installed node schema and a GPU Wan generation were not executed. The runtime preflight therefore fails safely before sending a workflow when the engine is unavailable.
# Version 0.36.30 – gezielte Prüfung (2026-09-29)`r`n`r`n- `npm.cmd run build`: bestanden. TypeScript und Vite kompilieren die bereinigte Studioansicht.`r`n- Keine Inferenz-, Modell-, Galerie- oder Installerpfade wurden für diese reine Layoutänderung erneut geprüft.`r`n`r`n# Qwen Image 2.1 GGUF — gezielte Prüfung (2026-09-28)

- `scripts/desktop.ps1 check`: bestanden; Rust kompiliert den Qwen-Modellpfad, die Komponentenvorprüfung und den getrennten ComfyUI-Workflow.`n- `cargo.exe test --manifest-path src-tauri/Cargo.toml comfy::tests`: 7/7 bestehende ComfyUI-Regressionstests bestanden.
- `npm.cmd run build`: bestanden; TypeScript und Vite kompilieren die dynamische Modellbereitschaft und die neuen verständlichen Qwen-Fehler.
- Lokale ComfyUI-API auf Port 8188: `UnetLoaderGGUF`, `CLIPLoader` mit Typ `qwen_image`, `VAELoader`, `TextEncodeQwenImage21`, `ModelSamplingAuraFlow` und `KSampler` sind erreichbar. Die laufende Instanz meldet `qwen-image-2.1-UC-Q5_K_M.gguf`, `qwen3vl_8b_int8_convrot.safetensors` und `qwen_image_2.1_vae_bf16.safetensors` als auswählbare Komponenten.
- Grenze: Es wurde kein vollständiger Qwen-Lauf gestartet, damit während der Entwicklung kein mehrere Minuten dauernder GPU-/VRAM-Auftrag ausgelöst wird. Die endgültige Inferenz- und Speicherprüfung erfolgt beim ersten bewusst gestarteten Auftrag im Build.`n- Optimierter Tauri-Build, Inno-Installer und Portable-Paket für 0.36.29 bestanden. Die öffentliche Gegenprüfung lud beide Pakete vollständig zurück und bestätigte alle fünf GitHub-Asset-Digests sowie die Ed25519-Update-Signatur.
# Bildstudio — anpassbare Arbeitsbereiche (2026-09-27)

- Frontend-Produktionsbuild: bestanden. TypeScript kompiliert die gespeicherten Panelbreiten, die ziehbaren Trennleisten und die responsive Umschaltung.
- Echte isolierte Windows-App: gespeicherte Startbreiten, Pfeiltasten, Pos1/Ende und Doppelklick-Rücksetzen der Bildstudio-Seitenleisten bestanden. Nachweis: `.artifacts/native-1790512580103/report.json`.
- GitHub: `v0.36.25` ist als Latest veröffentlicht. Installer, Portable-ZIP, Prüfsummen, `update.json` und `update.sig` wurden öffentlich geprüft; alle Größen, SHA-256-Werte und die Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.25.json`.
- Abgrenzung: keine neue Generierung oder Runtime-Prüfung; diese Änderung betrifft ausschließlich das Bildstudio-Layout.

# Version 0.36.24 — gezielte Prüfung (2026-09-27)

- Frontend-Produktionsbuild: bestanden. 17/17 gezielte Tests für Downloadfortschritt, Benachrichtigungsbeschriftung und Skalierungshelfer bestanden.
- Optimierter Windows-Release-Build und Inno-Installer: erfolgreich erstellt.
- Echte isolierte Windows-App: Datei-, Bearbeiten-, Ansicht- und Hilfe-Menüs sowie Projekt-, Editor-, Hilfe- und Updateaktionen bestanden.
- UI-Zoom 125 %: Downloadfenster übernimmt den gespeicherten Zoom; die Titelleiste bleibt bei 36 Pixeln, an Position 0/0 und bedienbar. Keine unbehandelten WebView-Fehler. Nachweis: `.artifacts/native-1790511657493/report.json`.
- Paketprüfung: Portable-ZIP mit 80 erlaubten Dateien und 77 Runtime-Dateien; lokale Größen, SHA-256-Werte und Ed25519-Signatur bestanden. Portable SHA-256 `ba6bc01590b86c18b3e47ff1863fd6f3f9a9befbbff6bc602ca69f651214de31`, Installer SHA-256 `dd87370262f312c1462d0f2a2954d58ff213536216f45958bae419d7cf082320`.
- GitHub: `v0.36.24` ist als Latest veröffentlicht. Installer, Portable-ZIP, Prüfsummen, `update.json` und `update.sig` wurden öffentlich geprüft; alle fünf Größen und Asset-Digests stimmen. Nachweis: `.artifacts/github-release-verification-0.36.24.json`.
- Unveränderte Modell-, Inferenz-, Video-, Datenschutz- und ComfyUI-Pfade wurden nicht erneut geprüft.

# Version 0.36.23 — gezielte Prüfung (2026-09-27)

- Neue Routing-Regression: `cargo test --manifest-path src-tauri/Cargo.toml image_engine::tests::auto_does_not_switch_nvidia_comfy_checkpoints_to_vulkan_during_api_hiccup`: 1/1 bestanden.
- Fehlermeldung im Bildstudio: `npm.cmd test -- --run src/image-api.test.ts`: 2/2 bestanden.
- Optimierter Windows-Release-Build und Inno-Installer: erfolgreich erstellt.
- Portable ZIP: 80 erlaubte Dateien und 77 geprüfte Runtime-Dateien; signierte Manifestgrößen, Hashes und Ed25519-Signatur geprüft.
- GitHub: `v0.36.23` als Latest veröffentlicht. Installer, Portable ZIP, Prüfsummen, `update.json` und `update.sig` öffentlich zurückgeladen; alle fünf Größen und SHA-256-Werte stimmen.
- Einschränkung: kein realer ComfyUI-Generierungslauf nach dem Routing-Fix.

# Version 0.36.22 — gezielte Prüfung (2026-09-27)

- Frontend-Produktionsbuild: bestanden. `npm.cmd run build` kompilierte TypeScript und Vite.
- Taskleistenlogo-Kontrasttest: 1/1 bestanden. `npm.cmd test -- --run src/window-icon.test.ts`.
- ComfyUI-Rusttests: 6/6 bestanden. `cargo test --manifest-path src-tauri/Cargo.toml comfy::tests`.
- Optimierter Windows-Release-Build und Inno-Installer: erfolgreich erstellt.
- Paketprüfung: bestanden. Portable ZIP mit 80 erlaubten Dateien; 77 Runtime-Dateien (Image 24, Video 13, Assistant 25, Speech 15). Signierte Manifestgrößen, Hashes und Ed25519-Signatur geprüft.
- GitHub: `v0.36.22` ist als Latest veröffentlicht. Installer, Portable ZIP, Prüfsummen, `update.json` und `update.sig` wurden öffentlich zurückgeladen; alle fünf Größen und SHA-256-Werte stimmen.
- Einschränkung: kein realer ComfyUI-Start auf ROG Ally/Xbox Ally und keine native visuelle Abnahme des Taskleistenicons in dieser Umgebung.

# Releaseprüfung 0.36.17 – 2026-09-27

- `npm.cmd test -- --run src/window-icon.test.ts src/helpers.test.ts`: 11/11 bestanden. Akzentkontrast und bestehende Skalierungshelfer bleiben grün.
- `cargo test --manifest-path src-tauri/Cargo.toml desktop_features::tests::taskbar_icon_accepts_only_a_bounded_decodable_64_pixel_png -- --exact`: 1/1 bestanden. Ausschließlich ein vollständig dekodierbares 64×64-PNG bis 128 KiB erreicht den nativen Iconpfad.
- `scripts/desktop.ps1 check`, Frontend-Produktionsbuild und optimierter Tauri-Release-Build sind bestanden. Die neue Tauri-Berechtigung ist ausschließlich dem lokalen Haupt-WebView zugeordnet; `core:window:allow-set-icon` wurde entfernt.
- Echte isolierte Release-App: 3/3 bestanden. Die Navigation heißt **Studio**; der Akzentwechsel ruft den nativen Befehl auf, der `ICON_BIG`, `ICON_SMALL` und `ICON_SMALL2` setzt und den großen Handle über `WM_GETICON` verifiziert. Kein IPC- oder Frontendfehler. Skalierungsgrenzen und Vulkan-LoRA-Auswahl bleiben grün. Nachweis: `.artifacts/native-1790462955879/report.json` und `.artifacts/native-1790462955879/release36-scaled-lora.png`.
- Paketprüfung bestanden: Portable-ZIP mit 80 erlaubten Dateien und allen vier Runtime-Manifsten, Installer, Prüfsummen und signierte Update-Metadaten. Portable SHA-256 `e4e0b15bf8b3a5eec0fef16368f06631be277d4f951b3940ff64c279db8a678e`; Installer SHA-256 `a5a90941fcbe94c477228485b69842edb7abf61121caf457a189f394f0e25a55`.
- Veröffentlichung bestanden: `v0.36.17` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, Paket-Hashes und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.17.json`.
- Grenze: Datei-, Desktop-, Startmenü- und angeheftete Verknüpfungsicons stammen weiterhin aus der EXE beziehungsweise dem Windows-Iconcache. Dynamisch geändert wird das Icon der laufenden Hauptfenster-/Taskleistenschaltfläche.

# Releaseprüfung 0.36.16 – 2026-09-27

- `npm.cmd test -- --run src/window-icon.test.ts src/helpers.test.ts src/model-classification.test.ts`: 18/18 bestanden. Geprüft sind Akzentkontrast, Skalierungsgrenzen und bestehende Bildmaß-/Modellklassifizierung.
- `cargo test --manifest-path src-tauri/Cargo.toml image_engine`: 29/29 bestanden. Der neue Fall bestätigt bytegenaues Bereitstellen einer lokalen LoRA unter neutralem Namen, korrektes Prompt-Tag, anschließendes Entfernen und die unveränderten Queue-/Recovery-/Referenzpfade.
- `scripts/desktop.ps1 check` sowie der optimierte Tauri-/Frontend-Build sind bestanden. `cargo fmt --check` meldet weiterhin bereits vorhandene Formatabweichungen in mehreren unveränderten Rust-Dateien; der Compilercheck ist sauber.
- Echte isolierte Release-App: 3/3 gezielte Prüfungen bestanden. WebView2 misst vollständige Fensterbreite und -höhe bei 75 und 125 Prozent, Canvas und Navigation bleiben sichtbar, dunkler Akzent erhält weißen Logokontrast, der Laufzeiticon-Aufruf erzeugt keinen IPC-Fehler und eine erkannte LoRA bleibt bei ausdrücklich gewählter Vulkan-Engine auswählbar. Nachweis: `.artifacts/native-1790461940958/report.json`; visuelle 125-%-Abnahme: `.artifacts/native-1790461737663/release36-scaled-lora.png`.
- Paketprüfung bestanden: Portable-ZIP mit 80 erlaubten Dateien und allen vier Runtime-Manifsten, Installer, Prüfsummen und signierte Update-Metadaten. Portable SHA-256 `0b38032935603ec45f0b83c8e7b3eaa0652521a28e0093334c71eb53aa9eb427`; Installer SHA-256 `ee127f977a769408a236d57faa17a00826d84f96f867ee8ecb9de95dd33dbd1f`.
- Veröffentlichung bestanden: `v0.36.16` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, Paket-Hashes und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.16.json`.
- Abgrenzung: Ein echter Vulkan-LoRA-Lauf auf dem ROG Ally/Xbox Ally wurde nicht ausgeführt. Ein zusätzlich angestoßener breiter älterer Studio-Prüflauf erzeugte zwar ein reales 640×960-Bild, scheiterte anschließend aber im unveränderten Galerie-Speicherpfad des isolierten Testprofils mit `gallery_path`; dieser breite Lauf wird nicht als bestanden gewertet und begründet keine neue Galerieaussage.

# Releaseprüfung 0.36.15 – 2026-09-26

- Bestanden: 28 gezielte Rust-Tests für Bildengine, Warteschlange, Referenzen, Recovery, PNG-Prüfung sowie neue Engine-Serialisierung und Vulkan-Geräteauswahl. Alte Requests ohne `engine` laden als `auto`; NVIDIA, AMD und Intel werden aus der echten `--list-devices`-Ausgabe gewählt.
- Bestanden: Rust-Compilercheck, TypeScript-/Vite-Produktionsbuild und optimierter Tauri-Release-Build 0.36.15.
- Reale Vulkan-Ausführung: vorhandener DreamShaperXL-Turbo-Checkpoint, ausdrücklich `Vulkan1 · AMD Radeon(TM) Graphics`, `--auto-fit on`, Flash Attention, 512 × 512, Euler/Karras, Seed 42, ein Schritt. Runtime meldet vollständiges Laden von 6.624,11 MB Modellparametern in den AMD-Vulkan-Backend, 17,97 Sekunden Sampling und 42,85 Sekunden Gesamtausführung. Das Ergebnis ist ein dekodierbares PNG mit exakt 512 × 512 Pixeln und SHA-256 `a3a3b723df9bf269e3d404c53af2f685eaf455e4c2821a86dad14679ddff2c3d`.
- Bestanden: portabler Start-Smoketest; die Release-App blieb nach acht Sekunden aktiv und wurde danach kontrolliert beendet.
- Bestanden: Installer, Portable-ZIP mit 80 erlaubten Dateien, alle vier Runtime-Manifeste, Prüfsummen und signierte Update-Metadaten. Portable SHA-256 `a2d0e3d938fd56d4586a78d03cd8a0e16a42d662206cb4daae2453896507550b`; Installer SHA-256 `9a9fe339cf7e13583badff96a4ed7feed7176f16ad59cb6a3408dde34c221099`.
- Veröffentlichung: `v0.36.15` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.15.json`.
- Grenze: Der reale AMD-Lauf belegt den Vulkan-Pfad auf dem Entwicklungsrechner, aber keinen WAI-Illustrious-Lauf und keine 12-/16-GB-Speichergrenze auf ROG Ally oder Xbox Ally. Dieser Zielgerätetest bleibt offen. Unveränderte KI-, Galerie-, Video-, Datenschutz-, ComfyUI-Installations- und Updater-Suiten wurden nicht erneut ausgeführt.

# Releaseprüfung 0.36.14 – 2026-09-26

- Bestanden: sechs gezielte ComfyUI-Tests für Paket-Allowlist, AMD-Kompatibilitätsprofil, verschachtelte Modellpfade, exakte Workflowwerte, Archivschutz und Versionsvergleich.
- Das AMD-Low-Memory-Profil enthält jetzt `--disable-dynamic-vram`, `--lowvram` und `--disable-mmap`; zusätzlich wird nach dem bereinigten Prozessumfeld `COMFY_KITCHEN_DISABLE_HIP=1` gesetzt.
- Abgrenzung: Die neuen Schalter gelten nur für von Local Studio verwaltete offizielle AMD-Pakete bei höchstens 16 GB Gesamtspeicher. Externe Instanzen, NVIDIA und größere AMD-Systeme bleiben unverändert.
- `cargo fmt --check` meldet bereits vorhandene Formatabweichungen in mehreren unveränderten Rust-Dateien. Die geänderten Zeilen erzeugen keine zusätzliche gemeldete Abweichung.
- Bestanden: Frontend-Produktionsbuild, optimierter Rust-/Tauri-Build, Inno-Installer, portables Archiv, Runtime-Staging und lokale Prüfung der signierten Update-Metadaten.
- Paket-Hashes: Portable ZIP `0d60b4e7a8f012a09fd216ae931946026ce377a5e692f060ff9e365edba3083c`, Installer `971f6125db712477e5282473ae05d57a37fa89ef7e4a561cc7470f84e6709c79`.
- Veröffentlichung: `v0.36.14` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.14.json`.
- Fehlgeschlagen auf dem Zielgerät: GitHub-Issue #6 bestätigt, dass 0.36.14 mmap und den `comfy-kitchen`-HIP-Backend deaktiviert. Der 6,94-GB-Checkpoint, VAE und Textencoder laden vollständig; der erste Sampler-Aufruf endet weiterhin mit einer nativen Windows-Zugriffsverletzung.
- Diagnosegrenze: Der ROG Ally meldet `gfx1103`. AMDs Windows-Supportmatrix für PyTorch 2.9/ROCm 7.2.1 führt nur `gfx1200`, `gfx1201`, `gfx1100` und `gfx1101`. Die mit dem offiziellen ComfyUI-AMD-Paket ausgelieferte Runtime unterstützt dieses Zielgerät daher nicht offiziell.
- Noch ausstehend: erneuter Zielgerätetest, sobald das offizielle ComfyUI-AMD-Paket eine für `gfx1103` freigegebene ROCm-/PyTorch-/Treiberkombination enthält.

# Releaseprüfung 0.36.13 – 2026-09-26

- Bestanden: sieben gezielte Frontendtests für Singular-/Pluralbeschriftung des Benachrichtigungssymbols sowie bekannten und unbestimmten gemeinsamen Downloadfortschritt.
- Bestanden: TypeScript-/Vite-Produktionsbuild mit Benachrichtigungsdialog, Zähler, Wiederherstellungsaktionen, Fehlerbehandlung und zweisprachiger Oberfläche.
- Codepfad geprüft: Projekt-, Bildarbeitsstand- und Auftragswiederherstellung werden aus dem Hauptinhalt in das Benachrichtigungszentrum verlagert. Allgemeine Fehler und Verbindungsverlust verdecken den Arbeitsbereich nicht mehr.
- Bericht geprüft: GitHub-Issue #4 zeigt das vollständig aktive AMD-Low-Memory-Profil, erfolgreiches Laden von WAI Illustrious und anschließend eine native Windows-Zugriffsverletzung im ROCm-Samplingpfad auf `gfx1103`.
- Bestanden: optimierter Rust-/Tauri-Build, Inno-Installer, portables Archiv, Runtime-Staging und lokale Prüfung der signierten Update-Metadaten.
- Paket-Hashes: Portable ZIP `83f2930ba92d4ffe0856ac7a10955d960ee8a82a9529096ee78747f10c3b4798`, Installer `0ef2c67167b119bfb70b213b0c62054224e2f0563a65adc82849ced06136ba45`.
- Abgrenzung: Die Rust-Inferenzpfade sind gegenüber 0.36.12 unverändert und wurden für diese UI-Änderung nicht erneut getestet. Der echte ROG-Ally-Lauf bleibt offen.
- Veröffentlichung: `v0.36.13` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.13.json`.

# Releaseprüfung 0.36.12 – 2026-09-26

- Bestanden: sechs gezielte ComfyUI-Tests.
- Abgedeckt: AMD-Grundprofil, zusätzliches Low-Memory-Profil mit `--disable-dynamic-vram` und `--lowvram`, Grenzwerte bei 12, 16 und 32 GB sowie unveränderte Modellpfad- und Workflowbehandlung.
- Abgrenzung: Das Low-Memory-Profil gilt nur für erkannte AMD-Pakete bei höchstens 16 GB Gesamtspeicher; größere AMD-Systeme und NVIDIA bleiben unverändert.
- Bestanden: Frontend-Produktionsbuild, optimierter Rust-/Tauri-Build, Inno-Installer, portables Archiv, Runtime-Staging und signierte Update-Metadaten.
- Paket-Hashes: Portable ZIP `cb915237fb4265da3e0bd3448bec0f05e0c5e674eddbe9e596bce6aa5ba41196`, Installer `f4897b1c098be070cf0dfbbdf72cb6e4a5a9e79520a80fa5d9b9fff07f9637ca`.
- Veröffentlichung: `v0.36.12` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.12.json`.
- Noch offen: echter WAI-Illustrious-Lauf auf dem ROG Ally; CPU-Textencoding und konservatives Speichermanagement können die Generierung verlangsamen.

# Releaseprüfung 0.36.11 – 2026-09-26

- Bestanden: drei gezielte Bugreport-Tests; die begrenzte Diagnose enthält Startinformationen, den Bereich um eine native Fatal-/Zugriffsverletzung und das Stackende.
- Bestanden: sechs gezielte ComfyUI-Tests; der AMD-Kompatibilitätssatz enthält Split Cross Attention, `--disable-pinned-memory` und `--disable-async-offload`.
- Abgrenzung: Die zusätzlichen Speicheroptionen gelten nur für anhand des offiziellen AMD-Launchers erkannte AMD-Pakete; NVIDIA-Installationen bleiben unverändert.
- Bestanden: Frontend-Produktionsbuild, optimierter Rust-/Tauri-Build, Inno-Installer, portables Archiv, Runtime-Staging und signierte Update-Metadaten.
- Paket-Hashes: Portable ZIP `d8f3a379a73cc3455b070b6108461619f90400767ae0e0de2748bb077d2cf726`, Installer `73e97d69df3068fab328f602f3625fd0f7d913449aebda9011b3741643bdecf4`.
- Veröffentlichung: `v0.36.11` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.11.json`.
- Noch offen: echter WAI-Illustrious-Lauf auf dem ROG Ally und Vergleich des Laufzeitlogs ohne gepinnten Hostspeicher und asynchrones Offloading.

# Releaseprüfung 0.36.10 – 2026-09-26

- Bestanden: drei gezielte Bugreport-Tests einschließlich Schutz persönlicher Daten und Erhalt von Fehleranfang plus Stackende bei begrenzter Berichtslänge.
- Bestanden: sechs gezielte ComfyUI-Tests für Installationstypen, Pfade, Workflow-Namen und Versionsbehandlung.
- Bestanden: TypeScript-/Vite-Produktionsbuild einschließlich der neuen verständlichen Meldung für einen ComfyUI-Prozessabsturz.
- Codepfad geprüft: Ein beendeter verwalteter ComfyUI-Prozess liefert sofort `comfy_runtime_exit`; drei aufeinanderfolgende History-Verbindungsfehler liefern `comfy_connection` statt bis zum 15-Minuten-Zeitlimit weiterzulaufen.
- Bestanden: optimierter Rust-/Tauri-Build, Inno-Installer, portables Archiv, Runtime-Staging und signierte Update-Metadaten; lokale Größen, SHA-256-Werte und Signatur stimmen.
- Paket-Hashes: Portable ZIP `cea38064df86b8580f40e527f9b9d7cebf04f96cd50e52ac0c95cab66124200f`, Installer `a7dfc07cef0c9ddec7ca1a566bc214f217d608c44742d51de8a4b30079ba019b`.
- Veröffentlichung: `v0.36.10` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.10.json`.
- Noch offen: echter AMD-/WAI-Illustrious-Lauf auf dem ROG Ally und Diagnose der nativen Python-/ROCm-Absturzursache mit dem verbesserten Bericht.

# Releaseprüfung 0.36.9 – 2026-09-26

- Bestanden: gezielter Rust-Test `comfy::tests::managed_comfy_config_exposes_local_studio_checkpoints_without_copying`.
- Abgedeckt: direkt erzeugter absoluter Checkpoint-Suchpfad, Entfernen des Windows-API-Präfixes `\\?\`, sichere Behandlung eines Apostrophs sowie Auflösung eines Checkpoints in einem verschachtelten `hf-download`-Ordner.
- Bestanden: TypeScript-/Vite-Produktionsbuild und optimierter Rust-/Tauri-Release-Build.
- Bestanden: Inno-Installer, portables Archiv, Runtime-Staging und signierte Update-Metadaten; lokale Größen, SHA-256-Werte und Signatur stimmen.
- Paket-Hashes: Portable ZIP `0625cb80640d14a3359006a7f8d9417c6f34ffbbed05b4c2496a1772e8ef36fc`, Installer `3b1682fc8ed74411af68613539d9f076dc0fc64f45feb073472e68c8d0bfee34`.
- Veröffentlichung: `v0.36.9` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.9.json`.
- Noch offen: echter Start und WAI-Illustrious-Generierung mit der verwalteten AMD-ComfyUI-Installation auf dem ROG Ally.

# Releaseprüfung 0.36.8 – 2026-09-26

- `cargo test --manifest-path src-tauri/Cargo.toml comfy::tests`: 6/6 bestanden. Der zusätzliche Pfadnachweis akzeptiert den verschachtelten Local-Studio-Checkpoint und lehnt eine fremde Datei außerhalb der freigegebenen Wurzeln ab.
- `npm.cmd run build`: bestanden. Der ComfyUI-Status unterscheidet „von Local Studio verwaltet“ und „extern · Port 8188 belegt“ und zeigt für die externe Instanz eine konkrete Handlungsanweisung.
- Die Bildmodellvorprüfung verwendet die reale `CheckpointLoaderSimple`-Liste. Ein Local-Studio-Modell ohne API-Eintrag bleibt im ComfyUI-Pfad und meldet `comfy_checkpoint_unavailable`, statt auf den nativen NVIDIA-Adapter zurückzufallen.
- Ein fremder Prozess wird weder beendet noch übernommen. Erst nach dessen externem Beenden kann Local Studio die konfigurierte portable Engine mit seinem zusätzlichen Modellpfad starten.
- Ein echter ROG-Ally-Lauf bleibt offen. Frontend-Produktionsbuild sowie optimierter Rust-/Tauri-Release-Build und Inno-Installer sind bestanden. Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `e98e5166d9322fee896fad2e41f144befb215cb94056b241e5d91570b92e60c8`, ZIP `13e7983fa62f5fa9a84f512fa2a54a132754ec894d35b473a63c05be62ca74e9`, Installer `cab7f4f67bfde361842bdf608980fd95d56800748830fce3f198c37ef7c79a4a`. Das signierte Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.36.8` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.8.json`.

# Releaseprüfung 0.36.7 – 2026-09-26

- `cargo test --manifest-path src-tauri/Cargo.toml comfy::tests`: 6/6 bestanden. Paket-Allowlist, AMD-Kompatibilitätsmodus, Archivschutz, Versionsparsing und zusätzliche Modellpfade bleiben grün.
- Der neue Workflow-Test bildet einen internen Pfad mit `/` auf den exakten von ComfyUI gemeldeten Windows-Namen mit `\` ab, bestätigt die Scheduler-Auswahl und weist unbekannte Werte ab.
- Checkpoint, LoRA, Sampler und Scheduler werden vor dem POST auf `/prompt` gegen die lokale `object_info`-Antwort aufgelöst. Ablehnungsantworten sind auf 16 KiB begrenzt, Steuerzeichen werden entfernt, und die Details bleiben ausschließlich in lokalem Auftrag und Runtime-Protokoll.
- Ein echter WAI-Illustrious-Lauf auf dem ROG Ally wurde auf dem Entwicklungsgerät nicht ausgeführt.
- Frontend-Produktionsbuild sowie optimierter Rust-/Tauri-Release-Build und Inno-Installer: bestanden. Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `d5ec859fb1dfee512e8090f70358c5c09e72baf9124ab31df2ff874da2200e97`, ZIP `f1cabc6740a7c2ef3f86d0c8de09d2e37e5905f7724ede9efce6c48e3f91fea9`, Installer `0d581f9ce76953810be9fcf6f2597392e67bb4a1ae02b14846d3f1f3139fa15c`. Das signierte Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.36.7` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.7.json`.

# Releaseprüfung 0.36.6 – 2026-09-26

- Geändert ist ausschließlich die Auswahl und Beschriftung des im Bildstudio angezeigten Auftrags. Ohne explizite Auswahl fällt die Ansicht nur noch auf laufende beziehungsweise wartende Aufträge zurück; ein terminaler historischer Fehler wird nicht automatisch eingeblendet.
- Historische Aufträge bleiben in „Letzte Aufträge“ erhalten und lassen sich bewusst öffnen. Ihre Meldung ist als Fehler des gespeicherten Auftrags gekennzeichnet.
- Frontend-Produktionsbuild sowie optimierter Rust-/Tauri-Release-Build und Inno-Installer: bestanden. Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `ce0a53fa500ec8b0e4c543799b85875d6e789be9b5b916b8949b0d7f8b6658c2`, ZIP `e9f400e31aeff6a367f277a2bb889f9607c05e700e70376473c13ba7c1a0d2a6`, Installer `b2ac81b809e3d1fe96806e0e6af28cc52f12fbbecf813df8ba37f3bb14ada0e7`. Das signierte Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Rust-, ComfyUI- und Ressourcenplaner-Tests wurden nicht erneut ausgeführt, weil diese Pfade gegenüber dem vollständig geprüften Release 0.36.5 unverändert sind. Die native visuelle Kontrolle auf dem ROG Ally bleibt offen.
- Veröffentlichung: `v0.36.6` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.6.json`.

# Releaseprüfung 0.36.5 – 2026-09-26

- `cargo test --manifest-path src-tauri/Cargo.toml image_engine::tests`: 6/6 bestanden. ComfyUI verwendet den neuen nicht gemessenen Ressourcenpfad; der native Adapter reserviert weiterhin Checkpoint-Größe plus 1 GiB.
- `cargo test --manifest-path src-tauri/Cargo.toml resources::tests`: 2/2 bestanden. Ein nicht gemessener Auftrag wird auch bei einem sehr niedrigen freien RAM-Wert zugelassen, bleibt aber an FIFO, Parallelitätsgrenze und GPU-Exklusivität gebunden.
- Ein echter WAI-Illustrious-Lauf auf dem ROG Ally wurde auf dem Entwicklungsgerät nicht ausgeführt. Eine danach auftretende ComfyUI-/ROCm-Speichermeldung wäre eine reale Laufzeitgrenze und wird anhand des lokalen Protokolls untersucht.
- Frontend-Produktionsbuild sowie optimierter Rust-/Tauri-Release-Build und Inno-Installer: bestanden. Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `f81ef733fa28ef3ce1c1ae96a5f679e4a9e7bc439d71627f786acbae45b2cfbf`, ZIP `be1e4f96ff26489cf342b05965163382eee2b9482a08df68194658c8de527835`, Installer `c6c1c152e471505849ad92fdc3c43548af067f430bc08cadba399b060bfac56b`. Das signierte Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.36.5` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.5.json`.

# Releaseprüfung 0.36.4 – 2026-09-26

- `cargo test --manifest-path src-tauri/Cargo.toml image_engine::tests`: 6/6 bestanden. Der neue Test bestätigt für ComfyUI eine feste 512-MiB-Auftragsreserve und für den nativen Adapter weiterhin Checkpoint-Größe plus 1 GiB.
- `cargo test --manifest-path src-tauri/Cargo.toml resources::tests`: 2/2 bestanden. Reservierung, Sicherheitsreserve, Abweisung und Freigabe des gemeinsamen Planers bleiben abgedeckt.
- Ein echter WAI-Illustrious-Lauf auf dem ROG Ally wurde auf dem Entwicklungsgerät nicht ausgeführt. Falls ComfyUI/ROCm dort selbst einen Speicherfehler meldet, ist das eine reale Laufzeitgrenze und wird anhand des lokalen ComfyUI-Protokolls weiter untersucht.
- Frontend-Produktionsbuild sowie optimierter Rust-/Tauri-Release-Build und Inno-Installer: bestanden. Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `5526a58ae8cab176a1144c60a2e25b89c11762167609114c72c2a9b04418b520`, ZIP `820d51383cab514a1c88c142700c1909a9dbd6d9a0b0d605a7c7c5eaaabd163c`, Installer `52fe3ab832fba23c75cf1dc495c9a75c111dfe1d81f23064f9d917335de39ef6`. Das signierte Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.36.4` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.4.json`.

# Releaseprüfung 0.36.3 – 2026-09-26

- `cargo test --manifest-path src-tauri/Cargo.toml comfy::tests`: 5/5 bestanden. Paket-Allowlist, AMD-Kompatibilitätsmodus, Versionsparsing und Archivpfadschutz bleiben grün.
- Der neue Pfadtest erzeugt eine lokale Modellstruktur mit Apostroph im Ordnernamen, schreibt die zusätzliche ComfyUI-YAML sicher, prüft korrektes YAML-Escaping und bildet `hf-download/wai.safetensors` relativ ab. Eine Datei außerhalb des freigegebenen Modellordners wird abgewiesen.
- `npm.cmd run build`: bestanden. Die korrigierte zweisprachige Laufzeitmeldung und das Frontend-Bundle kompilieren.
- ComfyUI erhält den Pfad nur bei einem von Local Studio verwalteten Start über `--extra-model-paths-config`; extern laufende Instanzen werden nicht verändert. Ein echter WAI-Illustrious-Generierungslauf auf dem ROG Ally wurde auf dem Entwicklungsgerät nicht ausgeführt.
- Optimierter Rust-/Tauri-Release-Build und Inno-Installer bestanden. Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `b7734150e420e739d0f24afc58c8ae023ce0bd9caa7605854e6accf8f6547adf`, ZIP `55e70a7b325eb9c40a83a8cdd602bfe3452be8a3306efcfa90d83a998fabc624`, Installer `3ece4ebdbe30add95a458d6e5707c919d0f0fdc00266530328f0fd0682d7a3a7`. Das signierte Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.36.3` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.3.json`.

# Releaseprüfung 0.36.2 – 2026-09-26

- `cargo test --manifest-path src-tauri/Cargo.toml downloads::integration_tests`: 6/6 bestanden. Pause/Fortsetzung, Abbruch, Hashfehler, Priorisierung, Neustartwiederherstellung und automatische Bibliotheksübernahme bleiben gemeinsam abgedeckt.
- Der neue Integrationstest lädt eine minimale gültige GGUF-Datei über den echten lokalen HTTP-/Download-/Hash-/Veröffentlichungspfad. Direkt danach enthält `model-library.sqlite3` genau den Modelleintrag. Nach dessen Entfernung wird derselbe abgeschlossene Download beim erneuten Start automatisch nachgetragen.
- `npm.cmd run build`: bestanden. Die ergänzte zweisprachige Fehlermeldung und alle bestehenden Frontend-Aufrufe kompilieren.
- Ein echtes großes Hugging-Face- oder Civitai-Modell wurde nicht erneut übertragen.
- Optimierter Rust-/Tauri-Release-Build und Inno-Installer bestanden. Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `bc2cad5473f4f64598d7d046b9ecbfc0306d42963531223ba0dc902ba5414698`, ZIP `2a52f1eb2b3f1b5297eaa895a896726da96612fbc454ee0df5a503793f237de0`, Installer `ab81cb1e4f7d1e3e38329e9b4d2c78f5c211c56a76e3443ccdf83cc23209d48b`. Das signierte Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.36.2` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.2.json`.

# Releaseprüfung 0.36.1 – 2026-09-26

- `npm.cmd test -- src/download-overview.test.ts`: 6/6 bestanden. Abgedeckt sind bytegewichtete Zusammenfassung, Begrenzung ungültiger Messwerte, unbekannte Gesamtgrößen und die vorhandene Restzeitanzeige.
- `npm.cmd run build`: bestanden. TypeScript und Vite-Produktionsbundle kompilieren mit der dauerhaft aktualisierten kompakten Fortschrittsanzeige.
- Kein echter Modelldownload wurde für diese reine Oberflächenänderung erneut übertragen; eine native visuelle Abnahme der Leiste bleibt offen.
- Optimierter Rust-/Tauri-Release-Build und Inno-Installer bestanden. Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `2eec0653c25555112e80f85eca7e491017a94fa311c5cd321991f10dd2ac1f83`, ZIP `e201f4a203ce8c130551988fc99b668b4ee949b87fe620f0198334c8e183a6df`, Installer `b9ca603dc933f1c140f67eadefd5d491fffe37cb53819a04154becc72ff331d7`. Das signierte Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.36.1` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.1.json`.

# Releaseprüfung 0.36.0 – 2026-09-26

- `npm.cmd run build`: bestanden. Menü, Dialog, typisierte IPC-Aufrufe und Produktionsbundle kompilieren.
- `cargo test ... bug_report::tests`: 2/2 bestanden. Persönliche Pfade und Geheimniszeilen werden entfernt; die vorausgefüllte GitHub-URL bleibt auch bei maximal langen Eingaben begrenzt und enthält nur die Zusammenfassung.
- `scripts/desktop.ps1 check`: Rust-/Tauri-Compilercheck bestanden. Die drei neuen Befehle besitzen eigene automatisch erzeugte Berechtigungen und sind nur im lokalen Haupt-Webview erlaubt.
- Der Bericht enthält keine Prompts, Medien, Projekt-/Datenbankinhalte oder Zugangsdaten. GitHub erhält erst nach der ausdrücklichen Schaltfläche eine vorausgefüllte Zusammenfassung; die Vollversion bleibt lokal und kann dort angehängt werden. Vollautomatisches Absenden erfordert später einen eigenen Empfangsdienst oder eine GitHub-OAuth-App.
- Release-Build bestanden. Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `84ff3e24f93371c3e0f302caec356f0d7a00f597d7722325f7bb3dbe64b8a7b0`, ZIP `7669e874cac4ca7b515d565c7298da866838c206b9d055cc348e8fe91163d692`, Installer `2c67d19708939642c38f0c5660a48e8111e8b143b3514ee35b697edcd45483df`. Signiertes Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.36.0` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.36.0.json`.

# Releaseprüfung 0.35.5 – 2026-09-26

- Reales ROG-Ally-Protokoll ausgewertet: `gfx1103`, ROCm 7.2 und PyTorch 2.9.1 werden erkannt; der Prozess endet beim GPU-Tensor in `aotriton_supported()` mit Windows-Ausnahme `0xC0000005` aus `amdhip64_7.dll`.
- `cargo test ... comfy::tests`: 4/4 bestanden. Die AMD-Paketerkennung und der daraus folgende sichere Attention-Modus sind abgedeckt; NVIDIA-, Intel- und CPU-Starts erhalten das zusätzliche Argument nicht.
- Ein zusätzlich angestoßener vollständiger Rust-Lauf bestand 178 Tests und scheiterte bei einem unveränderten Windows-Anmeldespeicher-Test mit `secret_store`; ein Test blieb wie vorgesehen ohne Symlink-Berechtigung ignoriert. Der gezielt erneut ausgeführte ComfyUI-Bereich ist vollständig grün.
- Ein erneuter Start auf dem ROG Ally bleibt nach Installation dieses Builds auf dem Zielgerät zu prüfen.
- Frontend-Produktionsbuild und optimierter Rust-/Tauri-Release-Build bestanden. Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `4de5b2e7af4334aa2b1ef1658c65c218568bb4225514f6ef45c761cbe5037cb1`, ZIP `fba850e1649ab5dbb4a9e603f118854c440306cd37bea8d8794fa03dcaee7485`, Installer `e2f75d07be7466810fa4c8f6b14ebbbca884a782e4b5b66ea0d91ca8da954c7e`. Signiertes Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.35.5` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.35.5.json`.

# Releaseprüfung 0.35.4 – 2026-09-26

- Portabler Start verwendet jetzt den offiziellen `python.exe -s ComfyUI/main.py --windows-standalone-build`-Modus zusammen mit den bestehenden Loopback-, Port-, Auto-Launch- und API-Node-Grenzen. Ausgabe und Fehlerausgabe gehen ausschließlich in ein lokales 64-KiB-begrenztes Anzeigeprotokoll; der Prozess bleibt an die Windows-Jobgruppe gebunden.
- Frühes Prozessende wird während der 30-sekündigen Startfrist erkannt. Ein Fehler beim Anlegen der Jobgruppe beendet und wartet den bereits gestarteten Kindprozess, statt ihn unbeaufsichtigt weiterlaufen zu lassen.
- `npm.cmd run build`: bestanden. `npm.cmd test -- src/startup-update.test.ts`: 12/12 bestanden. `scripts/desktop.ps1 check`: Rust-/Tauri-Compilercheck bestanden.
- Ein echter Start auf dem ROG Ally konnte auf dem Entwicklungs-PC nicht ausgeführt werden. Der neue lokale Logpfad legt einen verbleibenden offiziellen AMD-/ROCm- oder Treiberfehler offen, ohne Daten zu übertragen.
- Release-Build bestanden. Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `5155a1c55dc152f1ba736d835ef529e21bfa8381802fea9d3f943debb6de8c8f`, ZIP `c463252857535f7da1f159178a49755414d77f4403c194652df86b82a3fa8a60`, Installer `6b74c066f2c582fd5e59e5cc5505451e9ec23a6489f7a0b466b360cd69316317`. Signiertes Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.35.4` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.35.4.json`.

# Releaseprüfung 0.35.3 – 2026-09-26

- Geändert sind ausschließlich die beiden Windows-`tar.exe`-Starts für Prüfung und Extraktion des bereits hashgeprüften ComfyUI-Archivs. Beide erhalten jetzt `CREATE_NO_WINDOW`; Argumente, Archivprüfung, Zielpfad und Installationsstatus bleiben unverändert.
- Rust-/Tauri-Compilercheck und Release-Build bestanden. Die in 0.35.2 vollständig geprüfte AMD-Archivdatei, Frontend-, Medien- und Update-Center-Suiten wurden für die reine Prozessfensterkorrektur nicht erneut ausgeführt.
- Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `5e78c3c7f385d2a496b9227f8e5a18cef93fcee6e1e740582e9e2c4e9c3290bc`, ZIP `a810d275b00470a8908ae5aba3a21dfc23fb94e1b14b35e56f19124421f0b066`, Installer `21702397edc45cf5d8b1b1a17b4f753765c14e3f9d0e47da94bce9dd1ae26cf8`. Signiertes Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.35.3` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.35.3.json`.

# Releaseprüfung 0.35.2 – 2026-09-26

- Echtes offizielles AMD-Paket v0.37.0 vollständig heruntergeladen; 1.595.844.037 Bytes und SHA-256 `563da2462a866f8fdf8ccd091a8c0e185e785394408735f8e99647593a67dd79` stimmen mit dem GitHub-Release überein.
- Exakte Windows-`tar.exe`-Dateiliste geprüft: 69.154 Einträge, davon 3.666 offizielle AOTriton-`.aks2`-Kerneldateien mit genau einem `*`. Die korrigierte Regel akzeptiert die vollständige echte Liste; beliebige Wildcards unter `custom_nodes`, doppelte Sternchen, Traversal, absolute Pfade, Laufwerkspfade und Windows-Gerätenamen bleiben abgewiesen.
- Archiv vollständig mit derselben Windows-Archivfunktion entpackt: 69.154 Elemente, null Reparse Points, vorhandene `python_embeded/python.exe` und `ComfyUI/main.py`. Das Sternchen wird auf NTFS als `＊` abgelegt.
- `cargo test --manifest-path src-tauri/Cargo.toml comfy::tests`: 3/3 bestanden. Rust-/Tauri-Compilercheck und Release-Build bestanden. Unveränderte Frontend- und Mediensuiten wurden nicht wiederholt.
- Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `11a3c6f6b15293b5d879dfa6a0691d43d21acadb6214bbf31b46d4d58adb18f7`, ZIP `cc57d932f1526a196f11c1ca7599545a99603829999b412ffe0abb0bb40de31c`, Installer `4197ff9deaf27f7946b591e9cf1197d82c55aab3dae2493cca860f43c01ee0ab`. Signiertes Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.35.2` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.35.2.json`.

# Releaseprüfung 0.35.1 – 2026-09-26

- Fehlerursache reproduziert: Die vorhandene offizielle ComfyUI-Installation enthält relative PyTorch-Pfade bis 206 Zeichen; mit dem Archivwurzelordner überschreiten diese die alte, sachlich falsche Gesamtgrenze von 220 Zeichen.
- `cargo test --manifest-path src-tauri/Cargo.toml comfy::tests`: 3/3 bestanden. Der erweiterte Archivtest akzeptiert sichere verschachtelte Pfade über 220 Zeichen und eine Windows-Listung mit nicht-UTF-8-Dateinamen. `..`, absolute Pfade, Laufwerkspfade und reservierte Windows-Gerätenamen bleiben abgewiesen.
- Unveränderte Frontend-, Bildgenerierungs-, Galerie- und Update-Center-Suiten werden für diese isolierte Backendkorrektur nicht wiederholt. Ein erneuter vollständiger Download des mehrere Gigabyte großen offiziellen Pakets wurde im Quelltest nicht ausgeführt.
- Release-Build bestanden. Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `9e117a959963fea65eabc14e2b4fe1ea30d5b64d22e10667182e82b12e2d5f5d`, ZIP `da3590b470bd3df329f4639f137ca976affdb8706af7bcefafb5ad3ea58dde93`, Installer `3b42fb645e2038649824c799f2da02a0a3a326aff208f1bbc9fc3303761dddf7`. Signiertes Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.35.1` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.35.1.json`.

# Releaseprüfung 0.35.0 – 2026-09-26

- Geändert sind der direkte ComfyUI-Updater, seine explizite Tauri-Berechtigung, Status-/Loganzeige und die Sperre gegen parallele Bildaufträge. Unveränderte KI-, Galerie-, Medien- und Installer-Suiten werden nicht allein wegen dieses Updates wiederholt.
- `npm.cmd run build`: bestanden. `npm.cmd test -- src/startup-update.test.ts src/download-overview.test.ts`: 14/14 Tests bestanden.
- `node scripts/check-update-dialog.mjs`: 5/5 Browser-Szenarien in Edge bestanden. Der neue Fall prüft den bewussten direkten ComfyUI-Start, genau einen IPC-Aufruf, laufenden Status, sichtbares Log, gesperrtes Schließen und den Abschlusszustand. Local-Studio-Download, Abbruch, Integritätsfehler und portabler Downloadpfad bleiben abgedeckt.
- `scripts/desktop.ps1 check`: Rust-/Tauri-Compilercheck einschließlich generierter `comfy_update`-ACL bestanden. `cargo test --manifest-path src-tauri/Cargo.toml comfy::tests`: 3/3 bestehende ComfyUI-Sicherheits-/Datenparsertests bestanden.
- Der echte offizielle Updater wurde nicht gegen die persönliche ComfyUI-Installation ausgeführt; ebenso keine anschließende Inferenz. Der Pfad darf nach bewusstem Klick erforderliche ComfyUI-Core-Abhängigkeiten verändern, aktualisiert aber keine Custom Nodes. Automatische Prüfung und App-Start installieren weiterhin nichts.
- Release-Build bestanden. Das portable ZIP enthält exakt 80 erlaubte Dateien; 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `70f73a8e60ad8c8a7fd1f3ce8b3d2a07cfba7f2a017caa0c017ee6e0317872de`, ZIP `800198cd94192975591377c307c63f971dd308b730a6953d0ea3a1cc9ddffed7`, Installer `4659051cf7ce2e82f3007e86bb99d4b16c0b3ba39b447ed8e3c4edabab2e99de`. Signiertes Manifest stimmt mit eingebettetem öffentlichen Schlüssel, Version, URLs, Größen und Hashes überein.
- Veröffentlichung: `v0.35.0` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.35.0.json`.

# Releaseprüfung 0.34.0 – 2026-09-26

- `npm.cmd run build`: bestanden. `npm.cmd test -- src/startup-update.test.ts src/download-overview.test.ts`: 14/14 Tests bestanden; neu sind gemeinsame automatische Local-Studio-/ComfyUI-Prüfung, Benachrichtigung bei einem ComfyUI-Update und das Überspringen der Netzwerkprüfung ohne Installation.
- `cargo test --manifest-path src-tauri/Cargo.toml comfy::tests`: 3/3 Tests bestanden. Versionen werden strikt numerisch validiert, aus der lokalen Python-Quelldatei nur als Text gelesen und nicht ausgeführt; Paket-Allowlist und Archivpfadschutz bleiben bestanden.
- `scripts/desktop.ps1 check`: Rust-/Tauri-Compilercheck und ACL-Erzeugung für `comfy_update_check` bestanden.
- `node scripts/check-update-dialog.mjs`: 5/5 Browser-Szenarien in Edge bestanden. Geprüft wurden beide Update-Spalten, eine gemeinsame automatische Einstellung, die explizite ComfyUI-Updater-Aktion, Local-Studio-Download nur einmal, Abbruch, Integritätsfehler und der portable GitHub-Pfad.
- Ein echtes ComfyUI-Update und eine anschließende Inferenz wurden nicht ausgeführt. Die automatische Prüfung installiert weder Local Studio noch ComfyUI und aktualisiert keine Custom Nodes.
- Releasepakete: optimierte EXE und Inno-Installer erfolgreich gebaut. Portable ZIP mit 80 erlaubten Dateien und 77 geprüften Runtime-Dateien. EXE SHA-256 `6cf74645a92f5c44ec685237748de1e032068a5ea5366bcb3b69a6aef9d584ff`, ZIP `a5ad9ca3c2cfd3a3efc133f4404314cf65e5ad359924ac6ae169eda4079a62ab`, Installer `5f54e4a8dce98c4d508c1bf0d0ba8f9209f2be47522c23b834bbb459e73e7643`. Update-Manifest und Signatur stimmen mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.34.0` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.34.0.json`.

# Releaseprüfung 0.33.1 – 2026-09-26

- Geändert sind die ComfyUI-Einrichtungsoberfläche, ihre laufende Statusabfrage und die Darstellung des Installationsbuttons. Downloadtransport, Hashprüfung, sichere Extraktion und automatische Pfadübernahme sind gegenüber 0.33.0 unverändert.
- `npm.cmd run build`: bestanden; TypeScript und Vite-Produktionsbuild erfolgreich. `npm.cmd test -- src/download-overview.test.ts`: 2/2 Tests bestanden. `scripts/desktop.ps1 check`: Rust-/Tauri-Compilercheck bestanden.
- Der vollständige ComfyUI-Paketdownload und eine reale Inferenz wurden nicht wiederholt. Die gezielte Prüfung deckt Kompilierung und direkte Downloadanzeige-Abhängigkeiten ab; eine native visuelle Abnahme des sich füllenden Buttons bleibt offen.
- Releasepakete: optimierte EXE und Inno-Installer erfolgreich gebaut. Portable ZIP mit 80 erlaubten Dateien und 77 gegen ihre Manifeste geprüften Runtime-Dateien. EXE SHA-256 `bf8c27a2361d4c145489d020eb55abb655ca3c14dcf6ae34cbeb1966bb2c29a4`, ZIP `283ee1ff5c4a1c31ef2668532384ca4de346b40eda19612c882e69ff74001298`, Installer `b08e46d48cd5088f9bc78df936fd37f24731b4f02c9af15ff5bffba425117de6`. Signiertes Update-Manifest stimmt mit Version, URLs, Größen, Hashes und eingebettetem öffentlichen Schlüssel überein.
- Veröffentlichung: `v0.33.1` ist öffentlich und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.33.1.json`.

# Releaseprüfung 0.33.0 – 2026-09-26

- Frontend: `npm.cmd run build` bestanden. Der direkte Test der Downloadübersicht bestand 2/2 Tests; bestehende Restzeitberechnung und Zustandsdarstellung bleiben intakt.
- Rust/Tauri: `scripts/desktop.ps1 check` bestanden. Die zwei neuen ComfyUI-Tests für die feste Paket-Allowlist und gegen ausbrechende bzw. absolute Archivpfade bestanden.
- Offizielle Quelle: GitHub-Release `ComfyUI v0.37.0` stellte am Prüftag alle vier erwarteten Windows-Pakete mit plausibler Größe und SHA-256-Digest bereit. Es wurde dabei keine Paketdatei geladen.
- Releasepakete: optimierte EXE und Inno-Installer erfolgreich gebaut. Das portable ZIP enthält 80 erlaubte Dateien; alle 77 Runtime-Dateien stimmen mit ihren Manifesten überein. EXE SHA-256 `41f7a2852104affd980a485195bc97bcf7c0b61f9a83b810ea9eb5e5416684da`, ZIP `300d28d9dda2e820bdaa5300127b461f89f478a116b1c27e9beb6d50840c4664`, Installer `634698d95674ff3c40c31452bbcee8c9cffc4090b65ff0077b92a6541d5507a1`.
- Veröffentlichung: `v0.33.0` ist öffentlich, kein Entwurf und keine Vorabversion und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf Asset-Digests, Größen, SHA-256-Werte und die Update-Signatur stimmen. Nachweis: `.artifacts/github-release-verification-0.33.0.json`.
- Offen: Ein echter Mehrgigabyte-Download, Entpacken des vollständigen Pakets mit Windows `tar.exe`, Start der frisch installierten Engine und reale Bildinferenz wurden nicht Ende-zu-Ende ausgeführt. Unveränderte Galerie-, Projekt-, Assistent- und Installer-Installations-/Deinstallationssuiten wurden nicht wiederholt.

# Releaseprüfung 0.32.0 – 2026-09-26

- Frontend: `npm.cmd run build` bestanden; 15 Testdateien mit 57/57 Tests bestanden. Darin zehn Tests für die automatische Startprüfung: einmalige verzögerte Prüfung, automatisches Öffnen bei verfügbarem Update, bereits bekannter Updatezustand, Warten auf andere Dialoge, Abbruch/Unmount, deaktivierte Einstellung und Netzwerkfehler.
- Rust: Die breite Suite erreichte 174 bestandene Tests, einen planmäßig ignorierten Symlinktest und einen fehlgeschlagenen unveränderten Windows-Anmeldespeicher-Test (`secret_store`). Die direkt betroffenen Module wurden anschließend separat vollständig bestanden: Civitai 6/6, GIF 2/2, Projekte 9/9, Assistent 1/1 und Updater 7/7. Der Anmeldespeicherfehler wird nicht als Produktregression oder als bestanden gewertet.
- Sperrentfall: Öffentliche Privacy-Befehle und Tauri-Berechtigungen entfernt; keine Altersabfrage, PIN/Passwort-, Entsperr-, Sperr- oder `privacy_locked`-Pfade verbleiben in Frontend, Desktop-IPC oder aktivem Testharness. Vorhandene Formatkennzeichnungen werden durch eine wirkungslose Kompatibilitätsschicht gelesen und nicht für Zugriffsentscheidungen verwendet.
- Nativer Release-Lauf: Die exakt paketierte EXE bestand 3/3 fokussierte Prüfungen in einem isolierten Profil: Version 0.32.0 startet, kein 18+-Bedienelement, kein öffentlicher Sperrbefehl, automatische Updateeinstellung bleibt gespeichert, der signierte GitHub-Kanal antwortet und es traten keine unbehandelten Frontendfehler auf. Nachweis: `.artifacts/native-1790418920701/report.json`.
- Pakete: EXE SHA-256 `f135e1e6a2406338dd507fb7964eff2895b82dca6e7209a31e864143b3c22881`, Installer `94c0b56944830762c6e3891c8bd6aa1c852b59dff36be6cdfabfeb7a116f03ee`, Portable-ZIP `bbf69781bea3e67c24e04655a01d6febc52a83a0f33e1b6802fab280652b39ac`. ZIP enthält 80 erlaubte Dateien; alle 77 Runtime-Dateien stimmen mit ihren Manifesten überein. Signatur, Manifestversion, Release-URLs, Größen und Hashes wurden lokal geprüft. Nachweis: `.artifacts/package-bytes-verification-0.32.0.json`.
- Veröffentlichung: `v0.32.0` ist öffentlich, kein Entwurf und keine Vorabversion und als Latest markiert. Installer und Portable-ZIP wurden vollständig von GitHub zurückgeladen; alle fünf veröffentlichten Asset-Digests und die Update-Signatur stimmen. Tag `v0.32.0` verweist auf Commit `a88c198`. Nachweis: `.artifacts/github-release-verification-0.32.0.json`.
- Nicht wiederholt: echte Bild-/Video-/Chat-Inferenz, Modellqualität, Installer-Installation/Deinstallation, Zweit-PC-, GPU- und Langzeitmatrix. Diese Bereiche sind unverändert. Ein älterer umfangreicher Menütest erreichte den neuen Sperrentfall-Nachweis, scheiterte danach an einer bereits vorhandenen fehlerhaft codierten Ellipsenbeschriftung im Testharness; dafür wurde der fokussierte 0.32.0-Nativtest erfolgreich ausgeführt.

# Releaseprüfung 0.31.0 – 2026-09-26

- `npm.cmd test -- --run`: 55/55 Frontendtests in 15 Dateien bestanden. Neu geprüft wird die strenge Direktdownload-Zulassung für primäre Safetensors-Dateien mit SHA-256 und zwei erfolgreichen Civitai-Scans.
- `npm.cmd run build`: TypeScript und Vite-Produktionsfrontend bestanden. Bestehende Warnung zum JavaScript-Chunk über 500 kB.
- `scripts/desktop.ps1 check`: Rust-Compilercheck mit Tauri-ACL-Generierung bestanden.
- Gezielte Rusttests: 6/6 Civitai-/Danbooru-Tests und 10/10 Download-, Hash-, Pause-, Resume-, Abbruch- und Recovery-Tests bestanden. Keine vollständige unveränderte Rustsuite wiederholt.
- Live-Metadatenprüfung: öffentlicher Civitai-Endpunkt lieferte Modell, Version, primäre Safetensors-Datei, Größe, SHA-256 und offizielle Downloadadresse im erwarteten Format. Der erste Download-Redirect wurde nur als Header gelesen und führte auf den fest zugelassenen Civitai-R2-Host; keine Modelldatei wurde geladen.
- Exakte Release-EXE in isoliertem Profil: 4/4 gezielte native Prüfungen bestanden. ComfyUI-Statusbefehl ist im lokalen Hauptfenster erlaubt; echte Civitai-Suche und Modelldetail über typisierte IPC; Civitai-Quelle, Filter und Treffer in der Modellbibliothek; keine unbehandelten Frontendfehler. Bericht: `.artifacts/native-1790387302103/report.json`.
- Release-Build: optimierte Tauri-EXE, vier vorhandene geprüfte Runtime-Ordner und Inno-Installer erfolgreich erzeugt.
- Paketprüfung: EXE, Installer und ZIP stimmen bytegenau; ZIP enthält exakt 80 erlaubte Dateien. Alle 77 Runtime-Dateien entsprechen ihren Manifesten. EXE SHA-256 `13954ab46c06e97013e7bbf4bfcec83201c6c63d3c088bf12062c6c3dec5eef7`, Installer `d19db9070dce055d5dc4011aec03afddf473f63021d6a345386a09137d5821ed`, ZIP `56fcd62d131d7f8d25ed49f0c4f50522b2acb01f7a0af2b6609bfc679ced2219`. Nachweis: `.artifacts/package-bytes-verification-0.31.0.json`.
- Veröffentlichung: v0.31.0 ist öffentlich, kein Entwurf und keine Vorabversion und als Latest markiert. `verify-published-release.mjs` hat Signatur und öffentlichen Schlüssel geprüft, Installer und Portable-ZIP vollständig zurückgeladen und alle fünf GitHub-Asset-Digests mit den lokalen Dateien verglichen. Alles stimmt überein. Nachweis: `.artifacts/github-release-verification-0.31.0.json`.
- Offen: kein mehrgigabytegroßer echter Civitai-Download, kein geschützter/API-Key-Download, keine echte ComfyUI-Inferenz und keine Installation/Deinstallation des finalen Setups. Die Windows-Dateien sind nicht Authenticode-signiert.

# Releaseprüfung 0.30.0 – 2026-09-26

- `npm.cmd run build`: bestanden; finale Version 0.30.0, TypeScript und Vite-Produktionsfrontend. Bestehende Bundlegrößenwarnung.
- `npm.cmd test -- --run`: 54/54 Frontendtests in 14 Dateien bestanden.
- Release-Build: optimierte Tauri-EXE, vier vorhandene geprüfte Runtime-Ordner und Inno-Installer erfolgreich erzeugt.
- Exakte portable Release-EXE in isoliertem Profil: **16/16 native Prüfungen bestanden**. Der neue direkte Test öffnet Create, bestätigt alle vier Studios, wechselt per Pfeiltaste und öffnet anschließend wieder die Bildgenerierung. Start, Einrichtung, Settings, Jobworker, Persistenz, Recovery und sicherer Exit bestanden ebenfalls; keine unbehandelten Frontendfehler. Bericht: `.artifacts/native-1790385187221/report.json`.
- Visuelle Prüfung des nativen Screenshots `02-create-navigation.png`: Hauptnavigation und zweite Create-Leiste sind vollständig sichtbar, aktive Bereiche klar markiert und Bildstudio/Canvas/Galerie ohne Überlagerung angeordnet.
- Paketprüfung: EXE, Installer und ZIP stimmen bytegenau; ZIP enthält exakt 80 erlaubte Dateien. Alle 77 Runtime-Dateien entsprechen ihren Manifesten. Installer SHA-256 `ea65a0686bfd5dfb912d25d308dea7c23f192296f9aee5957fe40c3d8e53bd92`, ZIP SHA-256 `83cc76d683ba73f7739dc4abb9a559721fedd7290d1979d25785ce440b8ea316`. Nachweis: `.artifacts/package-bytes-verification-0.30.0.json`.
- Signaturprüfung: `node scripts/verify-release.mjs` bestätigt den bestehenden Ed25519-Schlüssel, Version, URLs, Größen und SHA-256 beider Pakete. Keine Authenticode-Signatur.
- Veröffentlichung: v0.30.0 ist öffentlich, kein Entwurf und keine Vorabversion und als Latest markiert. `verify-published-release.mjs` hat Signatur und öffentlichen Schlüssel geprüft, Installer und Portable-ZIP vollständig zurückgeladen und alle fünf GitHub-Asset-Digests mit den lokalen Dateien verglichen. Alles stimmt überein. Nachweis: `.artifacts/github-release-verification-0.30.0.json`.
- Nicht wiederholt: vollständige Rustsuite, echte ComfyUI-Inferenz, Live-Civitai-/Danbooru-Aufrufe sowie Installer-Installation/-Deinstallation. Diese Bereiche sind gegenüber 0.29.0 unverändert; dessen vorhandene Nachweise werden nicht als neue 0.30.0-Prüfung ausgegeben.

# Öffentlicher Updatekanal 0.28.0 geprüft (2026-09-19)

`node scripts/verify-published-release.mjs` erfolgreich: neuester öffentlicher Release ist v0.28.0, kein Entwurf/Prerelease. Ed25519-Signatur des öffentlichen Manifests gültig. Installer und portable ZIP vollständig öffentlich heruntergeladen; Größen und SHA256 stimmen mit Manifest und lokalen Paketen überein. Alle fünf GitHub-Asset-Digests stimmen ebenfalls. Nachweis: .artifacts/github-release-verification-0.28.0.json. Release-Tag zeigt auf f1e850a66d1a5ba110f25e3329a0760167be6840. Keine erneuten Funktionstests oder Builds nötig.

# Historisch: GitHub-Entwurf 0.28.0, Upload vollständig geprüft (2026-09-19)

Release-Entwurf 391874618 enthält alle fünf Dateien vollständig (Status uploaded). Größen und GitHub-SHA256 stimmen mit den lokalen Artefakten überein. Nachweis: .artifacts/github-draft-verification-0.28.0.json. Noch kein öffentlicher Release und keine öffentliche Downloadprüfung; Commit/Push des zugehörigen Quellstands wartet nach automatischer Freigabeablehnung auf ausdrückliche Nutzerzustimmung. Lokaler Installer und Portable sind fertig verfügbar.

# Build 0.28.0: gezielte Abnahme (2026-09-19)

- Windows-Release-Build und Inno-Installer erfolgreich: .artifacts/build28-desktop.log. Frontend-/TypeScript-Build enthalten; bestehende Bundle-Größen-/Linkerhinweise unverändert.
- Native Prüfung der finalen EXE: **5/5 bestanden**, .artifacts/native-1789781414805/report.json. Projekt erstellen und gespeicherte Projektdatei über die Startseite wieder öffnen, Dialogfeld unter Beschriftung, explizite Größenkorrektur und 4-MP-Felder, Prompt/Negativ-Prompt, Bereichsfilter mit richtigen Aufgaben und keine unbehandelten Frontendfehler. Vorlauf scheiterte nur am Testselektor für das Aufgabenfeld; Selektor korrigiert, Produktcode unverändert. Test-EXE und finale Release-EXE SHA256 identisch: f9094e9a89f131334d515e9d2e7364a9134c60b1fd3ce951cc7810634e2e264f.
- Update-Dialog: **5/5 Browserfälle bestanden**, .artifacts/update-popup-browser.json. Abbrechen ohne Download, genau ein Download und Installation nur bei ready, Abbrechen vor verspätetem ready, Integritätsfehler, englischer Portable-Dialog und Escape. Simulierte Update-IPC-Antworten, kein echter Installerstart. Der zuvor unvollständige Vite-Devserver-Test ist durch eine direkt gebündelte isolierte Browserfixture ersetzt; kein Produktfix erforderlich.
- Vorhandene gezielte Nachweise für unveränderte Logik wiederverwendet: 8 Startupdate-, 7 Größen/Klassifizierungs- und 4 HF-Frontendfälle sowie 5 Bildengine- und 2 HF-Rustfälle, siehe Abschnitte darunter. Keine erneute KI-/Editor-/Installer-Gesamtsuite.
- Paket-Byteprüfung erfolgreich: .artifacts/package-bytes-verification-0.28.0.json. ZIP exakt 80 erlaubte Dateien, vier Runtime-Manifeste und Programmdatei stimmen, keine Modelle oder Nutzerdaten. Installer 83.199.041 Bytes, ZIP 128.281.481 Bytes. Installer-SHA256 c945184ec37ad6a3d3594442369b5ac40833357d6b22256a4a1cf435ad4d9ad5; ZIP-SHA256 d66de4a3b2145db8053112b3ec7b2ba343926e13768187bfa36a12168fe538f4.
- Signatur-/Releaseprüfung erfolgreich: node scripts/verify-release.mjs bestätigt bestehenden Ed25519-Schlüssel, Versionen, URLs, Größen und Hashes. Keine Authenticode-Signatur.
- Reale 4-MP-Generierung und vollständige native Generierungs-/18+-Sperrstrecke bleiben offen; keine vollständige Produktabnahme behauptet. Release-Hinweise legen dies offen. Öffentliche Veröffentlichung/Downloadprüfung folgt separat.

# Releaseprüfung 0.29.0 – 2026-09-26

- `npm.cmd run build`: bestanden; finale Version 0.29.0, TypeScript und Vite-Produktionsfrontend. Bestehende Bundlegrößenwarnung.
- `npm.cmd test -- --run`: 54/54 Frontendtests in 14 Dateien bestanden.
- Vollständiger serieller Rustlauf außerhalb der Sandbox: 178 bestanden, 0 fehlgeschlagen, 1 ignoriert. Der ignorierte HF-Snapshot-Symlinktest verlangt Windows Developer Mode oder Symlinkprivileg; die zugehörigen Pfadgrenzen sind separat getestet. Windows Credential Manager war in diesem Gesamtlauf erfolgreich.
- Release-Build: optimierte Tauri-EXE, vier geprüfte Runtime-Ordner und Inno-Installer erfolgreich erzeugt.
- Exakte Release-EXE in isoliertem portablen Profil: 15/15 native Prüfungen bestanden. Start, First-run-Setup, Sprache/Theme/Zoom, Speicherstamm, konkurrierendes Speichern, ungültige Einstellungen, echter SHA-256-Worker, fehlende Datei, Queue-/laufender Abbruch, Persistenz, Crash-Recovery und sicherer Exit; keine unbehandelten Frontendfehler. Bericht: `.artifacts/native-1790383905953/report.json`.
- Paketprüfung: EXE im portablen Ordner und ZIP bytegleich mit der nativ geprüften Release-EXE; Installer bytegleich mit dem Build; ZIP enthält exakt 80 erlaubte Dateien. Alle 77 Runtime-Dateien entsprechen ihren Manifesten. Installer SHA-256 `33bc1a0bba7bf45c51d8fd3e1ca2e3d0ac99ca2bb052f1c1df21ef8b03370cef`, ZIP SHA-256 `a5c209a18bcb13187d8c5744cef792e010a4f5700b31ce57112e0880ea47a305`.
- Veröffentlichung: v0.29.0 ist öffentlich, kein Entwurf und keine Vorabversion und als Latest markiert. `verify-published-release.mjs` hat Signatur und eingebetteten öffentlichen Schlüssel geprüft, Installer und portable ZIP vollständig von GitHub zurückgeladen sowie Größe und SHA-256 aller fünf Assets mit den lokalen Dateien verglichen. Alles stimmt überein. Nachweis: `.artifacts/github-release-verification-0.29.0.json`.
- Nicht ausgeführt: echte ComfyUI-Inferenz mit Nutzercheckpoint/LoRAs, Live-Civitai-/Danbooru-API, native Interaktion mit beiden neuen Kind-WebViews, Installation/Deinstallation des finalen Setups und Authenticode-Signierung. Diese Grenzen stehen in den öffentlichen Release-Hinweisen.

# TODO-Arbeitspaket nach 0.28.0 – Prüfung 2026-09-26

- `npm.cmd run build`: bestanden, TypeScript und Vite-Produktionsfrontend. Bestehende Warnung zum JavaScript-Chunk über 500 kB; kein Desktop-/Installerpaket erzeugt.
- `npm.cmd test -- --run`: 54/54 Frontendtests in 14 Dateien bestanden. Darunter Tagformatierung/Zensurfilter und Downloadübersicht. Nach den letzten Browser-/LoRA-Ergänzungen `npm.cmd test -- src/TagImporter.test.ts`: 2/2 bestanden und der Frontend-Build erneut bestanden.
- `scripts/desktop.ps1 check`: Rust-Compilercheck nach allen Änderungen bestanden. `cargo test --no-run` war zuvor ebenfalls bestanden.
- Breiter Rustlauf: 173 Tests bestanden, zwei zunächst fehlgeschlagen, ein privilegierter Symlinktest planmäßig ignoriert. Der Medienbereinigungstest bestand bei direkter Wiederholung; der Windows-Credential-Test scheiterte in der Sandbox mit `secret_store` und bestand direkt außerhalb der Sandbox. Diese Wiederholungen ergeben keinen vollständig grünen einzelnen Gesamtlauf und werden entsprechend nicht so bezeichnet.
- Neue gezielte Rustnachweise: echte Zweiframe-GIF-Datei 2/2 GIF-Tests bestanden; Civitai-/Danbooru-URLgrenzen, Danbooru-Tagfelder und begrenzte LoRA-Suchparameter 4/4 bestanden; Modelllöschung, LoRA-Grenzen, gültige PNG-Ausgabe sowie bestehende Galerie-/Privacy-/Queuepfade waren im breiten Lauf bestanden.
- Nicht ausgeführt: echter ComfyUI-Start und Inferenz mit Nutzergewichten, Live-Civitai-/Danbooru-API, native Kind-WebView-/DPI-Abnahme, Installations-/Deinstallationsprüfung, portable Paketprüfung, Signierung und GitHub-Veröffentlichung. Keine Aussagen über Kompatibilität einzelner fremder Modelle oder Custom Nodes.

# Modell-Suchfilter: gezielte Prüfung (2026-09-19)

- Frontend-Build einschließlich TypeScript erfolgreich (.artifacts/hub-filters-build.log); erfasst auch die vorherige Projektformular-Layoutänderung. Bestehender Hinweis zur Bundle-Größe unverändert.
- `npm.cmd test -- src/hub-filters.test.ts`: 4 Tests bestanden (.artifacts/hub-filters-unit.log). Wechsel auf passende Aufgaben, Erhalt einer passenden Unteraufgabe, getrennte Sprach-/Chat-Kategorien, eindeutige Aufgaben und Hinweise ohne falsche Ausführbarkeitsbehauptung.
- `cargo test --offline --manifest-path src-tauri/Cargo.toml hub::tests::search_task`: 2 Tests bestanden (.artifacts/hub-filters-rust.log). Alle 20 UI-Aufgaben werden als pipeline_tag an den festen HF-Endpunkt übertragen; Suchtext und Cursor bleiben korrekt kodiert. Unbekannte/injizierte Aufgaben werden abgelehnt.
- Neue Aufgaben mit der offiziellen Hugging-Face-Aufgabenübersicht abgeglichen. Kein neuer nativer UI-/Live-Suchdurchlauf und keine Inferenzprüfung. Keine Desktop-Pakete oder Veröffentlichung erzeugt; GitHub-Version bleibt 0.27.0.

# Neues-Projekt-Formular: Layoutänderung (2026-09-19)

Screenshot und Quellcode abgeglichen: Inline-Label ohne Formularlayout war die Ursache für das schmale Feld neben der Beschriftung. JSX-Klassen und gezielte CSS-Regeln für Dialog und Startseitenformular angepasst. Keine zusätzlichen automatischen Tests, keine native Sichtprüfung und kein Build für diese kleine Layoutänderung. Die folgenden Build-Nachweise liegen davor.

# Startseiten-Projekte und eigene Größen: gezielte Prüfung (2026-09-19)

- Frontend-Build einschließlich TypeScript erfolgreich (.artifacts/home-dimensions-build.log). Erfasst den neuen Projektbereich, aktuelle Update-Popup-Änderungen, Prompt-Beschriftung und Größenfelder. Unveränderter Hinweis zur Bundle-Größe.
- `npm.cmd test -- src/model-classification.test.ts`: 7 Tests bestanden (.artifacts/home-dimensions-unit.log). Größenraster, vier Megapixel, Seitenmaximum, konkrete Sperrgründe und passende explizite Größenalternativen geprüft; bestehende Modellklassifizierung und Pfaddarstellung in derselben kleinen Testdatei ebenfalls bestanden.
- `cargo test --offline --manifest-path src-tauri/Cargo.toml image_engine::tests`: 5 Tests bestanden (.artifacts/home-dimensions-rust.log). Neue 4-MP-Grenze und weiterhin unzulässige Maße, Parameterprüfung, vorhandene Runtime-/Fortschrittsprüfungen. Ein tatsächlich kodiertes 2048 × 2048-RGBA-PNG wird durch die unveränderte begrenzte Ausgabeprüfung akzeptiert; falsche erwartete Abmessungen werden abgelehnt.
- Keine erneute native UI-Abnahme der Startseite, keine echte 4-MP-Inferenz, keine Inferenz-/Installer-Gesamtregression. Der neue Projektbereich verwendet die bestehenden Controller-/Dateidialogpfade; deren frühere Prüfung ersetzt keine neue native UI-Abnahme.
- Kein neuer Desktop-Build, kein Installer oder Release. Der verfügbare GitHub-Build bleibt 0.27.0.

# Gezielte Änderungen nach 0.27.0 (2026-09-19)

- Update-Popup: `npm.cmd test -- src/startup-update.test.ts` bestanden, 8 Fälle. Verzögerte einmalige Prüfung, neue/aktuelle/fehlerhafte Version, bestehender Dialog, Deaktivieren vor dem Start und während der Anfrage sowie Netzwerkfehler. Nachweis: .artifacts/update-popup-unit-tests.log.
- Update-Popup: `npm.cmd run build` einschließlich TypeScript erfolgreich. Nachweis: .artifacts/update-popup-frontend-build.log. Unveränderter Hinweis zur Bundle-Größe. Keine Rust-Änderung, keine erneuten Rust-/Inferenz-/Installerprüfungen.
- Isolierter Edge-Dialogtest mit simuliertem Update-IPC nicht erfolgreich abgeschlossen: erster Lauf scheiterte beim Warten auf die Fortschrittsanzeige, ein weiterer beim Laden der Testseite. Der letzte Versuch mit kontrollierter Browser-Uhr wurde bei der nächsten Nutzeranweisung beendet. Kein behaupteter UI-/Installationsnachweis; scripts/check-update-dialog.mjs bleibt ein noch zu bestätigender gezielter Test.
- Anschließende Studio-Kleinänderung (Prompt-Beschriftung, Negativ-Prompt standardmäßig offen): Quellcode angepasst; dafür keine zusätzlichen Tests oder Builds ausgeführt. Der oben genannte Frontend-Build liegt vor dieser Kleinänderung.
- Keine neue Desktop-EXE, kein Installer und kein GitHub-Release für diese Änderungen. Veröffentlichter Build bleibt 0.27.0.

# GitHub-Release 0.27.0: öffentliche Downloads geprüft (2026-09-19)

`node scripts/verify-published-release.mjs` erfolgreich: v0.27.0 ist der neueste öffentliche Release, kein Entwurf und kein Prerelease. Öffentliches Update-Manifest mit bestehendem Ed25519-Schlüssel verifiziert. Installer und portable ZIP vollständig erneut von GitHub heruntergeladen; Größen und SHA256 stimmen mit Manifest und lokalen Paketen überein. Zusätzlich stimmen die GitHub-Digests aller fünf Assets. Nachweis: .artifacts/github-release-verification-0.27.0.json. Tag und Release verweisen auf Quellcode-Commit 9808736affcd7dadf26b60d16899cfb44a4e3c09. Keine Wiederholung der Funktionstests und kein neuer Build. Veröffentlichung vom Nutzer ausdrücklich bestätigt; die RAM-bedingt offenen Generierungs-/Sperrprüfungen sind in den öffentlichen Release-Hinweisen offengelegt und bleiben offen.

# Historischer Stand: GitHub-Entwurf 0.27.0, Uploadprüfung (2026-09-19)

Alle fünf Assets des Release-Entwurfs 391865488 haben den GitHub-Status uploaded. Dateigrößen und von GitHub gelieferte SHA256-Digests wurden mit den lokalen Dateien verglichen und stimmen vollständig überein: Installer, portable ZIP, SHA256SUMS-0.27.0.txt, update.json und update.sig. Nachweis: .artifacts/github-draft-verification-0.27.0.json. Kein erneuter Download der Pakete und keine Wiederholung der Funktionsprüfungen. Die lokale Signatur-/Release-Metadatenprüfung war zuvor erfolgreich. Öffentliche Veröffentlichung und Zuordnung zum neuen Quellcode-Commit stehen noch aus; die unten dokumentierte Generierungs-/Sperrprüflücke bleibt bestehen.

# Prüfstand 0.27.0 – lokaler Build, eingeschränkte Abnahme (2026-09-19)

Der Nutzer hat Tests und einen neuen Build wieder ausdrücklich freigegeben. Die nachfolgenden älteren „nicht getestet“-Einträge sind historische Zwischenstände; maßgeblich sind diese konkreten Ergebnisse. Keine vollständige Produkt- oder Releasefreigabe.

- Frontend: [Build](.artifacts/build27-frontend-final.log) erfolgreich, [37 Tests in 10 Dateien](.artifacts/test27-frontend-final.log) bestanden. Neue Fälle prüfen Modellkategorien, ungeklärte Dateien, Auflösungsgrenzen und Windows-Pfaddarstellung.
- Rust: [167 bestanden, 0 fehlgeschlagen, 1 bereits zuvor ignoriert](.artifacts/test27-rust-final.log). Zusätzliche Fälle für vollständiges/partielles SDXL, LoRA/Encoder/ControlNet, GGUF-Metadaten und abgeschnittene Header, explizite 18+-Tags/Begleitdateien/Cache sowie manuelle Korrektur und Neustart. Temporärverzeichnis im erlaubten Workspace; Windows-Credential-Test außerhalb der Sandbox mit isoliertem Testeintrag. Anfängliche Sandbox-/Tempfehler sind nicht der finale Teststand.
- [Desktop-Build](.artifacts/build27-desktop-final.log) erfolgreich. Nicht blockierende Hinweise: Vite-Bundle größer als 500 kB und Rust-Linker-Ausgabe zu erzeugten Bibliotheksdateien.
- [Native Menüprüfung: 5/5](.artifacts/native-1789777406922/report.json): Dateiaktionen einschließlich echter Projektdateien, native Popup-Tastennavigation, Tastenkürzel, Updateabfrage, Hilfe, Zoom, Bildeditor-Undo/Redo. Gefundenen Fehler mit inerten Fenster-/Menüknöpfen bei modalen Dialogen behoben. Minimieren/Wiederherstellen im Editor sowie Titelhöhe 36 px auch bei Dialogen und 125 % geprüft. DE/EN und Hell/Dunkel.
- [Native KI-Prüfung: 8/8](.artifacts/native-1789777419835/report.json): echter lokaler CPU-Chat, Werkzeugaufrufe, Modellimport/Sprachmodell-Download, DE/EN-Transkription, Untertitel/SRT, Abbruch, Worker-Lebenszyklus und Neustart.
- [Native Core-/Windows-Prüfung: 7/7](.artifacts/native-1789777509077/report.json): Hardwarewerte/Akzent, persistente Optionen, verifizierter Modellumzug und Konflikterhalt, Schließen in den Infobereich und Wiederöffnen derselben Instanz.
- [Native Editor-/Galerieprüfung: 13/13](.artifacts/native-1789777898370/report.json): echte Pixel-/Alpha-/Maskenvergleiche, Ebenen/Mausbedienung, MP4/WebM mit Bild und Ton, Proxy/Wellenform, Abbruch, Projekttransport nach Entfernung der externen Testquellen, Crash-Recovery, Galerie-Referenz und DE/Hell/125 %. Alte Selektoren für Projektfortsetzen und den jetzt einklappbaren Referenzbereich wurden angepasst; frühere abgebrochene Läufe sind keine erfolgreiche Abnahme.
- [Native Studio-/Bibliotheksprüfung: 5 bestanden, 1 blockiert](.artifacts/native-1789777610466/report.json): Projekt-/Fensteraktionen, Kategorien für Encoder/LoRA/unbekannte Tensoren, Basisfamilie und lokale 18+-Metadaten. Komponenten bleiben aus dem Bildkatalog ausgeschlossen. Automatische Modellvorprüfung und Ablehnung ungültiger Maße per UI und IPC ausgeführt. Pfadpräfix, Canvas-Anordnung, DE/Hell/125 % geprüft. **Reale 640×960-SDXL-Generierung einschließlich Ergebniszoom/Galeriespeicherung nicht bestanden oder bestätigt:** Der Worker wird vor dem Laden mit `resource_memory` abgewiesen.
- [Finaler nativer Sperrtest](.artifacts/native-1789777687151/report.json): PIN-/Altersbestätigungsstrecke bestanden; danach ebenfalls `resource_memory` in den Job-Metadaten. Deshalb sind die nachfolgenden Generierungs-, Medien-, Projekt-, Chat- und Locked-Close-Fälle dieses nativen Durchlaufs offen. Rust-Sperrtests sind bestanden, ersetzen diesen fehlenden Lauf aber nicht. Benötigt werden für das vorhandene Testmodell ungefähr 8,5 GB freier System-RAM; gemessen waren etwa 4–6 GB. Keine fremden Programme beendet und keine Ressourcenschutzgrenze abgeschwächt.
- [Finaler Installer: 17/17](.artifacts/installer-1789777528673/report.json): isolierte Installation/Reinstall/Uninstall in System/Hell/Dunkel, finale EXE und alle vier Runtimes hashgleich, Dateizuordnung und Datenerhalt, Portable-/Legacy-Zielschutz. Persönliche Installation nicht geändert.
- [Paket-Byteprüfung](.artifacts/package-bytes-verification-0.27.0.json) bestanden: portable EXE und die genannten nativen Test-EXEs sind bytegleich zum finalen Build (`bc4d3958800440c59ce075f7c41d6009057fe21e6dc64ad7e81dd57ee3dd1598`). ZIP enthält exakt 80 erlaubte Dateien, alle Runtime-Manifeste stimmen, keine Modelle/Benutzerdaten enthalten, Installer und ZIP stimmen mit SHA256SUMS-0.27.0.txt überein. SPEC.md und prompt unverändert.

Der unveränderte strengere [Releasecheck](.artifacts/package27-release-gate.log) bleibt wegen der fehlenden erfolgreichen nativen Sperr-/Generierungsabnahme **gesperrt**. Die separate Byteprüfung ist ausdrücklich keine Umgehung oder vollständige native Freigabe. Neuer lokaler Installer und portable ZIP sind vorhanden; kein GitHub-Release veröffentlicht. Nach Freigabe ausreichend freien Speichers sind Studio-/Sperrtests und der strenge Releasecheck zu wiederholen.

# Historisch ausstehend: zweckorientierte Modellbibliothek (2026-09-19)

**Keine Tests, Typ-/Compilerchecks, App-Starts oder Builds ausgeführt.** Änderungen nur anhand des Quelltexts durchgesehen.

Nach ausdrücklicher Freigabe: Frontend-/Rust-Tests und Build, Profilserialisierung mit Alt-Datenbanken/Transfers, Rollen-/Kategoriepartition und Suchzähler; vollständige/partielle/umbenannte SDXL-Checkpoints, UNet/CLIP/VAE, LoRA inklusive Basis-Metadaten und Gewichtsindex, ControlNet/IP-Adapter, T5/Textencoder, Sprach-/Video-/Audio-Metadaten, unbekannte Familien und beschädigte Dateien. Struktur vor Dateinamen, klare Kennzeichnung reiner Hinweise. GGUF v2/v3 und sämtliche Metadaten-Typen/Arrays, abgeschnittene/überlange Daten, andere Architekturen, Projektoren und multimodale Modelle; keine Gewichts-/Codeausführung.

Budget-/Cache-Fälle: große Bibliotheken, Folge-Polls, Änderung/Ersetzung/Entfernung von Modell-, Shard- und config.json-Dateien; Hinweise dürfen keinen Job freischalten. Alte und neue Scan-/Recheck-Einträge, fehlende Dateien, Verschieben/Privacy und Dateierhalt. SDXL-UI-Aktion, automatische Vorprüfung und Generierung, eingebettete Komponenten; lose Bestandteile bleiben ausdrücklich nicht ausführbar. DE/EN, Theme/Skalierung, Tastatur und schmale Fenster.

# Ausstehend: Hilfskomponentenfilter in der Bibliothek (2026-09-19)

Keine Tests/Builds ausgeführt. Nach Freigabe: alte/neue Imports, TAESD/TAEF/VAE/CLIP/T5/LoRA und vollständige SDXL-/GGUF-Modelle; bekannte/ungewöhnliche Ordner und Namen, Kategorien/Zähler/Pagination, Kandidaten und ausgeschlossene Altbestände, fehlende Dateien, Recheck, Verschieben und 18+-Zuordnung. Namens-/Ordnerhinweise dienen nur der Gruppierung; Studio-Zulassung bleibt strukturell geprüft.

# Ausstehend: Canvas-Bildstudio und Modellwahl (2026-09-19)

**Keine Tests, Compiler-/Typprüfungen, Builds, App-Starts oder Pakete ausgeführt.** Nur Codebearbeitung und Quelltextdurchsicht. Die unten aufgeführten früheren Testergebnisse decken diese Änderungen nicht ab.

Nach ausdrücklicher Freigabe: bestehende Frontend-/Rust-Tests und Build; neue IPC-Berechtigung; vollständige/fehlende/ersetzte SDXL-Dateien gegenüber TAESD/VAE/LoRA/CLIP/Wan/FLUX; Cache-Invaliderung und sicherer Start trotz veralteter UI-Auskunft; Auswahl desselben Modells, Pfade mit/ohne Windows-Präfix, schneller Modellwechsel und Restaurieren; Haupt-/Nebenansicht bei laufender Generierung.

Canvas: tatsächliche Generierung, Zoom/Einpassen/Pan, schmale/hochskalierte Fenster, DE/EN, Hell/Dunkel, Tastatur, Abbruch/Fehler, Wechsel zwischen Ausgaben, kein altes Bild nach Auswahl/Verwerfen/Sperren, Galerie-/Projektübernahme und Herkunft. Auflösung: 768×1152, 1344×768, individuelle 640×960, Grenzen 256/2048 und Pixelobergrenze; ungültige/gebrochene/überlaufende Werte per UI und direkter IPC, passende/unpassende Referenzen/Masken und Projekt-Roundtrip.

18+: explizite positive/negative Tags, fehlende/falsche/übergroße Metadaten, Civitai-Modellcontainer, Trainingscaption enthält nur zufällig NSFW (kein Label), neue/ersetzte Begleitdatei, lokale Identitäten/Umbenennen/Kopien, manuelle Korrektur/Neustart, Zugriff gesperrt über UI und IPC, bisherige geschützte Jobs/Projekte und vorhandene HF-Tags. Kein universeller Inhaltsdetektor implementiert. Bestehende Testannahmen zu manuellem Probe-Klick und Dimensionen nach Freigabe aktualisieren.

# Ungeprüfte Änderungen vom 19.09.2026

Auf ausdrückliche Nutzeranweisung **keine Tests, kein TypeScript-/Rust-Check, kein Frontend-/Desktop-Build und kein neues Paket ausgeführt/erzeugt**. Nur Quellcode und vorhandene lokale API-Definitionen gelesen. Die nachfolgenden 0.26.0-Nachweise gelten für den veröffentlichten alten Build, nicht für die neue Titel-/Menüleiste.

Nach erneuter Freigabe zu prüfen: Build und bestehende Tests; Start/Fehleransicht mit Fensterknöpfen; Verschieben/Doppelklick/Maximieren/Minimieren/Schließen einschließlich bestehender Exit- und Tray-Pfade; native Popupmenüs und Tastatur; zentrierter Titel bei langen Namen, gespeichert/ungespeichert/geschlossen und 18+-Sperre; System/Hell/Dunkel, DE/EN, Windows-DPI und App-Zoom; Projektmedien/Drop/Editor/Recovery und Rückkehr; eingebetteter HF-Browser; gespeicherte Projektaktionen und Updates. Bisherige native Menü- und Projektpanel-Testselektoren müssen für die neue Anordnung angepasst werden, bevor sie erneut ausgeführt werden.

# Prüfstand 0.26.0

Frontend-Build erfolgreich, **31 Frontend-Tests bestanden**. Rust: **161 bestanden, 0 fehlgeschlagen, 1 bestehender Test ignoriert** ([Protokoll](.artifacts/privacy26-rust-final.log)). Neue Unit-Tests prüfen Alters-/Geheimnisvalidierung, gesalzenen Speicher, persistente Versuchsbremse, Neustartsperre, Passwortwechsel, explizites Merken sowie Dateiumbenennung, Ersatzdateien und alternative Pfadschreibweisen. Keine vollständige Produktabnahme des Masterprompts.

- [Finale native Sperrprüfung](.artifacts/native-1789737973272/report.json): **10/10 bestanden**. Erstmalige Einrichtung in der echten UI; tatsächlicher SDXL-Worker beendet eine Generierung während der Sperre. Neue Einzel-/Stapelgenerierungen, Ergebnisdaten und geschützte Workspace-Schreibzugriffe werden abgewiesen. Promptfelder verschwinden, falsche PIN wird begrenzt, exakter Entwurf kommt zurück. Galerie, Kopien, Editorvarianten, Komposition, Projektassets und Projekttransport bleiben geschützt; direkte IPC, Suchresultate und Medien-URLs geprüft. Normaler Import bleibt nutzbar, manuelles Medienflag abgewiesen. Neustart, PIN→Passwort, Merken, manuelle Sperre, Ausschalten und fehlende Klartextgeheimnisse geprüft. Echter normaler CPU-Chat funktioniert gesperrt; nach Modellkennzeichnung werden Modell-ID-Zugriff und Verlauf geschützt. Normales Schließen bei gesperrtem Studio und anschließende Wiederherstellung erfolgreich. Keine ungefangenen Frontendfehler.
- [Finale KI-Prüfung](.artifacts/native-1789737971520/report.json): **8/8 bestanden**, reale CPU-Chatantworten DE/EN und Werkzeuge, Galerie-/Auftragsvorbereitung, Abbruch, Worker-Lebenszyklus und Crash-Recovery, echte Whisper-Transkription DE/EN, Untertitelbearbeitung/Undo/Redo/SRT/Projekttransport. Eine vorherige Abnahme fand eine vorzeitige Entladen-Anzeige; der finale Build meldet den Übergang bis zum Worker-Abschluss und besteht dieselbe Prüfung.
- [Finale Editor-/Galerieprüfung](.artifacts/native-1789737979054/report.json): **13/13 bestanden**, Ebenen, Masken, Pixelvergleiche, Timeline, MP4/WebM, Proxy/Wellenform, Projekt/Recovery, Mausbedienung, Maskenexport und Galerie-Bildreferenz. DE/EN, dunkles/helles Theme und 125-%-Skalierung geprüft.
- [Finale Menüprüfung](.artifacts/native-1789738051181/report.json): **5/5 bestanden**, native Datei-/Ansicht-/Hilfe-/Bearbeiten-Aktionen, Projektdateien, Kontext, Sprache/Theme und Updateabfrage.
- [Finaler Update-Helfer](.artifacts/updater-1789738018453/report.json): **3/3 bestanden**, echter isolierter Installer-Handoff mit Daten-/Zielerhalt und Neustart; manipulierte Paketbytes oder Signaturen verhindern die Installation.
- [Paketprüfung](.artifacts/package-verification-0.26.0.json): finale EXE, Portable und erfolgreiche Sperr-/KI-/Editortests bytegleich (**813b3c911414162a2ee066b01ecb0804d537be986729920278444c1bf6dfc2fb**). ZIP exakt 80 Dateien, alle vier Runtime-Manifeste eingehalten; keine Modelle oder persönlichen Daten enthalten. Installer und ZIP gegen signierte Größen und SHA-256 geprüft; Ed25519-Signatur entspricht dem eingebetteten öffentlichen Schlüssel. SPEC.md und prompt unverändert.

- [Finaler Core-/Windows-Test](.artifacts/native-1789738122098/report.json): **8/8 bestanden**, Live-Werte/Akzent, Ressourcenoptionen, SHA-geprüfter Modellumzug, Konflikterhalt, Neustart und echte Fenster-/Infobereich-Aktionen.
- [Finaler Installer](.artifacts/installer-1789738015049/report.json): **17/17 bestanden**, isolierte Installation/Reinstall/Uninstall in System/Hell/Dunkel, EXE und alle Runtimes hashgleich, Benutzerdaten erhalten, korrekte Dateizuordnung und Schutz vor Portable-/NSIS-Zielkonflikten. Persönliche Installation unverändert.
- [Öffentlicher Release 0.26.0](https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.26.0): [vollständige öffentliche Downloadprüfung](.artifacts/github-release-verification-0.26.0.json) bestanden. Neu heruntergeladene Installer-/ZIP-Bytes, Ed25519-Signatur, Größen, URLs und alle fünf Asset-Digests stimmen. [Native 0.25.0](.artifacts/native-1789738403476/report.json) erkennt das signierte Update; [native 0.26.0](.artifacts/native-1789738405250/report.json) meldet den öffentlichen Kanal als aktuell.

Frühere Entwicklungsversuche mit noch unvollständigen Test-Fixtures beziehungsweise dem inzwischen behobenen Chat-Übergang gelten nicht als Abnahme. Alle hier als final bezeichneten nativen Berichte verwenden die oben genannte EXE. Persönliche Installation, Modelloriginale und ComfyUI wurden nicht verändert. Der Schutz vor externen Dateizugriffen, eine Altersprüfung, zukünftige Inhaltsanalyse/semantischer Index und noch nicht vorhandene Erweiterungsadapter sind nicht Gegenstand dieser Abnahme.

## Vorheriger Prüfstand 0.25.0


Der Gesamtauftrag ist weiterhin in Arbeit. Keine vollständige Produktabnahme. Frontend-Build und **31 Tests bestanden**, Rust **158 bestanden, 1 bestehender Test ignoriert** ([Rust-Nachweis](.artifacts/rust25-callback.log)). Neue Tests decken Ressourcen-FIFO/Parallelgrenzen/Abbruch, unbekannte Livewerte, Modellverschiebung/Abbruch/Kollision, HF-Dateivergleiche, Messwertpersistenz/Deduplizierung, Präferenzbearbeitung/Lernschutz/Löschen, PNG-Auftragskopien, Referenz-Projekttransport, pixelgenauen Maskenschutz und Bereinigungsschutz nach einer älteren Löschvorschau ab.

- [Native Core-Prüfung](.artifacts/native-1789722002179/report.json): **8/8 bestanden**. Echte optionale Hardwarewerte/Systemakzent, gespeicherte Einstellungen über Neustart, UI-Modellverschiebung mit Byteprüfung, Konflikt-/Bestätigungsschutz, Schließen ins Tray und Wiederherstellen durch zweiten Start derselben EXE. Der Tray-Menüklick selbst wurde nicht automatisiert ausgeführt.
- [Native Modell-/Messwertprüfung](.artifacts/native-1789720672922/report.json): **9/9 bestanden**. Tatsächliche öffentliche HF-Metadaten erkennen geänderte Gewichte für zwei Dateiauswahlen; gemeinsame UI-Vorschau/Downloads, SHA-geprüfte neue Dateien in getrennten Ordnern, alte Dateien erhalten und neue Baseline über Neustart. Reale SDXL-Ausführung belegt den Ressourcenplatz; echtes Chat-Laden wartet und bleibt abbrechbar. Reale Messung wird angezeigt und über Neustart gespeichert. Geladene eigene GGUF-Testkopie lässt sich nicht verschieben; nach Entladen wird sie verifiziert verschoben und unter derselben AI-ID am neuen Pfad geladen. Präferenz per UI geändert und bestätigt gelöscht, Messung/Medien bleiben erhalten.
- [Native Bildprüfung](.artifacts/native-1789720949322/report.json): **8/8 bestanden**. Reale DreamShaper-XL-Bild-zu-Bild-Stapel mit Seeds 42/43 und unterschiedlichen Ausgaben; Änderung der externen Referenz nach Einreihen beeinflusst die Eingaben nicht. Auch Juggernaut XL v9 verarbeitet die Referenz tatsächlich. CPU-VAE ausdrücklich aktiviert. Tatsächliches SDXL-Inpainting: sämtliche 131.072 schwarzen Maskenpixel unverändert, 131.071 Pixel im weißen Bereich verändert. Projektformat 4 transportiert beide PNGs nach Entfernen der externen Quellen; falsche Hashes, Auflösungen und ungültige Batch-Seeds werden abgewiesen. Aufträge/Messwerte/Präferenzen und Projekt bleiben über Neustart erhalten.
- [Native KI-Regressionsprüfung der finalen EXE](.artifacts/native-1789721803640/report.json): **8/8 bestanden**. Gepinnte reale GGUF-/Whisper-Modelle, tatsächlicher DE/EN-Chat und modellgenerierte Hardware-/Galerie-/Bildvorbereitungs-Tools; explizite Studio-Übernahme; Abbruch, Workerende beim Eltern-Crash, History/Registrierung über Neustart. Echte DE/EN-Spracherkennung, Zeitzuordnung, überprüfte Untertitel, Timeline-Undo/Redo, SRT, Projekttransport, Originalschutz und DE/Hell/125 %. Die zwei neuen lesenden Tools sind in Schema-/Argumenttests geprüft; kein eigener Qualitätsnachweis jeder möglichen Modellantwort.
- [Native Menüprüfung der finalen EXE](.artifacts/native-1789721804419/report.json): **5/5 bestanden**, reale Win32-Datei-/Ansicht-/Hilfeaktionen, Projektdateien, Editorkontext/Undo/Redo, Sprache/Theme und öffentlicher Updatecheck.

- [Finale native Editor-/Galerieprüfung](.artifacts/native-1789721802083/report.json): **13/13 bestanden**. Sämtliche bisherigen Ebenen-/Masken-/Timeline-/MP4-/WebM-/Untertitel-/Projekt-/Recovery-/Proxy-/Wellenform- und Mauspfade erfolgreich. Zusätzlich: Maskenexport entspricht der Vorschau in Quelldimensionen exakt, Alpha ist undurchsichtig, ungültige Ebenen-IDs werden abgewiesen. Galerie-PNG wird mit korrekter Größe/Hash ins Studio übernommen, Prompt bleibt erhalten und es startet keine Generierung. Die kleinen Maskenvorschauen werden nicht mehr hochgerechnet oder durch Rundung verfälscht.
- [Finaler Update-Helfer](.artifacts/updater-1789721844344/report.json): **3/3 bestanden**, isolierte tatsächliche Installer-Übergabe, Elternprozess abwarten, Ziel und Daten erhalten/Neustart; manipulierte Paketbytes und falsche Signaturen verhindern Installation.
- [Paketprüfung](.artifacts/package-verification-0.25.0.json): EXE in Build, Portable und den erfolgreichen finalen KI-/Editortests bytegleich: 433dfbe4cb931ad560b4fcbb36addf49799b7f4f2d27d938ba950f1db81b9628. ZIP exakt 80 Dateien; 24 Bild-, 13 Video-, 25 Chat-, 15 Sprach-Runtime-Dateien samt Lizenzhinweisen manifestgleich. Installer-/ZIP-Größen, SHA-256, Ed25519-Updatesignatur, eingebetteter öffentlicher Schlüssel und URLs geprüft. Keine Modellgewichte, persönlichen Medien oder Schlüssel beigepackt.

- [Finaler Installer](.artifacts/installer-1789721845590/report.json): **17/17 bestanden**. Tatsächliche isolierte Installation, Reinstall und Uninstall unter System/Hell/Dunkel; finale EXE und alle vier Runtime-Ordner hashgleich, Daten erhalten, Dateizuordnung/Entfernung korrekt. Portable Ziele und die simulierte NSIS-Altausgabe werden geschützt. Die persönliche Installation blieb unverändert.

- [Öffentlicher Release 0.25.0](https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.25.0): [vollständige öffentliche Downloadprüfung](.artifacts/github-release-verification-0.25.0.json) bestanden. Installer und ZIP stimmen nach erneutem Download in Größe und SHA-256 mit den lokalen Paketen überein; Ed25519-Signatur, Release-URLs und alle fünf GitHub-Asset-Digests stimmen. [Native vorherige 0.24.0](.artifacts/native-1789722418172/report.json) erkennt das signierte Update auf 0.25.0; [native 0.25.0](.artifacts/native-1789722376266/report.json) meldet denselben öffentlichen Kanal als aktuell. Persönliche Installation unverändert.

Die Modellprüfung erfolgte vor der letzten Referenzpfad-/Bereinigungsergänzung; die Bildprüfung danach vor den abschließenden Maskenvorschau-, Callback- und Galerie-Pfadkorrekturen. Es werden keine identischen EXE-Hashes für diese unterschiedlichen Zwischenstände behauptet.

Nachvollziehbare Vorläufe: Ein all-GPU-Bild-zu-Bild-Lauf scheiterte wegen tatsächlich belegtem VRAM. Die explizite CPU-VAE-Option führte anschließend mit beiden Modellen zu echten Ergebnissen; andere persönliche GPU-Anwendungen wurden nicht beendet. Ein erster Modelltest wartete auf nicht vorgesehenes Autosave, ein anderer stoppte am gewollten Schutz ungespeicherter Bilder; die Harnesses verwenden jetzt die wirklichen Speichern-Aktionen. Der Präferenzfeldname wurde für eindeutige Barrierefreiheit ergänzt. Die Maskenprüfung deckte unnötiges Hochskalieren und tatsächliche Rundungsabweichungen in kleinen Vorschauen auf. Die Vorschau wurde korrigiert und per Unit-/Nativtest pixelgenau geprüft. Die Galerieübergabe scheiterte zunächst an Vorwärtsschrägstrichen in kanonischen Windows-Pfaden; sie verwendet jetzt die korrekte Pfadform. Zwei vollständige Rust-Läufe deckten außerdem einen zu früh abgebrochenen OAuth-Callback bei einem einzelnen Read-Timeout auf. Der Empfang beachtet jetzt die gesamte begrenzte Headerfrist; der bestandene Test sendet absichtlich verzögerte, fragmentierte Anfragen mit falschem und anschließend richtigem State. Fehlgeschlagene Zwischenläufe zählen nicht als bestandene Abnahme.

Grenzen: keine Zweit-PC-, AMD/Intel-/GPU-Matrix-, Langzeit-, Voll-Accessibility-, Offline-Netzsperren- oder allgemeine Modellqualitätsabnahme. Bildreferenzen zunächst statisches 8-Bit-PNG mit 512/768/1024 pro Achse. Keine gemessene VRAM-Spitze, kein automatischer Qualitätsverlust. Studio-/Projektmodellpfade nach Verschieben bislang neu wählen; allgemeine Begleitdatei-/Cachemigration offen. KI-Video, Musikmodelle, Workflows, Vision/Inhaltsindex und 18+-Sperre bleiben offen. Persönliche Originalmodelle und Installation wurden nicht verändert.

## Vorheriger Prüfstand 0.24.0

- **Veröffentlicht und öffentlich geprüft:** [GitHub 0.24.0](https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.24.0). [Downloadprüfung](.artifacts/github-release-verification-0.24.0.json): Installer und ZIP vollständig heruntergeladen, Größen/SHA-256, Ed25519-Signatur und alle fünf Asset-Digests bestätigt. [Native vorherige 0.23.0](.artifacts/native-1789716200018/report.json) erkennt das gültige Update auf 0.24.0; [native 0.24.0](.artifacts/native-1789716199456/report.json) meldet denselben öffentlichen Kanal als aktuell. Persönliche Installation unverändert.

- Frontend-Build und **31 Tests** bestanden; Rust **144 bestanden, 1 bestehender Test ignoriert**. Neue Prüfungen: begrenzte Tool-Schemata/ungültige Argumente, erneute Modellprüfung nach Byteänderung/Neustart, Zeitzuordnung mit Schnitt/Geschwindigkeit sowie Untertitelübernahme bei unverändertem Clip/Quellhash. Geänderte Quellen/Clips, doppelte IDs und ungültige Zeiten/Texte werden abgewiesen; JSON-Feldreihenfolge beeinflusst den Vergleich nicht.
- [Finale native KI-Prüfung](.artifacts/native-1789715748322/report.json): **8/8 bestanden**. Tatsächliches gepinntes 1,12-GB-Qwen-GGUF importiert; 148-MB-Whisper-Modell ausdrücklich über den vorhandenen Downloadmanager geladen, SHA-256/Ziel/Revision geprüft und übernommen. Echte lokale CPU-Inferenz antwortet in DE/EN und erzeugt tatsächliche Hardware-, Galerie- und Bildvorbereitungs-Toolaufrufe. Hardwarewerte/Dateitreffer stimmen mit den lokalen Daten überein; echter vorhandener SDXL-Checkpoint wird geprüft, Parameter werden per UI übernommen und keine Bildgenerierung wird dabei gestartet.
- In derselben KI-Prüfung: Antwortabbruch entlädt den Server. Ein anschließend tatsächlich geladenes Modell läuft in einem Kindprozess; erzwungene Beendigung der Test-App beseitigt diesen Prozess. Neustart erhält Historie/Modellreferenzen und lädt nicht automatisch. Echte mit Windows-Stimmen erzeugte englische/deutsche WAV-Dateien werden von FFmpeg dekodiert und von Whisper erkannt. Zeitstempel berücksichtigen Clipversatz/Geschwindigkeit. Textkorrektur, tatsächliche Timeline-Übernahme mit Undo/Redo, SRT-Datei, Abbruch und gespeichertes/wiedergeöffnetes Projekt geprüft; Originalhash bleibt gleich. Deutsch/Hell/125 % und Dunkel visuell geprüft, keine unbehandelten Frontendfehler.
- [Finale native Editorregression](.artifacts/native-1789715747119/report.json): **11/11 bestanden** mit der finalen EXE. Reale Ebenen-/Masken-Pixel und PNG, Mehrspur-Timeline, MP4/WebM mit dekodierten Bild-/Tondaten, Untertitel/SRT, Originalschutz, Projekttransport ohne externe Quellen, Prozessabbruch-Recovery, Proxy-/Wellenform-/Framepfad, unveränderte Exportpixel trotz Proxy, Maus-Trimmen/Mehrfachauswahl, Bildgriffe und DE/Hell/125 %.
- [Finale Menüprüfung](.artifacts/native-1789715803029/report.json): **5/5 bestanden**. Win32-Datei-/Ansicht-/Hilfeaktionen, Projektdateien, Undo/Redo im aktiven Bildeditor, Sprachwechsel/Theme und Updatedialog. Bei Sprachwechsel kann Windows den Menübaum vorübergehend entfernen/neu aufbauen. Die Prüfbrücke wartet nun begrenzt auf einen verfügbaren, nichtleeren Baum; die tatsächlichen Einträge, Aktionen und Ergebnisse werden weiterhin vollständig geprüft.
- [Finaler Installer](.artifacts/installer-1789715802355/report.json): **17/17 bestanden**. Echte isolierte Installation/Reinstall/Uninstall in System/Hell/Dunkel; finale EXE und sämtliche Dateien aller vier Runtimes hashgleich. Dateizuordnung/Entfernung, Datenerhalt, portable Sperre und Schutz der NSIS-Altausgabe geprüft. Persönliche Installation unverändert.
- [Finaler Updater-Helfer](.artifacts/updater-1789715800153/report.json): **3/3 bestanden**. Isolierter echter Installer wartet auf Elternprozess, verwendet das exakte Ziel, erhält Daten und startet die neue Testanwendung. Manipuliertes Paket und falsche Signatur verhindern Installation.
- [Paketprüfung](.artifacts/package-verification-0.24.0.json): Build, portable EXE und erfolgreich geprüfte native KI-/Editor-EXEs bytegleich (5dcfa3239196d948514177e86c4dcf085a616e0dac0808d9b0cb261bf237bb05). ZIP-CRC/exakt **80 Dateien**, 24 Bild-/13 Video-/25 Chat-/15 Sprach-Runtime-Dateien mit manifestgleichen Hashes und Lizenzhinweisen; Installeridentität, Versionen und Anleitung geprüft. Signiertes Update-Manifest stimmt mit eingebettetem öffentlichem Schlüssel, Paketgrößen/SHA-256 und Release-URLs überein. SPEC und Originalprompt unverändert; keine Modellgewichte, Medien, Zugangsdaten oder privaten Schlüssel veröffentlicht.

Die erste KI-Vorprüfung scheiterte nur an der Testnormalisierung kanonischer Windows-Pfade; die finalen Läufe oben verwenden die korrigierte Prüfung. Die Menü-Vorläufe trafen während des Sprachwechsels auf einen fehlenden beziehungsweise leeren Menübaum und werden nicht als bestanden gezählt. Nach Anpassung des begrenzten Wartens bestand der finale Lauf. Die letzten App-Korrekturen (Einrichtungstexte und Beibehaltung der Modellauswahl) sind in allen finalen EXEs oben enthalten. Dialogpfade werden im Test kontrolliert; Modellantworten, Werkzeuge, Dateien, Inferenz- und Installerprozesse bleiben real. Die reproduzierbare Sprachfixture-Erstellung mit installierten Zira-/Hedda-Stimmen wurde separat ausgeführt.

Grenzen: keine allgemeine Qualitäts-/Faktenabnahme des kleinen Chatmodells oder der Spracherkennung; keine Zweit-PC-, CPU-Matrix-, Langzeit-, 4K-, vollständige Accessibility- oder Netzsperren-Abnahme. Geprüft sind kurze DE/EN-Sprachbeispiele, keine Diarization. Speichergrenzen sind implementiert, aber kein absichtlicher Out-of-memory-Stresstest durchgeführt. Unübernommene Transkriptkorrekturen bleiben ein UI-Entwurf; Originalergebnis lokal persistent. Keine vollständige M5/M6/M8-Abnahme, 18+-Sperre, visuelle Inhaltsanalyse oder KI-Videoerzeugung. Sämtliche persönlichen Installationen und Nutzermedien blieben unverändert.

## Vorheriger Prüfstand 0.23.0: Vorschau, Maus-Schnitt und Mediencache

- **Veröffentlicht und öffentlich geprüft:** [GitHub 0.23.0](https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.23.0). [Unabhängige Downloadprüfung](.artifacts/github-release-verification-0.23.0.json): vollständiger Installer-/ZIP-Download, Größen, SHA-256, Ed25519-Signatur und alle fünf Asset-Digests stimmen. [Native 0.22.0](.artifacts/native-1789712630340/report.json) erkennt das gültige Update auf 0.23.0; [native 0.23.0](.artifacts/native-1789712629550/report.json) meldet den öffentlichen Kanal korrekt als aktuell. Persönliche Installation unverändert.
- [Finale Installerprüfung](.artifacts/installer-1789712277201/report.json): **17/17 bestanden**. System/Hell/Dunkel, echte isolierte Installation/Reinstall/Uninstall, EXE und beide Runtimes hashgleich, Datenerhalt, Dateizuordnung, Schutz portabler Ziele und NSIS-Altausgaben.
- Frontend-Build und **27 Tests** bestanden. Rust **141 bestanden, 1 bestehender Test ignoriert**. Neue Tests prüfen Source-In/Out mit Geschwindigkeit, Keyframe-Rebasing beim Kürzen und Erweitern, gemeinsamen Versatz/Sperren/Snapping sowie feste Gegenanker bei gedrehten Bildgriffen. Rust prüft eingefrorene Pose/Fades und Cache-Schutz bei aktivem Projekt, veränderten Dateien und unbekannten Originalen; Löschung erfolgt nur für registrierte unveränderte Dateien.
- [Finale native Editorprüfung](.artifacts/native-1789712246256/report.json): **11/11 bestanden** mit der finalen EXE. Enthält sämtliche 0.22-Ebenen-/Masken-/Videoexport-/SRT-/Projekttransport-/Recovery-Pfade. Neue Einzelbildvorschau zu echten farbigen Pixeln dekodiert; WAV-Wellenform mit gemessenen Amplituden und korrekter Dauer. Halbierter Proxy tatsächlich erzeugt und vom Frame-Renderer verwendet. Export mit vorhandenem Proxy liefert byteidentische dekodierte Original-Pixel zum Export vor Proxy-Erzeugung. Echte Prozessbeendigung/Recovery erhält Proxy und Wellenform; nach Neustart erneute erfolgreiche Proxy-Nutzung. Negative Zeit und Image-to-Proxy abgewiesen. Maus-Trimmen, Strg-Gruppenbewegung und Undo, Projektmedien ohne zweite Quellkopie, Skalier-/Drehgriffe und Pinselkontur nativ ausgeführt. Deutsch/Hell/125 % geprüft; keine unbehandelten Frontendfehler.
- [Native Menüregression](.artifacts/native-1789712248394/report.json): **5/5 bestanden**. Win32-Menüs mit echten Dateiaktionen, Undo/Redo/Editorkontext, Sprache/Theme und Updatedialog.
- [Updater-Helfer](.artifacts/updater-1789712291404/report.json): **3/3 bestanden**. Echter isolierter Installer, Elternprozess abwarten, exaktes Ziel, Datenerhalt und Neustart; falsche Signatur/manipuliertes Paket werden abgewiesen.
- [Paketprüfung](.artifacts/package-verification-0.23.0.json): finale Test-EXE, Build und portable EXE bytegleich (332cf16e3333f23f6859f10d4c7c57f785eedcd0fca6a23f7c150fbd21723ab7); ZIP-CRC/exakt 40 Dateien und sämtliche 24 Bild-/13 Video-Runtime-Hashes, Installeridentität, Versionsangaben und Anleitung geprüft. SPEC und Originalprompt unverändert. Signiertes Manifest mit öffentlichen Schlüssel, Größen, SHA-256 und exakten Release-URLs überprüft.

Der erste neue native Vorlauf kollidierte mit der gewollten Ablösung älterer Frame-Anfragen durch die UI. Der Test isoliert seinen direkten IPC-Aufruf jetzt durch Tabwechsel; keine simulierten Medien oder abgeschwächte Abbruchlogik. Ein Vorlauf mit zehn bestandenen Gruppen wurde nach der Schnittkorrektur und Erweiterung um Neustart/Originalexport durch den obigen finalen Lauf ersetzt.

Grenzen: keine garantierte Echtzeitwiedergabe oder neue KI-Inferenz; keine Zweit-PC-, 4K-Leistungs-, HDR/ICC-, Langzeit- oder vollständige Accessibility-Abnahme. Proxies dienen Einzelbildvorschau; vollständige Vorschau/Export verwenden Originale. Aufbewahrungsbereinigung erfasst keine unregistrierten alten Renderordner oder unbekannten Absturzreste. Keine persönliche Installation oder Nutzermedien verändert; alle Medienprüfungen verwenden isolierte echte Prozesse und Testdateien.

## Vorheriger Prüfstand 0.22.0: Ebenen/Masken und klassische Timeline

- Frontend-Build und **23 Tests** bestanden; Rust **139 bestanden, 1 bestehender Test ignoriert**. Neue Rust-Prüfungen decken konkrete RGBA-Pixel, Masken/Mischung, Projektformat-3-Transport, Originalschutz, Revisionen, ungültige Zahlen/Referenzen/Tracks und abgewiesene unbekannte Befehlsfelder ab. Frontend prüft zeitlich korrekte Clipteilung/Keyframe-Interpolation und SRT.
- [Native gemeinsame Editorprüfung](.artifacts/native-1789710147029/report.json): **6/6 bestanden**. Echte Layer-Pixel/Alpha, Maskenzeichnung mit Maus, Deckkraft, Duplizieren/Undo, Invertierung, Rotation, PNG-Ausgabe; unveränderte Quelle und Schutz verwendeter Projektmedien. Video und PCM-WAV tatsächlich importiert, Schnitt und beidseitige Überblendung/Undo, animierte Skalierung/Drehung/Deckkraft, Helligkeit/Kontrast/Sättigung/Blur und Untertitel; reale MP4-H.264/AAC- und WebM-VP9/Opus-Ausgaben. Export zu farbigen Pixeln und nichtstummem PCM dekodiert, Dauer/Abmessungen/Codecs geprüft. Render-Vorschau spielt über das eingeschränkte native Medienprotokoll; SRT-UI-Roundtrip, Abbruch und Ein-Auftrag-Grenze geprüft. Beide Editoren in einer Projektdatei nach Entfernen sämtlicher externer Quellen wieder geöffnet und erneut exportiert. Echte Prozessbeendigung/Recovery, Revision- und Referenzschutz, keine unbehandelten Frontendfehler.
- [Bestehender Bildeditor/Stapel](.artifacts/native-1789709818566/report.json): **8/8 bestanden**, einschließlich tatsächlicher Korrekturpixel, Projektrezepten ohne Galerieoriginal, Stapel-Einzelfehlern/Abbruch und Deutsch/Hell/125 %.
- [Galerie-/Projektregression](.artifacts/native-1789709834148/report.json): **24/24 bestanden**, einschließlich Save/Load/Recovery, Audio-/Videowiedergabe, Auswahl, Original-/Konfliktschutz, Dateiaktionen/Papierkorb, Vergleich und Miniaturcache.
- [Installer](.artifacts/installer-1789710230224/report.json): **17/17 bestanden**. Isolierte echte Installation/Reinstall/Uninstall in System/Hell/Dunkel, Dateizuordnung und Datenerhalt. Alle Dateien beider Runtimes entsprechen den Manifest-Hashes; bei Deinstallation entfernt. Portable und NSIS-Altausgabe geschützt.
- [Updater-Helfer](.artifacts/updater-1789710243926/report.json): **3/3 bestanden**: Elternprozess abwarten, exaktes Ziel, Datenerhalt/Neustart; manipulierte Signatur und manipuliertes Paket werden abgewiesen.

- [Finale Menüprüfung](.artifacts/native-1789710209327/report.json): **5/5 bestanden**. Echte Win32-Datei-/Ansicht-/Hilfe-Menüs, Projektaktionen, aktive Editorkontexte, Sprache/Theme und Update-Dialog.
- [Finale Paketprüfung](.artifacts/package-verification-0.22.0.json): native Editor-Test-EXE, Build und portable EXE bytegleich (`2381693ed0257dacf76266d4e0f66c0b66ba869fbdc4a194dba66280cb7c432d`), ZIP-CRC/exakt 40 Dateien, 24 Bild- und 13 Video-Runtime-Dateien einschließlich Lizenzen hashgleich; Installeridentität, Anleitungen, Versionen, SPEC und Prompt geprüft. Signiertes Update-Manifest mit exakten Größen/SHA-256/URLs verifiziert. Die letzte Änderung gegenüber Galerie-/Stapelregression betrifft ausschließlich die Tonüberblendung im neuen Timeline-Frontend; sie ist in der finalen Editorprüfung enthalten. Installer- und Updater-Läufe wurden mit der finalen EXE erneut bestanden.

- **Veröffentlicht und öffentlich geprüft:** [GitHub 0.22.0](https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.22.0). [Downloadprüfung](.artifacts/github-release-verification-0.22.0.json): Installer und ZIP vollständig heruntergeladen, Größen/SHA-256 und Ed25519-Signatur geprüft. Alle acht hochgeladenen Assets einschließlich exakter Runtime-/Quellarchive wurden vor Veröffentlichung mit den lokalen Dateien verglichen. [Native 0.21.0](.artifacts/native-1789710456880/report.json) erkennt 0.22.0 als gültiges verfügbares Update; [native 0.22.0](.artifacts/native-1789710458073/report.json) erkennt denselben Kanal als aktuell. Persönliche Installation unverändert.

Die ersten Vorläufe fanden eine veraltete Ebenenauswahl nach Undo sowie zwei inkompatible FFmpeg-Optionen/Filter; diese wurden korrigiert und werden nicht als bestandene Läufe gezählt. Tests verwenden isolierte Arbeitsordner und kontrollierte Dateiauswahl, echte Renderer/Dateien/Prozesse. Keine Nutzerinstallation oder Nutzermedien verändert.

Grenzen: keine neue Modellinferenz, KI-Videoerzeugung, Zweit-PC-, HDR/ICC-, Langzeit-, 4K-Leistungs- oder vollständige Accessibility-Abnahme. Ebenengruppen sind gemeinsame Auswahlgruppen. Echtzeit-Vorschau, Proxies und automatische Renderordner-Bereinigung bleiben offen. Keine vollständige M4-/M8-Abnahme.

## Vorheriger Prüfstand: Verifikation 0.21.0 – Bildkorrekturen und bearbeitbare Projekte

- `npm run build` und `npm test`: **21 Frontendtests bestanden**. Rust: **135 bestanden, 1 bestehender Symlink-Test ohne Windows-Privileg übersprungen**. Zusätzliche Prüfungen für neutrale/exakte Korrekturwerte, Alpha, Wertebereiche, transportierte Rezepte, bytegleiche Originale, Version-1-/Version-2-Grenzen, Bildoperationen auf Audio, unbekannte Operationen und Konflikte bei veralteten Rezepten.
- [Neue native Abläufe](.artifacts/native-1789704272181/report.json): **8/8 Prüfgruppen**, finale EXE. Tatsächliche RGB-Pixel, Vorher/Nachher und Undo/Redo; zwei Übernahmen aktualisieren denselben Projekteintrag. Projektdatei nach Löschung des Galerieoriginals wieder geöffnet und bearbeitbar exportiert, korrekte Abmessungen und gespeicherte Herkunft. Falsche Quellprüfsumme, veraltetes Rezept und ungültige Werte abgewiesen. Übernommener Projektstand übersteht echten Prozessabbruch. Strg-Mehrfachauswahl, drei reale Stapelvarianten mit passenden Pixeln und unveränderten Originalen; gelöschte Einzelquelle stoppt übrige nicht; Abbruch lässt genau den laufenden Export fertig werden. Deutsch/Hell/125 % und Dunkel visuell geprüft, keine unbehandelten Frontendfehler. Nur Dateiauswahlwerte kontrolliert; für deterministischen Abbruch wird die echte erste IPC-Antwort kurz angehalten, kein Bildresultat simuliert.
- [Editor-Regression](.artifacts/native-1789704318864/report.json): **7/7 bestanden**. Drehen, Spiegeln, Maus-/Pixel-Crop, Resize/Seitenverhältnis, PNG/Alpha, JPEG/Qualität, Entwürfe nach echtem Prozessabbruch, eigene Shortcuts, Originalschutz und IPC-Grenzen.
- [Projekt-/Galerie-Regression](.artifacts/native-1789704486665/report.json): **24/24 bestanden**. Version-1-Container und Save/Load/Recovery, unveränderte Medien, reale Audio-/Videowiedergabe, Konfliktschutz, Import, Dateiaktionen/Papierkorb, Auswahl, Sortierung, Bildvergleich und Miniaturcache. Der erste Vorlauf erzeugte durch Windows-Hintergrunddrosselung eine leere Videoaufnahme; Tests verwenden nun die dokumentierte echte VP8-Farbfixture aus einem bestandenen früheren Lauf. Abspielen und Datenprüfungen bleiben real. Zwei Vorläufe der neuen Suite korrigierten Testannahmen (nach geschlossenem Dialog warten; Strg auch beim ersten Mehrfachauswahleintrag); sie werden nicht als bestanden gewertet.
- [Update-Helfer](.artifacts/updater-1789704453654/report.json): **3/3 bestanden** mit finaler EXE, separater Test-App-ID und echtem Inno-Testinstaller. Elternprozess abwarten, exaktes Installationsziel, Datenerhalt und Neustart; manipuliertes Paket und falsche Signatur verhindern Installation.
- [Paketprüfung](.artifacts/package-verification-0.21.0.json): native Test-EXE, portable EXE und Build bytegleich; ZIP-CRC/exakt 27 Dateien, 24 Runtime-Hashes, Installeridentität, Anleitung und Versionen geprüft. EXE-SHA-256: `43761ce366b9be1fb1f6cd3a2fd827ac1a4a390193899e0584a548f0e440cc24`. `node scripts/verify-release.mjs` bestätigt Signatur, exakte Paketgrößen, SHA-256 und URLs. SPEC und Originalprompt unverändert. Keine Nutzerdaten/Signierschlüssel in Git oder Paketen.

- [Installerprüfung](.artifacts/installer-1789704506813/report.json): **17/17 bestanden** am finalen Programmstand. System/Hell/Dunkel, reale isolierte Installation/Reinstall/Uninstall, EXE-/Runtime-Identität, Projektzuordnung, Datenerhalt, portable Zielordner und NSIS-Altausgabe. Persönliche Installation und Dateizuordnung blieben unangetastet.

- **Veröffentlicht und öffentlich geprüft:** [GitHub 0.21.0](https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.21.0). [Vollständige Downloads](.artifacts/github-release-verification-0.21.0.json): alle fünf Asset-Digests, Ed25519-Signatur sowie heruntergeladene Installer-/ZIP-Größen und SHA-256 stimmen. [Vorherige native Version 0.20.0](.artifacts/native-1789704738770/report.json) erkennt 0.21.0 tatsächlich als verfügbares gültiges Update. [Neue native Version](.artifacts/native-1789704754662/report.json) erkennt denselben öffentlichen Kanal korrekt als aktuell. Die persönliche Installation wurde dafür nicht verändert.

Prüfgrenzen: keine neue Modellinferenz, Zweit-PC-, farbmetrische ICC/HDR-, Langzeit- oder vollständige Accessibility-Abnahme. Stapel sind sequentiell und werden nach Prozessabbruch nicht automatisch fortgesetzt. Projektcontainer transportieren aktive Rezepte, nicht den gesamten lokalen Undo/Redo-Entwurf.

## Vorherige Verifikation 0.20.0 – Menüleiste und signierte Updates

- `npm run build` und `npm test`: **21 Frontendtests bestanden**. Rust-Suite seriell: **133 bestanden, 1 bestehender Symlink-Test ohne Windows-Privileg übersprungen**. Neue Prüfungen: Signatur bindet alle Manifestbytes, falscher Schlüssel, numerische Versionsordnung, mehrdeutige Versionen, Downgrade/gleiche Version, erneut geprüfte Dateigröße/Hash, signierte fremde URLs und Größenlimits, portable Sperre, gleichzeitige Updateaktionen und Schutz eines bereits verifizierten Downloads vor erneuter Prüfung.
- [Native Menüprüfung](.artifacts/native-1789702797291/report.json): **5/5 Prüfgruppen**, finale Release-EXE. Echte Win32-Menüs ausgelesen und ausgelöst; tatsächliche Projektcontainer über Neu/Speichern/Speichern unter/Schließen/Öffnen, Strg+Umschalt+S, zuletzt geöffnete Projekte. Persistierter Zoom, lokale Anleitung/Info, echte GitHub-Antwort vor erster Veröffentlichung, portable Download-/Installationssperre im Backend. Rückgängig/Wiederholen ändert die tatsächlichen Editorabmessungen; Dateiaktionen während Editor-Modal deaktiviert. Deutsch/Light und abschaltbare automatische Prüfung persistent. Keine unbehandelten Frontendfehler.
- [Realer Update-Helfer](.artifacts/updater-1789702812689/report.json): **3/3 Prüfgruppen**. Originale finale EXE als Helfer; lokal signiertes Testmanifest und tatsächlicher Inno-Installer mit separater Test-App-ID und harmloser Testanwendung. Helfer wartet nachweislich auf Elternprozess-Ende, installiert exakt im ursprünglichen Testziel, erhält Datensentinel und startet die neue EXE. Manipuliertes Installerbyte sowie falsche Signatur verhindern Setup/Dateiersatz und starten die alte Testanwendung erneut. Testregistrierung anschließend durch Deinstallation entfernt; echte Nutzerinstallation unangetastet. Kein simulierter Installationsstatus.
- [Editor-Regression](.artifacts/native-1789701940120/report.json): **7/7 Prüfgruppen** vor der abschließenden Update-Sperre, einschließlich Transformationen/Export, echte Prozessabbruch-Recovery, eigene Shortcuts, Pfad-/Speichergrenzen und Originalerhalt.
- [Paketprüfung](.artifacts/package-verification-0.20.0.json): identische EXE zwischen finalem Build, nativer Menüprüfung und Portable. ZIP-CRC, exakt 27 Dateien, 24 Runtime-Hashes, Installeridentität, Versionsfelder, Anleitung und SHA256SUMS bestanden. `node scripts/verify-release.mjs` prüft unabhängig beide Pakethashes/-größen, exakte URLs und Ed25519-Signatur gegen den eingebetteten Schlüssel. SPEC und Originalprompt unverändert. Privater Signierschlüssel, Nutzerdaten und Testpakete sind nicht im Repository/Release.

- [Projekt-/Galerie-Regression](.artifacts/native-1789702404319/report.json): **24/24 Prüfgruppen bestanden** in 0.20.0, vor der abschließenden Update-Sperre. Projektcontainer, Save/Load/Recovery, Konfliktschutz, echte Bild-/Audio-/Videowiedergabe, Galerie-Dateiaktionen/Papierkorb, Tastaturauswahl, Sortierung/Pagination, Bildvergleich und Miniaturcache. WebView-Hintergrunddrosselung nur im Testprozess abgeschaltet, um Screenshots/Medien bei verdecktem Fenster zuverlässig zu prüfen.

- [Finale Installerprüfung](.artifacts/installer-1789702836678/report.json): **17/17 Prüfungen** am finalen Programmstand: System/Light/Dark, tatsächliche Installation und erneute Installation, EXE-/Runtime-Identität, isolierte Projektzuordnung und gequoteter Aufruf, Datenbestand bei Reinstall/Uninstall erhalten, eigene Zuordnung entfernt, portable Ziele und simulierte NSIS-Altausgabe blockiert.

- **Öffentlicher Kanal nach Freigabe geprüft:** [GitHub-Release 0.20.0](https://github.com/ScopeBotlul/Local-Studio/releases/tag/v0.20.0). Alle fünf GitHub-Asset-Digests stimmen mit den lokalen Dateien überein. [Vollständige öffentliche Downloads](.artifacts/github-release-verification-0.20.0.json): Installer und ZIP tatsächlich heruntergeladen, exakte signierte Größe/SHA-256 und Ed25519 gegen den eingebetteten Schlüssel geprüft. [Finale native App](.artifacts/native-1789703036103/report.json): echte Rust-Updateprüfung erkennt das veröffentlichte Manifest mit gültiger Signatur und meldet 0.20.0 korrekt als aktuell; keine Frontendfehler.

Prüfgrenzen: Der Update-Helfer wurde mit einem echten isolierten Inno-Testinstaller geprüft, nicht durch Ersetzen der persönlichen Nutzerinstallation. Noch keine Zweit-PC-, SmartScreen-Reputations- oder Langzeitabnahme; keine neue Modellinferenz erforderlich. Vorläufe der vorhandenen Regression mussten an die kleinere WebView-Fläche und ausklappbare Dateiaktionen angepasst werden: Zoom berücksichtigt jetzt tatsächlich sichtbare Scrollleisten; Screenshots erfassen das Fenster statt eines überhohen Panels. Die neue Menüprüfung erfasst Screenshots direkt über das WebView-DevTools-Protokoll, da Playwrights zusätzlicher Screenshot-Vorlauf im nativen Fenster sporadisch auf weitere Frames wartete. Funktionale Assertions bleiben unverändert. Fehlgeschlagene Vorläufe werden nicht als bestanden gewertet.

## Vorherige Verifikation 0.19.0 – erster Bildeditor

- `npm run build` und `npm test` bestanden: **21 Frontendtests**. Rust-Suite seriell: **126 bestanden, 1 bestehender Symlink-Test mangels Windows-Privileg übersprungen**. Neue Tests prüfen exakte Rotations-/Spiegel-/Crop-Pixel, Resize/Alpha, Bounds/Overflow/Arbeitsbudget, PNG-Roundtrip, JPEG/Qualität/weißen Hintergrund, Originalbytes, Export-Herkunft/Rezept und endgültigen Dateizeitstempel, veraltete Quellen/Pfade, beschädigte/16-Bit/animierte Dateien, EXIF-Orientierung einmalig und ICC-Byteerhalt. Profilfixture prüft Transport, keine farbmetrische Genauigkeit. Frontendtests prüfen Undo-Limit und Verzweigung nach Undo.
- [Endgültiger nativer Editorlauf](.artifacts/native-1789700533306/report.json): **7/7 Prüfgruppen bestanden**, Release-EXE. Echte UI-Transformation, Strg+Z/Y, Crop per Pixelwerten und Maus, festes/freies Seitenverhältnis, tatsächliche PNG-/JPEG-Dateien, Transparenz, 200×300-Ausgabe, bytegleiches Original, verfügbare Variantenherkunft mit Rezept. Echter Prozessabbruch und bewusstes Wiederaufnehmen samt Undo/Redo; Behalten/Verwerfen und konsolidierter Exit-Abbruch. Native IPC weist falsche Quelle, Pfadflucht, ungültigen Ausschnitt und Speicherübermaß ab. Hell/125 %, persistierte eigene Undo-/Redo-Kürzel und keine unbehandelten Frontendfehler.
- [Projekt-/Galerie-Regression](.artifacts/native-1789700547183/report.json): **24/24 Prüfgruppen bestanden**, gleiche EXE. Echte Projektcontainer, Strg+S, PNG-/WAV-/VP8-Wiedergabe, SHA-Modellreferenz, Galerieexport, Recovery nach Prozessabbruch, Datei-Konfliktschutz/Exit, Galerieimport und Dateierkennung, Range-Protokoll, Strg-/Umschalt-Auswahl, Umbenennen/Verschieben/Papierkorb, Wiederherstellung und bestätigtes Löschen, globale Sortierung/Pagination, Bildvergleich, Miniaturcache/Neustart/Neuaufbau. Keine Originaländerungen oder unbehandelten Frontendfehler.
- [Paketprüfung](.artifacts/package-verification-0.19.0.json): identische EXE zwischen finalem Build, nativem Editorlauf und Portable; ZIP-CRC und exakte 27 Dateien, 24 Runtime-Hashes, Installeridentität, Anleitung, Versionsfelder und SHA256SUMS geprüft. SPEC und Originalprompt unverändert.
- [Installerprüfung](.artifacts/installer-1789700553582/report.json): **17/17 bestanden** am finalen Build. System/Light/Dark, tatsächliche Installation und erneute Installation, EXE-/Runtime-Identität, eigene Dateizuordnung samt gequotetem Aufruf, Deinstallation mit Erhalt zusätzlicher Nutzerdateien und Entfernung eigener Zuordnung. Portable Zielordner und simulierte alte NSIS-Installation werden abgewiesen. Isolierte Test-App-IDs und Dateiendungen, keine Änderung der echten Nutzerzuordnung.

[Editor dunkel](.artifacts/native-1789700533306/editor19-dark.png), [Zuschnitt/Resize](.artifacts/native-1789700533306/editor19-crop.png) und Hell/125 % visuell geprüft. Der anfängliche Überlauf des Editors bei 125 % wurde durch skalierungsbezogene Dialog-/Panelgrenzen korrigiert; finaler Test besteht. Ein erster Lauf stoppte am uneindeutigen Format-Feldnamen; explizite zugängliche Feldnamen ergänzt. Ein parallel gestarteter Regressionstest erzeugte einen VP8-Container ohne Frames und stoppte; der abschließende serielle Lauf erzeugt und spielt echte Frames. Ein vorübergehender RC.EXE-Aufruffehler verschwand beim separaten Rust-Lauf; ein Build-Staging während paralleler Installer-Kompression scheiterte an einer gesperrten Runtime-Datei und wurde anschließend erfolgreich abgeschlossen. Fehlgeschlagene Vorläufe zählen nicht als bestandene Abnahme.

Prüfgrenzen: kleine deterministische Raster-Testbilder, keine neue KI-Inferenz und keine vollständige 32-MP-Leistungs-/Farbmanagement-/HDR-Abnahme. ICC-Bytes und Alpha tatsächlich geprüft, keine Monitorkalibrierungszusage. Lokale Entwürfe und Varianten funktionieren; Projekttransport von editierbaren Rezepten, externe Entwurfs-Pfadmigration, Ebenen/Masken, RAW/HDR und weitere M4-Funktionen bleiben offen.

## Vorherige Verifikation 0.18.0 – Video, Herkunft und Dateiöffnen

- `npm run build` und `npm test` bestanden: **19 Frontendtests**. Abschließende Rust-Suite mit serieller Testausführung: **118 bestanden, 1 bestehender Symlink-Test mangels Windows-Privileg übersprungen**. Neue Prüfungen decken echte Ordnerbenachrichtigungen/Root-Wechsel, begrenzte Video-Cache-PNGs und veränderte Quellen, Variantenkopien, Herkunft nach Umbenennen/Löschen, persistente Hauptversion, falsche/veraltete Zuordnungen, vererbte Auftragsmetadaten, zuletzt geöffnete Projekte und begrenzte Dateiparameter ab. Metadaten-Unitfixtures sind keine behaupteten Inferenzläufe.
- [Neue Desktop-Abläufe](.artifacts/native-1789697307504/report.json): **6/6 Prüfgruppen bestanden**. Tatsächliche Windows-Watcher-Ereignisse, externes Erstellen/Umbenennen/Löschen mit sichtbarer Aktualisierung jeweils innerhalb des 2,5-Sekunden-Testfensters. Ein reales VP8-WebM wird in eine decodierte 320×180-Miniatur überführt; Cache-Neuaufbau/Neustart und Originalhash geprüft. Variantenkopie über UI, echte Elternbeziehung, Hauptversionswahl, externes Umbenennen, Papierkorb und endgültiges Löschen der Quelle, verbleibende Originalbytes der Variante und Ablehnung veralteter Versionen. Zuletzt geöffnete Projekte über UI. Echter zweiter EXE-Prozess mit Projektargument beendet sich und übergibt an die bestehende App: Abbrechen erhält Prompt/Projekt, Bestätigen öffnet das neue Projekt. Nichtprojekt-Argument wird ignoriert. Echter Kaltstart mit Projektargument, Listeneintrag entfernen ohne Dateiänderung. Keine unbehandelten Frontendfehler.
- [Projekt-/Galerie-Regression](.artifacts/native-1789697340058/report.json): **24/24 Prüfgruppen bestanden** am gleichen finalen Build. Save/Load/Strg+S, Container-Prüfsummen, Modellreferenzen, tatsächliche Bild-/Audio-/Videovorschau, Prozessabbruch/Recovery und Exit-Konflikte. Galerieimport, Dateierkennung, Filter/Suche, Range-Protokoll, Mehrfachauswahl, Umbenennen/Verschieben, Papierkorb/Wiederherstellen/endgültiges Löschen, Tastaturaktionen und Vergleich. Vorhandener Bildminiaturcache mit 61 Bildern, Lazy Loading, Pagination, Neustart, Neuaufbau, externem Dateiaustausch, kaputter Datei sowie Hell/Dunkel und 125-%-Vergleich geprüft.
- [Isolierte Installerprüfung](.artifacts/installer-1789697241074/report.json): **17/17 bestanden**. Dynamic/Light/Dark wählen den erwarteten Modus. Installierte EXE und Runtime stimmen mit dem Release überein; erneute Installation erhält Zusatzdateien; Deinstallation entfernt Programm und eigene Test-Dateizuordnung und erhält Nutzersentinels. Gequoteter EXE-/Dateiparameter im Registrierungsbefehl geprüft. Portable Zielordner und simulierte alte NSIS-Installation werden vor Änderungen abgewiesen. Tests verwenden eigene App-IDs und Dateiendungen; echte Nutzerzuordnungen bleiben unangetastet.
- Während der Prüfung korrigiert: Medienkarten sind während einer Listenaktualisierung jetzt sichtbar deaktiviert; zuvor konnte ein schneller Klick ignoriert werden und die nächste Variantenaktion noch die alte Auswahl verwenden. Leere `OpenWithProgids`-Testschlüssel werden jetzt ebenfalls bei Deinstallation entfernt. Ein weiterer Test erwartete einen Video-Cacheeintrag nach dem bestehenden globalen Cacheleeren bei endgültigem Löschen; er prüft jetzt zuerst den tatsächlichen Video-Neuaufbau und dann die Neustartpersistenz. Fehlgeschlagene Vorläufe werden nicht als bestanden gezählt.
- [Paketprüfung](.artifacts/package-verification-0.18.0.json): separat erzeugter Nachweis für EXE-Identität zwischen Build, nativem Lauf und portablem Paket, ZIP-CRC/Dateiliste, alle Runtime-Hashes, Installeridentität, Versionsfelder, Anleitung und SHA256SUMS. SPEC und Originalprompt bleiben unverändert.

[Video-Miniatur](.artifacts/native-1789697307504/media18-video-thumbnail.png), [Herkunftskette](.artifacts/native-1789697307504/media18-lineage.png), [Letzte Projekte](.artifacts/native-1789697307504/media18-recent-projects.png) visuell geprüft: echte Frames, lesbare deckende Flächen und passende Darstellung in den bestehenden Bereichen.

Prüfgrenzen: VP8-WebM ist tatsächlich decodiert, keine Vollabnahme aller Windows-Codecs. Dateidialoge verwenden kontrollierte Antworten; der bestehende Speicher-/Dateipfad läuft unverändert. Windows-Registrierung mit Test-Endung und echte Kalt-/Zweitprozess-Argumentübergabe geprüft, physischer Explorer-Doppelklick auf der echten Nutzerzuordnung nicht ausgeführt. Keine neue Inferenz für dieses Medienpaket, keine Zweit-PC- oder vollständige M3-/Editor-Abnahme.

## Vorherige Verifikation 0.17.0

### 0.17.0 – Medienübernahme, Recovery und Bereinigung

- `npm run build` und `npm test` bestanden: 19 Frontendtests. Windows-Release-Build und Inno-Installer erstellt. Abschließende Rust-Suite mit `RUST_TEST_THREADS=1`: **111 bestanden, 1 bestehender Symlink-Test mangels Windows-Privileg übersprungen**. Neue Prüfungen: Medien-Wiederherstellung nach Save/Neustart, Recovery-Historie, Hashkonflikt, aktive/letzte-drei-Schutzregeln, geänderte Dateien, unbekannte Zusatzdateien, nach Vorschau wiederhergestellte Projekte, ungespeicherte/pausierte Bildaufträge, verifizierte Galerie-Duplikate und einmalige/abgelaufene Cleanup-Pläne. Migration älterer Settings ergänzt Auto-Cleanup.
- [Abschließender Medienlauf](.artifacts/native-1789696041364/report.json): **8/8 Prüfgruppen bestanden** am ausgelieferten Build. Native Datei-Drop-Routen für Projekt und Galerie inklusive unmittelbar folgendem Drag-Leave; bytegleiche Kopien, automatische Projektanlage, Umbenennen, expliziter Recovery-Punkt und entfernte Medien zurückholen. Galerie-Versionkonflikt wird abgewiesen. Ein tatsächlich lokal erzeugtes SDXL-Ergebnis aus dem vorherigen Lauf wird anhand seiner eindeutigen Auftrags-ID über die echte UI ins Projekt kopiert; SHA-256 stimmt überein. Echter Prozessabbruch, Projektfortsetzung und älterer Stand mit einem Medium. Bereinigungsvorschau, Abbrechen ohne Löschung, bestätigte gezielte Löschung, geschützte letzte drei Stände und Modell-/Download-/Galeriesentinels. Deaktivierte Automatik löscht nichts; aktivierter Backend-Autolauf bereinigt alte bekannte Kopien und drosselt Wiederholungen. Einstellungen für Automatik, Frist und Medien-Wiederherstellung bleiben nach Neustart erhalten. Keine unbehandelten Frontendfehler.
- [Galerie-Regression](.artifacts/native-1789695937186/report.json): **15/15 bestanden** am gleichen Build. Import, tatsächliche PNG-/WAV-/VP8-Wiedergabe, Dateierkennung, Filter/Suche, Range-Protokoll, Neustart, Strg-/Umschalt-Auswahl, Umbenennen/Verschieben, Papierkorb/Bestätigungen/Wiederherstellen, Sortierung/Pagination, Tastaturbedienung und Vergleich in Hell/Dunkel einschließlich 125-%-Skalierung. Originalbytes bleiben unverändert.
- [Vorausgehender Gesamtlauf](.artifacts/native-1789695724186/report.json): 43 Prüfgruppen bestanden, **Gesamtlauf nicht bestanden**, weil der neue Test eine Bildhistorienzeile anhand eines mehrfach verwendeten Prompts auswählte und damit einen unterbrochenen Auftrag statt des fertigen Bildes traf. Der Test verwendet jetzt die eindeutige Auftrags-ID; der abschließende Medienlauf oben prüft den gesamten neuen Pfad. Vor dem Harnessfehler bestanden Core/Settings/Worker, zehn Speicherorte/Shortcuts, der vollständige Projekt-Save/Load/Preview/Crash-Pfad sowie echte SDXL-Ausführung mit zwei lokalen Modellen (A/B/A), Abbruch, Workerende bei Elternabsturz, Arbeitsstand und konsolidierte Beenden-Dialoge. Erstes 512×512-Bild: 30,3 Sekunden. Keine Gewichte nachgeladen, keine simulierte Inferenz.
- Testkorrekturen: Der neue Cleanup-Test verwendete zunächst `now + 1 Sekunde`; ein zweiter später angelegter Fixture-Auftrag konnte die Grenze überschreiten. Feste historische Fixture-Zeitpunkte beseitigen diese Zeitabhängigkeit. Ein paralleler Rust-Lauf scheiterte außerdem im bestehenden OAuth-Loopback-Test mit Windows-Socket-Reset; der abschließende serielle Lauf bestand einschließlich dieses Tests. Keine Änderung am OAuth-Produktcode.
- [Paketprüfung](.artifacts/package-verification-0.17.0.json): gebaute, nativ getestete und portable EXE byteidentisch; Installer identisch zum Build-Artefakt. ZIP-CRC, genau 27 Paketdateien, 24 Runtime-Hashes, Versionen, UTF-8-Anleitung und lokale SHA256SUMS geprüft. SPEC und Originalprompt unverändert, keine Nutzer-/Modellgewichte beigepackt.

Grenzen der Prüfung: Native Dateidialoge verwenden kontrollierte Auswahlwerte. Datei-Drops laufen über kontrollierte Payloads am tatsächlich registrierten Tauri-Callback und anschließend über unveränderte UI/IPC/Dateioperationen; physisches Ziehen aus Explorer/OLE bleibt manuell zu prüfen. Der automatische Bereinigungsbefehl ist nativ geprüft, ein realer stündlicher Zeitablauf wurde nicht abgewartet. Altersfälle verändern ausschließlich Zeitstempel in isolierten Testdatenbanken. Installer wurde gebaut und gehasht; interaktive Neuinstallation/Deinstallation für 0.17.0 nicht wiederholt. Kein Zweit-PC-/Langzeit-/vollständiger M3-Nachweis.

[Recovery-Ansicht](.artifacts/native-1789696041364/workflow-recovery.png), [Speicheransicht](.artifacts/native-1789696041364/workflow-storage.png). Vorherige Dark-Aufnahmen desselben Funktionspakets visuell geprüft; Flächen deckend, Texte und Aktionen lesbar.

## Vorherige Verifikation 0.16.0

### 0.16.0 – lokale Projekte

- `npm run build`, `npm test`: bestanden, 19 Frontendtests. `scripts/desktop.ps1 test`: 106 Rusttests bestanden, 1 bestehender Symlink-Test mangels Windows-Privileg übersprungen. Darunter Projekt-Roundtrip, ausgeschlossene Modellgewichte, geänderte/fremde Zieldateien, Pfadausbruch, falsche Prüfsummen/Versionen, Medienentfernung, Recovery, Range-Vorschau und ihre Hauptfenster-/Manifestgrenzen sowie Backup-/Publish-/Kollisionszustände des Speicherjournals. Migration einer 0.15-Tastaturbelegung ergänzt Strg+S und erhält individuelle Belegungen.
- [Abschließender Windows-Lauf](.artifacts/native-1789694008478/report.json): **21/21 Prüfgruppen bestanden** am ausgelieferten Release-Build. Echte Projektanlage, Medienimport, Container-Speicherung über Strg+S, Änderungen unmittelbar vor dem Speichern, Schließen/Öffnen und exakte Prompt-Wiederherstellung. Fehlende Modellzuordnung blockiert Generieren; falsche Prüfsumme wird abgewiesen und identisches Modell zugeordnet. PNG dekodiert, PCM-WAV und VP8-WebM spielen tatsächlich. Galerieexport erhält Namen/Bytes; Entfernen erhält Originale. Echter Prozessabbruch mit anschließendem Fortsetzen, gemeinsamer Exit-Dialog mit Projektcheckbox und Abbrechen, externer Dateikonflikt ohne Überschreiben. Zusätzlich Galerieimport, Dateierkennung, Suche/Filter, Range-Zugriffe, Neustarts, Dateiaktionen/Papierkorb, Sortierung, Tastaturbedienung und Vergleich in Dark/Light bei 125 %. Keine unbehandelten Frontendfehler.
- [Separater Galerielauf](.artifacts/native-1789693985199/report.json): **15/15 bestanden**. Der gleiche finale Build bestand zuvor auch die Core- und Grundlagenprüfungen im [Lauf mit Dateidialog-Harnessfehler](.artifacts/native-1789693620233/report.json): Einrichtung, Settings/Zoom/Settings-Race, echter Hashworker, Abbruch/Crash/Close-during-save, zehn Speicherorte und Shortcuts. Dieser Gesamtlauf gilt wegen des nachfolgenden Harnessfehlers ausdrücklich nicht als bestanden.
- Native Projekt-Dateidialoge liefern im Harness kontrollierte Auswahlwerte; danach laufen UI, typisierte IPC und Rust-Dateioperationen unverändert. Die Betriebssystem-Dateiauswahl selbst wurde in diesem Paket nicht visuell automatisiert. Projektmedien sind Browser-/PCM-Testdateien, die Modellreferenz ist eine ausdrücklich nicht zur Inferenz verwendete Prüfsummenfixture. Kein neuer GPU-Inferenznachweis in 0.16.0; der Bildworker wurde nicht funktional verändert.
- Frühe Rustläufe fanden eine unzulässige Kompressionsstufe für unkomprimierte ZIP-Einträge und den fehlenden kanonischen Vorschau-Root; beides vor dem finalen Build korrigiert. Der [zweite längere Windows-Lauf](.artifacts/native-1789693892971/report.json) bestand alle Projektchecks, stoppte aber an einer zu frühen Zoom-Messung. Die Prüfung wartet jetzt auf die Darstellung und verlangt weiterhin dieselbe tatsächliche Verdopplung. Beide abschließenden Galerieläufe bestanden.
- [Paketprüfung](.artifacts/package-verification-0.16.0.json): finale getestete EXE, portable EXE und ZIP-EXE byteidentisch; ZIP-CRC/27-Datei-Allowlist, 24 Runtime-Hashes, Installeridentität, Versionsfelder, UTF-8-Anleitung und lokale Prüfsummen bestanden. SPEC und Originalprompt unverändert. Keine Benutzer-/Testmedien oder Modelle im Paket. Installer erstellt; dessen unveränderten Installations-/Deinstallationsablauf nicht erneut ausgeführt.

Grenzen: kein kompletter M3-/SPEC-Abnahmelauf, kein zweiter physischer PC, kein Crash genau während eines echten großen Dateispeicherns (Journalphasen sind Rusttests), keine neue Prüfung einer vollen 2-GiB-Datei. Editorzustände, automatische Recovery-Bereinigung/Historie, Doppelklickzuordnung und vollständige HF-Modellreferenzen bleiben offen. Siehe [Projektumfang](docs/PROJECTS.md).

## Frühere Verifikation 0.15.0

# Testergänzung 0.15.0: Speicherorte, Shortcuts und Bildansicht

- `npm run build`, Desktop-/Inno-Build und Portable-Paket erfolgreich. `npm test`: **19 bestanden**. Finaler Rustlauf: **100 bestanden, 1 bestehender Windows-Symlinktest mangels Privileg ignoriert**. `git diff --check` ohne Fehler.
- Neue Rustprüfungen: alte Settings ohne neue Felder migrieren zu Standardpfaden/-kürzeln; getrennte Speicherorte, Erhalt alter Dateien, relative/überlappende Pfade und neu angelegte identische Ordner mit unterschiedlicher Schreibweise; reservierte/belegte/ungültige Kürzel und Entfernen; neue temporäre Bildorte über Neustart, Recovery, Galerie-Speichern und gezieltes Verwerfen/Papierkorb-Bereinigung mit Erhalt unbekannter Dateien. Drei zusätzliche Frontendtests prüfen Tastennormalisierung, IME/AltGr, Konflikte/Reservierungen und geänderte/entfernte Belegungen.
- [Umfangreicher nativer Windows-Lauf](.artifacts/native-1789691423965/report.json): **61/61 bestanden**. Core, reale SDXL-Erzeugung per Strg+Enter, A/B/A mit beiden lokalen Checkpoints, Abbruch/Parent-Crash/Recovery/Exit, sämtliche Galerie-, Miniatur-, Markierungs-, Dateiaktions-, Papierkorb-, Sortier- und Vergleichsprüfungen. Keine unbehandelten Frontendfehler. Erste 512×512-Generierung 12,3 Sekunden auf RTX 4080. Während A lief, wurde der temporäre Ordner geändert: A behielt den alten Ort, B verwendete den neuen und A nach Rückstellung wieder den alten. Gespeicherte Medien und bestehende Aufträge blieben erhalten.
- [Gezielter Lauf am endgültigen Build](.artifacts/native-1789691682186/report.json): **19/19 bestanden**. Nach der zusätzlichen kanonischen Ordneralias-Prüfung erneut kompletter Core- und Settingspfad sowie alle vier neuen Grundlagen-Prüfgruppen: zehn Speicherorte per UI/Neustart, Konflikt-/Reservierungsprüfung und tatsächliche Umbelegung, Galerie-Dialogschutz/ungestörte Texteingabe, vollständiges Hochformat-Einpassen und 100 % bei 100/125 % UI-Skalierung, Standardrücksetzung. Dieser Build unterscheidet sich vom 61er-Lauf ausschließlich durch die zusätzliche Speicherpfad-Nachprüfung nach Ordneranlage und deren Rusttest; Bildengine/Frontend sind unverändert.
- Die tatsächliche GPU-Warteschlange wurde bereits im [ersten 0.15-Lauf](.artifacts/native-1789691031930/report.json) geprüft: A beendet vor B, Abbruch wartender Aufträge, Pause bei Crash und bewusstes Resume der ursprünglichen Modell-/Parameterdaten. Dieser Gesamtlauf stoppte anschließend an einer veralteten Galerie-Testannahme (`200%` als CSS-String). Die neue Prüfung misst die sichtbare Verdopplung, reales Maus-Pan und Rücksetzung und ist im 61er-Lauf bestanden.
- [Paketprüfung](.artifacts/package-verification-0.15.0.json): gebaute, final getestete und ausgelieferte EXE byteidentisch; ZIP-CRC/Dateiliste, 24 Runtime-Hashes, Installeridentität, Versionsfelder, UTF-8-Anleitung und lokale Prüfsummen geprüft. SPEC und Originalprompt unverändert. Keine Medien, Modelle oder Nutzereinstellungen im Paket.

Ein Rust-Zwischenlauf meldete im unveränderten realen OAuth-Loopbacktest einmal Windows `ConnectionReset` (10054). Der anschließende vollständige Lauf bestand unverändert; dieser sporadische Testfehler wurde nicht durch Abschwächung der Prüfung verdeckt. Ein erster Rustlauf nach der Pfadumstellung erkannte außerdem einen ungültigen historischen Jobnamen; die Recovery behandelt solche Aufträge wieder als unterbrochen, statt den gesamten Start abzubrechen.

Grenzen: keine vollständige SPEC-/M0–M12-Abnahme. Projekt-/allgemeine Recovery-/Proxy-Arbeitsabläufe bleiben offen; ihre konfigurierten Ziele sind noch kein Ausführungspfad. Assistent, Editoren und weitere Medienadapter werden dadurch nicht als implementiert ausgegeben. Kein frischer realer HF-Download in benutzerdefinierte Ziele in diesem Paket; Downloadplanung verwendet die geprüften effektiven Pfade und bestehende Integrations-/Resume-Tests bestanden. Installer gebaut und auf Paketidentität geprüft, unveränderten Installations-/Deinstallationslebenszyklus nicht erneut ausgeführt.

---

# Testergänzung 0.14.0: Bildvergleich, Sortierung und Tastatur

- `npm run build`, Desktop-/Inno-Build und Portable-Paket erfolgreich. `npm test`: **16 bestanden**. Vollständiger finaler Rustlauf: **97 bestanden, 1 bestehender Windows-Symlinktest mangels Privileg ignoriert**. `git diff --check` ohne Fehler.
- Drei neue Rusttests: Alle sechs Sortierrichtungen über 61 echte Dateien und zwei Seiten, Filterung vor Pagination und Ablehnung unbekannter Sortierwerte; Vergleich mit zwei echten PNGs, Headermaßen und unveränderten Bytes; Abweisung veralteter/duplizierter Identitäten, Nicht-Bilder, beschädigter Quellen, Traversal und falscher Galerie-Wurzel. Versionierter Medienabruf verweigert Ersatzdateien (409) und fremde WebViews (403).
- Zwei neue Frontendtests prüfen begrenzten gemeinsamen Zoom/Ausschnitt inklusive Rücksetzen und nicht endlicher Werte sowie die Zuordnung der Wipe-Position mit beiden Endpunkten. Ein anfänglicher Test fand negatives Null beim Rücksetzen; die Koordinaten werden jetzt eindeutig auf Null normalisiert.
- [Finaler nativer Windows-Lauf](.artifacts/native-1789689650090/report.json): **46/46 Prüfungen bestanden**. Core, Einstellungen, Browser-/OAuth-Grundpfad, alle bisherigen Galerie-, Miniatur-, Markierungs-, Dateiaktions- und Papierkorbtests erneut bestanden. `gallery_compare` wird aus dem echten HF-Website-WebView durch ACL abgewiesen. Keine unbehandelten Frontendfehler.
- Vier zusätzliche native Prüfungen: Sortierung von 61 realen Bilddateien nach Name/Größe/Änderungsdatum in beide Richtungen, korrekte Seiten und Neustartpersistenz; Strg+A/Esc, Links/Rechts mit Umschalt, F2 und Entf einschließlich Dialogabbruch und ungestörter Texteingabe; zwei Originalbilder dekodieren, identische gemeinsame Zoom-/Pan-Transformationen, Nebeneinander/Wipe, Trennlinie per Maus/Tastatur mit Endpunkten und A/B-Tausch; Hochformat/Alpha, unverzerrtes Einpassen, deckender heller Dialog vollständig innerhalb des Fensters bei 125 % UI-Skalierung, explizite Fehler für beschädigte/veraltete Quellen und byteidentische Originale.
- [Nebeneinander](.artifacts/native-1789689650090/gallery-compare-side.png), [Wipe](.artifacts/native-1789689650090/gallery-compare-wipe.png) und [hell/125 %/Hochformat](.artifacts/native-1789689650090/gallery-compare-light-scaled.png). Die gleichen Ansichten wurden bereits am identischen finalen EXE-Build im [gezielten Vergleichslauf](.artifacts/native-1789689622442/report.json) visuell geprüft.
- [Paketprüfung](.artifacts/package-verification-0.14.0.json): gebaute, getestete und ausgelieferte EXE byteidentisch; ZIP-CRC, genau 27 Paketdateien, 24 Runtime-Hashes, Installeridentität, Versionsfelder, UTF-8-Anleitung und lokale Prüfsummen bestanden. SPEC und Originalprompt unverändert; keine Nutzer-/Modelldaten beigepackt.

Frühere Läufe sind keine Abnahme: [erster Gesamtlauf](.artifacts/native-1789689286501/report.json) stoppte, weil die zusätzliche Bedienzeile die Miniaturen unter den sichtbaren Bereich schob und der Sichtbarkeitstest nur den großen Listencontainer anscrollte. Der Test scrollt nun zur ersten Karte; die Aktionen sind zusätzlich kompakt gruppiert und die Tastaturhilfe eingeklappt. Zwei anschließende Vergleichsläufe ([1](.artifacts/native-1789689400350/report.json), [2](.artifacts/native-1789689504299/report.json)) drückten Tastenkürzel unmittelbar nach Dialogschluss, während die Auswahl bis zur frischen Liste noch gesperrt war. Die Testschritte warten jetzt auf die aktive Auswahl und legen die zwei Vergleichsbilder ausdrücklich fest. Danach bestanden gezielter und vollständiger Lauf.

Grenzen: deterministische Canvas-/Dateifixtures für die neuen UI-Prüfungen, keine simulierte KI-Erzeugung als Produktnachweis. Bildengine unverändert; letzter vollständiger realer SDXL-/GPU-Nachweis in 0.13.0. Kein 20.000-Dateien-Dauerlasttest oder Spitzenverbrauchsbenchmark; kein pixelmetrischer ICC-/HDR-/Animationsvergleich. Installer gebaut, unveränderten Installations-/Deinstallationslebenszyklus nicht erneut ausgeführt. M3 ist weiterhin nicht abgeschlossen.

---

# Testergänzung 0.13.0: Auswahl, Dateiverwaltung, Metadaten und Papierkorb

- `npm run build`, Desktop-/Inno-Build und Portable-Paket erfolgreich. `npm test`: **14 bestanden**. Vollständiger finaler Rustlauf: **94 bestanden, 1 bestehender Windows-Symlinktest mangels Privileg ignoriert**. `git diff --check` ohne Fehler.
- Sieben zusätzliche Rusttests prüfen echte Windows-Dateihandles für Umbenennen, Mehrfachverschieben, Papierkorb und Wiederherstellen; Bytes, Identitäten und Markierungen bleiben erhalten. Namenskollisionen, veraltete Versionen, ungültige Namen/Endungen, belegte Dateien und fehlende Bestätigung bewirken keine erste Dateiänderung. Separates endgültiges Löschen betrifft nur registrierte ausgewählte Dateien.
- Recovery mit Journalzuständen vor/nach Rename sowie nach Delete und injiziertem SQLite-Fehler geprüft. Recovery führt keine weiteren Dateioperationen aus. Medienprotokoll verlangt lokale Haupt-WebView und registrierte Papierkorbidentität; unbekannte Ersatzdatei und gelöschte Einträge bleiben gesperrt. Modell-/Promptsuche folgt der gebundenen Datei, nicht einer Ersatzdatei; Inhaltsänderung blendet die Herkunft aus. Bildauftrag folgt neuer Dateiadresse, behält Metadaten und kann nach endgültigem Löschen keine Originalkopie erneut ausgeben/speichern. Unbekannte Zusatzdatei bleibt erhalten.
- Drei neue Frontendtests prüfen Strg-Umschalten, normale Vorschauklicks, Bereichsauswahl in beiden Richtungen, additive Strg/Umschalt-Auswahl und doppelte/fehlende Identitäten.
- [Finaler nativer Windows-Lauf](.artifacts/native-1789687393070/report.json): **61/61 Prüfungen bestanden**. Core, Einstellungen, Browser/OAuth, vier neue IPC-ACL-Sperren im echten HF-Website-WebView, Galerieimport/Wiedergabe, Favoriten/Tags, Raster/Cache und bisherige Sammelmarkierungen erneut geprüft. Keine unbehandelten Frontendfehler.
- Echte SDXL-Inferenz mit vorhandenen Juggernaut-XL- und DreamShaperXL-Turbo-Modellen auf Vulkan erneut geprüft, einschließlich A/B/A-Wechsel, laufendem Abbruch, Workerende bei Elternabsturz, Arbeitsstand-Wiederherstellung und konsolidierten Beenden-Dialogen. Das erste 512×512-Bild wurde in 12,7 Sekunden erzeugt. Keine Modelle nachgeladen und keine simulierte Inferenz als Ergebnis verwendet.
- Sechs neue native Prüfungen: Strg-/Umschalt-Auswahl in Raster/Liste; Unicode-Umbenennen und Sammelverschieben mit byteidentischen PNG-/WAV-/WebM-Medien und erhaltenen Tags; bestätigtes Verschieben in Papierkorb und echte Bildvorschau; Neustartpersistenz; Wiederherstellungs-Namenskonflikt ohne Überschreiben; erfolgreiches Wiederherstellen; getrennte Bestätigung/Abbrechen für endgültiges Löschen und Leeren; gesperrte alte Vorschauadresse; leerer Papierkorb nach weiterem Neustart.
- Ein tatsächlich generiertes SDXL-Bild ist über Modell und Prompt auffindbar. Umbenennen, Verschieben, Papierkorb und Wiederherstellen erhalten dessen Parameter und byteidentische Ausgabe. Endgültiges Löschen entfernt die Papierkorbdatei und bekannte temporäre Originalkopie, erhält den Auftrags-Snapshot und sperrt Bildausgabe sowie erneutes Speichern. [Deckender Bestätigungsdialog](.artifacts/native-1789687393070/gallery-trash-confirm.png) visuell geprüft; [Auswahl](.artifacts/native-1789687393070/gallery-ctrl-shift.png), [Papierkorb](.artifacts/native-1789687393070/gallery-trash-preview.png) und vorherige Hell-/Dunkel-Galerieaufnahmen liegen ebenfalls im Berichtordner.
- [Paketprüfung](.artifacts/package-verification-0.13.0.json): gebaute, nativ getestete und ausgelieferte EXE byteidentisch. ZIP-CRC, genau 27 Paketdateien, alle 24 Runtime-Hashes, Installeridentität, Versionsfelder, UTF-8-Anleitung und veröffentlichte lokale Prüfsummen bestanden. SPEC und Originalprompt unverändert; keine Nutzer-/Modelldaten beigepackt.

Der erste Gesamtlauf [native-1789687110274](.artifacts/native-1789687110274/report.json) stoppte nach 57 bestandenen Prüfungen an einer falschen Testannahme: Die gesperrte gelöschte Medienadresse liefert ohne CORS-Freigabe einen Fetch-Fehler statt eines vom Browser lesbaren 403-Status. Der Test erwartet jetzt diesen tatsächlichen WebView-Fehler; der Rust-Protokolltest prüft zusätzlich den 403-Status. Anschließend wurden begrenzte Papierkorb-Abfragen, erneute Identitätsprüfung am geöffneten Vorschauhandle und eine Papierkorb-Vorschaufehlermeldung fertiggestellt. Nur der oben verlinkte zweite Gesamtlauf gilt als Abnahme des ausgelieferten Builds.

Grenzen: Dateiaktionen nativ mit drei Medientypen und einem echten KI-Bild; kein 20.000-Dateien-Papierkorb-/Dauerlasttest, kein voller Datenträger und kein echter Stromausfall mitten in einem Dateisystemaufruf. Journal-Recovery durch vorbereitete Zustände und SQLite-Fehler geprüft. Native UI-Tests nutzen ein isoliertes Profil. Bestehender Installations-/Deinstallationslebenszyklus unverändert und nicht erneut durchgeführt. M3 ist insgesamt weiterhin offen; Implementierungsgrenzen stehen in [PROJECT_STATUS.md](PROJECT_STATUS.md) und [GALLERY.md](docs/GALLERY.md).

---

# Testergänzung 0.12.0: Mehrfachauswahl und Sammelmarkierungen

- `npm run build`, Desktop-/Inno-Build und Portable-Paket erfolgreich. `npm test`: **11 bestanden**. Vollständiger Rustlauf: **87 bestanden, 1 bestehender Windows-Symlinktest mangels Privileg ignoriert**. `git diff --check` ohne Fehler.
- Vier zusätzliche Rusttests prüfen gemeinsame Favoriten-/Tagaktionen auf Bild-/Video-/Audio-Datei-Fixtures, Erhalt individueller Tags und Originalbytes sowie erneutes Öffnen der Datenbank. Ein Konflikt oder injizierter SQLite-Schreibfehler bei der letzten Datei rollt auch die vorherigen Zeilen zurück. Geänderte, ersetzte oder fehlende Dateien, falsche Wurzeln/Traversal, doppelte Dateiidentitäten, leere/übergroße Auswahlen und das Taglimit einer einzelnen Datei führen zu keinen Teiländerungen. Kleine Dateifixtures prüfen Speicherlogik, keine Medienwiedergabe oder Inferenz.
- [Finaler nativer Windows-Lauf](.artifacts/native-1789686096358/report.json): **37/37 Prüfungen bestanden**. Core, Einstellungen, Browser-/OAuth-Grundpfad, Galerie-Wiedergabe, Favoriten/Tags sowie Raster/Cache erneut erfolgreich. Der neue Befehl `gallery_annotate_batch` wird aus dem tatsächlichen HF-Website-WebView durch ACL abgewiesen.
- Drei zusätzliche native Prüfungen: echte PNG-/WebM-/WAV-Dateien gemeinsam auswählen; Raster-/Listenwechsel erhält die Auswahl; Favorit betrifft nur die zwei ausgewählten von drei Medien. Gemeinsamer Unicode-Tag wird bei allen ergänzt, individueller Tag bleibt erhalten. Auswahl wird nach der Aktion aufgehoben. Nach Neustart Markierungen erhalten; Tagentfernung ohne Beachtung der Groß-/Kleinschreibung und Favoritenaufhebung funktionieren und bleiben nach einem zweiten Neustart gespeichert. Alle Originale durchgehend byteidentisch.
- Veraltete Revision der letzten Datei über echte IPC geprüft: keine Markierung der Auswahl wird geändert. Suche und Seitenwechsel heben die Auswahl auf. **Alle auf dieser Seite auswählen** erfasst 50 sichtbare Seiteneinträge und keine weiteren Seiten. Nach Wechsel von einer beschädigten Bild-Fixture zu abspielbarem Audio bleibt kein alter Vorschaufehler sichtbar; eine neue Auswahl entfernt die vorherige Abschlussmeldung. [Sammelauswahl mit drei Medientypen](.artifacts/native-1789686096358/gallery-batch-selection.png) visuell kontrolliert.
- [Paketprüfung](.artifacts/package-verification-0.12.0.json): getestete, gebaute und ausgelieferte EXE byteidentisch; ZIP-CRC, 27 erlaubte Paketdateien, 24 Runtime-Hashes, Versionsfelder, UTF-8-Anleitung und Prüfsummen bestätigt. SPEC und Originalprompt unverändert; keine Benutzer-/Modelldaten im Paket.

Ein früherer nativer Lauf bestand die damaligen Funktionsprüfungen. Bei der Sichtkontrolle wurden dennoch zwei veraltete Meldungen gefunden: die Abschlussmeldung nach erneuter Auswahl und ein verspäteter Vorschaufehler des vorherigen Mediums. Beide korrigiert, native Prüfschritte ergänzt und die neu gebaute EXE im oben verlinkten finalen Lauf vollständig erneut geprüft.

Grenzen: native Sammeländerungen mit drei unterschiedlichen Medientypen; 50er-Auswahl und Seitenabgrenzung separat geprüft. Schreibfehler per SQLite-Trigger injiziert, kein echter voller Datenträger oder Stromausfall. Keine seitenübergreifende Auswahl, Sammel-Dateiaktionen oder neue GPU-Inferenzabnahme; Bildengine unverändert, letzter vollständiger GPU-Nachweis 0.9.0. Installer gebaut, unveränderten Installationslebenszyklus nicht erneut ausgeführt.

---

# Testergänzung 0.11.0: Rasteransicht und Bildminiaturen

- `npm run build`, Tauri-/Inno-Build und Portable-Paket erfolgreich. `npm test`: **11 bestanden**. Vollständiger Rustlauf: **83 bestanden, 1 bestehender Windows-Symlinktest mangels Privileg ignoriert**.
- Sechs zusätzliche Rusttests erzeugen echte PNG-/JPEG-/WebP-/GIF-/BMP-Dateien und prüfen 320-Pixel-Miniaturen mit Seitenverhältnis, PNG-Alpha, JPEG-EXIF-Drehung, fehlende Vergrößerung kleiner Bilder und unveränderte Originalbytes. Cache-Wiederverwendung nach erneutem Öffnen, Dateiänderung/Entfernung, veraltete Versionskennung, beschädigte Cacheeinträge, fehlender Cachepfad, Cache-Neuaufbau sowie Byte-/Eintragsverdrängung geprüft. Andere Galeriewurzeln, Traversal, beschädigte/ungeeignete Medien, zu große Quelldateien und übergroße BMP-Abmessungen werden abgewiesen. Codec-Fixtures sind keine KI-Ergebnisse.
- Ein zusätzlicher Frontendtest prüft die Zwei-Anfragen-Grenze, Entfernen obsolet gewordener wartender Karten und Fortschritt nach einer fehlgeschlagenen Vorschau.
- [Finaler nativer Windows-Lauf der ausgelieferten EXE](.artifacts/native-1789685077466/report.json): **34/34 Prüfungen bestanden**. Core, Einstellungen, Browser-/OAuth-Grundpfad, Bild-/Video-/Audio-Galerie, Favoriten und Tags erneut erfolgreich. Beide neuen Thumbnail-Befehle werden aus dem tatsächlichen HF-Website-WebView durch ACL abgewiesen.
- Drei neue native Prüfungen verwenden 61 tatsächliche PNG-Dateien mit 1600 × 900 Pixeln. Das Raster zeigt dekodierte Miniaturen mit 320 × 180 Pixeln und lädt zunächst nur sichtbare Karten; Scrollen lädt weitere. Raster-/Listenwechsel erhält die Auswahl, Seitenwechsel zeigt 50 bzw. 11 Dateien. Cache und Listenpräferenz bleiben über Neustart erhalten. Cache-Neuaufbau über die UI funktioniert; alle 61 Originale bleiben byteidentisch.
- Eine anschließend absichtlich extern geänderte Testdatei erhält eine neue Version; die alte Anfrage wird abgewiesen und die Miniatur wird zu 160 × 320 Pixeln erneuert. Die Hochformat-Miniatur bleibt innerhalb der festen 4:3-Kartenfläche. Beschädigte PNG-Fixture zeigt **Keine Miniatur** und einen Viewerfehler, bleibt selbst unverändert. [Helle Ansicht](.artifacts/native-1789685077466/gallery-grid-light.png) und [dunkle Ansicht mit Hochformat und Fehlerkarte](.artifacts/native-1789685077466/gallery-grid-dark.png) visuell kontrolliert.
- [Paketprüfung](.artifacts/package-verification-0.11.0.json): getestete, gebaute und ausgelieferte EXE identisch; ZIP-CRC, 27 erlaubte Paketdateien, 24 Runtime-Hashes, Versionsfelder, UTF-8-Anleitung und Prüfsummen bestätigt. SPEC und Originalprompt unverändert. Keine Benutzer-/Modelldaten beigepackt.

Ein erster nativer Lauf stoppte an der Testinstrumentierung: Die geschützte Tauri-invoke-Funktion ließ sich nicht für einen Aufrufzähler ersetzen. Die Prüfung zählt nun tatsächlich geladene Bildkarten. Bei der nachfolgenden Sichtkontrolle fiel eine zu hohe Hochformatkarte auf; die Miniatur ist jetzt innerhalb einer festen Fläche positioniert. Der finale Lauf oben prüft ausdrücklich dieses Seitenverhältnis und verwendet die danach neu gebaute EXE. Frühere Läufe gelten nicht als Abnahme der finalen Darstellung.

Grenzen: native Prüfung mit 61 Bildern, kein 20.000-Dateien-/Dauerlasttest und kein Speicher-Spitzenverbrauchsbenchmark. Cache-Verdrängung mit kleineren Testbudgets geprüft, nicht durch Füllen von 64 MiB. Kein neuer GPU-Inferenzlauf, da die Bildengine unverändert ist; letzter vollständiger Nachweis in 0.9.0. Keine Video-/AVIF-Miniaturen, ICC-/HDR-Abnahme oder vollständige Virtualisierung. Installer gebaut und geprüft, unveränderten Installationslebenszyklus nicht erneut durchlaufen.

---

# Testergänzung 0.10.0: Favoriten und Tags

- `npm run build`, Desktop-/Inno-Build und Portable-Paket erfolgreich. `npm test`: **10 bestanden**. Finaler vollständiger Rustlauf: **77 bestanden, 1 bestehender Windows-Symlinktest mangels Privileg ignoriert**.
- Fünf zusätzliche Rusttests prüfen Tag-Normalisierung und Unicode-/Mengen-/Längengrenzen, SQLite-Persistenz nach erneutem Öffnen, echte Windows-Dateiidentität und Umbenennung, Abweisung veralteter Revisionen/Datei-IDs/Wurzeln sowie atomaren Erhalt bei injiziertem Commitfehler. Filter greifen vor der 50er-Pagination; Tags gelöschter Dateien erscheinen nicht mehr im Filter. Originalbytes bleiben unverändert.
- [Finaler nativer Windows-Lauf](.artifacts/native-1789682778646/report.json): **31/31 Prüfungen bestanden**. Core, Einstellungen, integrierter Browser-/OAuth-Grundpfad und alle fünf Galerieprüfungen erneut erfolgreich. Der neue Befehl `gallery_annotate` wird aus dem tatsächlichen HF-Website-WebView durch ACL abgewiesen.
- Drei zusätzliche native Prüfungen: Favorit setzen, Unicode-Tags hinzufügen und doppelte Namen zusammenfassen; Tagsuche mit Favoriten-/Tagfilter kombinieren; sauberer Neustart mit erhaltenen Markierungen. Anschließendes echtes Umbenennen im Dateisystem erhält die Zuordnung. Eine neue Datei am alten Pfad übernimmt keine Markierungen; veraltete Revision und alte Datei-ID werden abgewiesen. Tag entfernen und Favorit aufheben bleiben nach einem weiteren Neustart wirksam. Originalbild bleibt durchgehend byteidentisch. [Gefilterte Galerieansicht](.artifacts/native-1789682778646/gallery-favorites-tags.png) visuell kontrolliert.
- [Paketprüfung](.artifacts/package-verification-0.10.0.json): getestete, gebaute und ausgelieferte EXE byteidentisch; ZIP-CRC, 27 erlaubte Paketdateien, 24 Runtime-Hashes, Versionsfelder, UTF-8-Anleitung und Paketprüfsummen bestätigt. SPEC und Originalprompt unverändert; keine Benutzer-/Modelldaten beigepackt. `git diff --check` ohne Fehler.

Ein vorheriger Rustlauf scheiterte im bestehenden OAuth-Loopbacktest beim Lesen der Socketantwort mit Windows-Fehler 10054 (ConnectionReset). Der abschließende vollständige Wiederholungslauf bestand ohne Änderung an diesem Test oder der OAuth-Implementierung. Dieser erste Lauf wird nicht als bestanden gezählt.

Grenzen: Dateiumbenennung und Persistenz auf dem vorhandenen Windows-/NTFS-System geprüft; keine FAT-/ReFS-/laufwerksübergreifende oder PC-Wechsel-Abnahme und kein großer Medienbestands-Lasttest. SQLite-Fehler wurde per Trigger injiziert, kein physisch voller Datenträger. Inferenz ist unverändert und wurde in diesem Lauf nicht erneut ausgeführt; letzter vollständiger realer GPU-Nachweis ist 0.9.0. Installer gebaut, unveränderten Installationslebenszyklus nicht erneut ausgeführt. Thumbnail-Raster, Modell-/Prompt-Suche, Mehrfachaktionen, Papierkorb, Drag-and-drop und Projekte bleiben offen.

---

# Testergänzung 0.9.0: gemeinsame Mediengalerie

- Frontend-/Desktop-/Inno-Build und Portable ZIP erfolgreich. `npm test`: **10 bestanden**. Rusttests: **72 bestanden, 1 bestehender Windows-Symlinktest wegen fehlenden Privilegs ignoriert**.
- Fünf neue Rusttests prüfen echte Ordnerbäume, Bild-/Video-/Audio-Erkennung nach Endung, Suche/Filter/Pagination, nachträglich hinzugefügte Dateien, Pfadgrenzen und Windows-Namen, Kopieren mit Originalerhalt und Namenskollisionen sowie exakte begrenzte Bytebereiche. Das Medienprotokoll lehnt andere WebViews, falsche Galeriewurzeln und Traversal ab. Diese kleinen Fixtures prüfen Datei-/Protokolllogik, keine Inferenz oder Codec-Kompatibilität.
- [Finaler nativer Windows-Lauf](.artifacts/native-1789681955947/report.json): **46/46 Prüfungen bestanden**. Die fünf neuen Galerie-IPC werden aus dem echten HF-Website-WebView durch ACL abgewiesen. Core, Einstellungen, Browser-/OAuth-Grundpfad, reale A/B/A-SDXL-Generierung sowie Bild-Exit und Recovery erneut erfolgreich.
- Ordner **Medien-Test** über die native UI angelegt. Importbefehl kopiert ein echtes PNG mit Unicode-Dateinamen, eine PCM-WAV-Audiodatei und ein VP8-WebM-Video; Quelle/Ziel bytegleich und Quellen erhalten. PNG vollständig dekodiert (320×180), Zoom per Tastatur geprüft. Audio und Video mit echten Wiedergabezeit-Fortschritten geprüft, dabei stummgeschaltet. Diese Medien sind ausdrücklich Wiedergabe-Fixtures, keine KI-Ausgaben.
- Eine anschließend über das Dateisystem hinzugefügte Datei erscheint ohne manuelles Aktualisieren. Dateiname/Pfad-Suche und Typfilter greifen. Doppelter Import erhält das vorhandene Ziel und erzeugt einen eindeutigen neuen Dateinamen; ungültige Pfade/Namen werden abgewiesen, eine fehlende Quelle in einem gemischten Import wird separat gemeldet und gültige Dateien trotzdem kopiert.
- Der Medienhandler liefert eine echte Bytebereichsanfrage exakt als 206 mit den erwarteten Bytes. Beschädigte MP4-Fixture zeigt einen Vorschaufehler; die Datei bleibt erhalten. Ordner und Medien bleiben nach regulärem Neustart verfügbar, unabhängig von der Bildauftragshistorie. [Videovorschau](.artifacts/native-1789681955947/gallery-video.png), [Bildansicht](.artifacts/native-1789681955947/gallery-images.png) visuell kontrolliert.
- Ein tatsächlich lokal erzeugtes gespeichertes Bild bietet weiter **Einstellungen wiederherstellen**. Vollständiger Parametersatz entspricht dem ursprünglichen Auftrag; kein neuer Auftrag entsteht, neue Generierung braucht erneut die Ausführbarkeitsprüfung.
- [Paketprüfung](.artifacts/package-verification-0.9.0.json): getestete, gebaute und ausgelieferte EXE identisch; ZIP-CRC, Versionsfelder, UTF-8-Anleitung, 27 erlaubte Dateien und 24 Runtime-Hashes geprüft. Keine Benutzer-/Modelldaten im Paket; SPEC und Originalprompt unverändert. Unveränderten Installer-Lebenszyklus nicht erneut ausgeführt.

Ein erster isolierter Galerielauf stoppte an einer zu frühen Filter-Testabfrage: Die alte Audiozeile hatte ebenfalls genau einen Treffer. Der Test wartet nun auf den tatsächlichen Suchtreffer. Dieser Lauf zählt nicht als bestanden. Der zunächst eingeschränkte Rustlauf konnte den Windows-Secretstore nicht verwenden; finaler Lauf im regulären Benutzerkontext mit explizitem Windows-Ressourcencompiler erfolgreich.

Grenzen: Wiedergabe konkret für PNG, PCM-WAV und VP8-WebM nachgewiesen; keine Zusage für sämtliche MP4/MOV/MKV-/Audio-Codecs oder RAW. Native Dateiauswahl-/Explorer-Fenster wurden nicht automatisiert bedient; Importpfad wurde direkt über seine typisierte IPC geprüft, Ordneranlage und Viewer über die UI. Kein großer 20.000-Dateien-Lasttest, echter voller Datenträger, unterbrochener 8-GiB-Import oder zusätzliche GPU-/Offline-Abnahme. Tags, Papierkorb, Drag-and-drop, Thumbnails, Projekte und übrige M3-Anforderungen bleiben offen.

---

# Testergänzung 0.8.0: Bildwarteschlange und Einstellungen wiederherstellen

- `npm run build`, `npm test` (**10 bestanden**), Rusttests (**67 bestanden, 1 bestehender Windows-Symlinktest mangels Privileg ignoriert**), Tauri-/Inno-Build und Portable-Paket erfolgreich.
- Drei neue Rusttests prüfen Abbruch eines wartenden Auftrags ohne Abbruch des laufenden, Freigabe echter Windows-Dateisperren, Neuberechnung der Position, reguläres Beenden und Crash mit unveränderten pausierten Auftragsdaten, fehlenden Autostart, 20-Warter-Grenze sowie fehlgeschlagenen SQLite-Commit ohne falsche Statusänderung. Kleine Datei-Fixtures sind Speicher-/Schedulerprüfungen, keine Inferenznachweise. SQLite-Fehler per Trigger injiziert; kein physisch voller Datenträger.
- [Nativer Windows-Lauf](.artifacts/native-1789680730133/report.json): **44/44 Prüfungen bestanden**, isolierte SQLite/WebView-Sitzung mit ausgelieferter 0.8.0-EXE. Core, Einstellungen, eingebetteter OAuth/Website-Browser, A/B/A-Generierung, Galerie und Bild-Exit-/Recovery-Lebenszyklus erneut erfolgreich. Die neuen Resume-/Cancel-Befehle werden aus dem echten Website-WebView durch ACL abgewiesen.
- Während Juggernaut XL tatsächlich mit 1024×1024 und 60 Schritten generiert, DreamShaper XL über die native Studio-Oberfläche mit eigenem Prompt, negativem Prompt, 512×512, 4 Schritten, CFG 2, Seed 93 und DPM++ 2M eingereiht. Nachträgliche Formularänderung verändert keinen Auftrag. Dritter wartender Auftrag unter Aufträge abgebrochen; laufendes A bleibt aktiv, C hat keinen Startzeitpunkt.
- [Reale FIFO-Aufträge](.artifacts/native-1789680730133/queue-results.json): A fertig, bevor B startet; höchstens ein Auftrag mit Zustand running beobachtet. Beide PNG-Abmessungen entsprechen ihren Parametern, Modellhashes unterscheiden sich korrekt. [Auftragsansicht](.artifacts/native-1789680730133/image-queue-jobs.png).
- Gespeichertes B in der Galerie geöffnet: **Einstellungen wiederherstellen** übernimmt exakt Modellpfad, beide Prompts und alle Parameter ins Studio. Anzahl der Jobs unverändert; Generieren bis zur erneuten Ausführbarkeitsprüfung gesperrt. [Ansicht](.artifacts/native-1789680730133/image-restore-settings.png).
- App während echter A-Generierung mit wartendem B beendet: A wird unterbrochen, B pausiert, kein Autostart. Vor Wiederherstellung des Arbeitsstands ist Resume gesperrt. Anschließend **Erneut einreihen** in der nativen Auftragsansicht: B wird mit identischem Hash/Parametersatz wirklich ausgeführt. Zweite Wiederaufnahme desselben fertigen Auftrags abgewiesen; gespeichertes Galeriebild bytegleich erhalten. [Pausierte Aufträge](.artifacts/native-1789680730133/image-queue-paused.png).
- [Paketprüfung](.artifacts/package-verification-0.8.0.json): getestete, gebaute und ausgelieferte EXE bytegleich; ZIP-CRC, 27 erlaubte Dateien, 24 Runtime-Hashes, UTF-8-Anleitung, Versionen und Paketprüfsummen geprüft. SPEC und Originalprompt unverändert. Keine Modelle oder Benutzerdaten beigepackt. Installer gebaut; unveränderten Installer-Lebenszyklus nicht erneut durchlaufen, letzter Nachweis 0.6.0.

Grenzen: reale Inferenz auf RTX 4080/Vulkan mit den beiden dokumentierten SDXL-Checkpoints. Keine breitere GPU-/Qualitäts-/Netzwerkblockade-Abnahme. Der native Warteschlangentest verwendet drei Aufträge; die Grenze 20 ist im Rusttest geprüft. Kein neues vollständiges HF-Login mit Benutzerzustimmung im automatisierten Lauf. Vollständige M2-/M3-Abnahme und die verbleibenden Produktanforderungen bleiben offen.

---

# Testergänzung 0.7.1: deckender Beenden-Dialog

- `npm run build` (über Desktopbuild), `npm test` mit **10 bestandenen Tests**, Tauri-/Inno-Build und Portable-Paket erfolgreich. Ausschließlich Theme-CSS und Versionsfelder geändert; Beenden-/Speicherlogik unverändert. Rust-/Inferenz- und vollständige Lebenszyklustests nicht erneut ausgeführt; letzter Nachweis unten für 0.7.0.
- [Native Darstellung in vier Kombinationen](.artifacts/dialog-themes-1789679967180/report.json): explizit Dunkel bei hellem Systemsignal, explizit Hell bei dunklem Systemsignal sowie Systemmodus mit jeweils dunklem und hellem Signal. Das Systemfarbsignal wurde nur in der isolierten WebView über CDP emuliert; keine Windows-Nutzereinstellung geändert. Der echte Beenden-Dialog wurde durch eine ungespeicherte Studio-Eingabe und den nativen Fensterschließen-Befehl geöffnet.
- Hintergrund jeweils vollständig deckend: `rgb(26, 30, 32)` bzw. `rgb(255, 255, 255)`, Opazität 1; nur die Fläche hinter dem Dialog bleibt absichtlich abgedunkelt. [Dunkle Ansicht](.artifacts/dialog-themes-1789679967180/dialog-dark-light.png) und [helle Ansicht](.artifacts/dialog-themes-1789679967180/dialog-light-dark.png) visuell geprüft. Abbrechen funktioniert in allen vier Kombinationen.
- [Paketprüfung](.artifacts/package-verification-0.7.1.json): gebaute, nativ geprüfte und ausgelieferte EXE byteidentisch; ZIP-CRC, 27 erlaubte Paketdateien, alle 24 Runtime-Hashes, Versionsfelder, UTF-8-Anleitung und Paketprüfsummen bestätigt. SPEC und Originalprompt unverändert. Benutzer-App und ungespeicherte Benutzerbilder wurden nicht angefasst.

---

# Testergänzung 0.7.0: Studio und Bild-Lebenszyklus

- Produktionsbuild, Rust-/Tauri-EXE, Inno-Installer und Portable ZIP erfolgreich. `npm test`: **10 bestanden**. Rust: **64 bestanden, 1 bereits dokumentierter Windows-Symlinktest wegen fehlenden Privilegs ignoriert**.
- Sieben neue Rusttests prüfen 61 ungespeicherte PNG-Fixtures über Neustart und vollständiges Speichern, Speicherfehler ohne stillen Verlust, gesperrte Datei mit wiederholbarer Löschung, Erhalt unbekannter Benutzerdateien/Galeriebilder, Pfadgrenzen, Crash-/Startpräferenz, ein bereits vollständiges PNG vor dem finalen Job-Commit sowie begrenzte Eingaben und Ablehnung beschädigter Auftragseinträge. Diese Fixtures prüfen Speicherlogik und sind keine Inferenznachweise.
- [Finaler nativer Windows-Lauf](.artifacts/native-1789667755239/report.json): **40/40 Prüfungen bestanden**, mit isolierter SQLite/WebView-Sitzung und der tatsächlich ausgelieferten EXE. Core-/Einstellungs-/Worker-/Close-Race-Regression sowie integrierter OAuth- und Browserpfad erfolgreich. Auch alle neuen Bild-Workspace-/Recovery-/Discard-IPC werden aus dem echten HF-Website-WebView durch ACL abgewiesen.
- Reale vorhandene Juggernaut-XL-/DreamShaper-XL-Gewichte erneut auf RTX 4080/Vulkan ausgeführt: A/B/A, PNG-Vorschau, unveränderlicher Auftrag, Galerie-PNG/Metadaten, gespeicherte Vorschau ohne temporäres Original, kontrolliertes Workerende. [Auftragsnachweise](.artifacts/native-1789667755239/image-results.json). Keine Modelle heruntergeladen. Die kurzen Läufe sind Funktions-, keine Qualitätsbenchmarks.
- Echte laufende Generierung unter **Aufträge** mit Fortschritt sichtbar. **Abbrechen** im Beenden-Dialog lässt den realen Denoising-Worker laufen; **Bildauftrag abbrechen** beendet ihn. Erzwungener App-Abbruch beendet den Worker; beim Neustart wird der Job unterbrochen angezeigt und der gespeicherte Prompt samt temporären Ergebnissen zur Wiederherstellung angeboten. Keine Inferenz-Fortsetzung behauptet.
- Native Modellwahl zeigt beide tatsächlichen Bibliothekseinträge mit GB. A/B/A stellt Schritte/Guidance wieder her und behält den Prompt; Ansichtswechsel erhält das Formular. Öffnen eines bestimmten Bildauftrags zeigt dessen tatsächliches PNG.
- Nativer Beenden-Dialog: **Abbrechen** erhält App und alle Entwürfe; eingebetteter HF-WebView wird ausgeblendet und danach wieder eingeblendet. **Arbeitsstand behalten** erhält echte ungespeicherte Bilder über einen regulären Neustart, ohne Galerie-Kopie. **Bilder speichern** speichert alle Entwürfe; Startpräferenz erhält die Eingaben. **Bilder verwerfen** löscht nur den neuen ungespeicherten echten PNG-Entwurf und erhält alle gespeicherten Galeriebilder. Leerer Neustart und dauerhaft gespeicherte Modellparameter bestätigt. Auch ein reiner Prompt ohne Generierung löst die gemeinsame Warnung aus.
- [Paketprüfung](.artifacts/package-verification-0.7.0.json): getestete/gebaute/ausgelieferte EXE identisch; ZIP-CRC, 27 erlaubte Dateien, alle 24 Runtime-Hashes, Versionsfelder, UTF-8-Anleitung und SHA256SUMS geprüft. SPEC und Originalprompt bytegleich. Benutzer-App und Originalbibliothek wurden nicht verändert. Installer gebaut; Installer-Lebenszyklus unverändert, letzter vollständiger Nachweis weiterhin 0.6.0.

Zwei vorherige native Läufe stoppten an Testbedingungen: zunächst am Navigationsbutton mit aktivem Auftragszähler, danach beim Lesen der noch asynchron ladenden Modellliste. Die Selektoren/Wartebedingungen wurden korrigiert. Diese Läufe werden nicht als bestanden gezählt; der finale Lauf oben ist vollständig separat dokumentiert.

Grenzen: Arbeitsstand wird nach 450 ms Eingaberuhe gesichert; die letzte noch nicht geschriebene Eingabe kann bei hartem Crash fehlen. Fehlerhafter Galeriepfad und gesperrte Datei sind geprüft, kein echter voller Datenträger/OS-Stromausfall simuliert. Automatische Temporärdatenbereinigung, drei geschützte Recovery-Punkte, vollständige Projekte/Galerie, Bildwarteschlange, 18+-Sperre, Netzwerkblockade und weitere GPUs bleiben offen. Verlauf wird noch vollständig aus SQLite gelesen; nur die UI erweitert ihn schrittweise.

---

# Testergänzung 0.6.1: falsche Suchtreffer

- Frontend-/Tauri-/Inno-Build erfolgreich. `npm test`: **10 bestanden**. Rusttests: **57 bestanden, 1 bereits dokumentierter Symlinktest mangels Windows-Privileg ignoriert**. Vier neue Tests prüfen automatische Verzeichnisausschlüsse mit manuellem Ordnerzugang, vollständige Pfadkomponenten statt Teilzeichenketten, Migration ohne Referenz-/Dateiverlust und Safetensors-Zwischendaten ohne Modellgewichte.
- [Native Migration einer SQLite-Backup-Kopie der echten 0.5.1-Bibliothek](.artifacts/native-1789665836324/report.json): **20/20 Prüfungen bestanden**, davon fünf neue Bibliotheksprüfungen. Alle **2.617 Referenzen** erhalten; **48 erkannte Modellformate**, **34 unbestätigte Kandidaten**, **2.535 ausgeblendete alte Treffer**. Unter anderem Python-`.pth`, Vim-`.pt`, Office-ONNX und Bibliothekstests nicht mehr in der Hauptansicht. Bekannte Juggernaut-/Qwen-Dateien bleiben sichtbar; Trainings-Tensorcontainer werden getrennt eingeordnet.
- Native UI: Standardfilter zeigt nur erkannte Modellformate, Kandidaten und alte ausgeblendete Treffer bleiben separat zugänglich, 50 Karten pro Seite und Seitenwechsel funktionieren. Kategorien bleiben nach Neustart erhalten. Juggernaut aus der migrierten Liste wird korrekt ins Studio übergeben; echte Runtime-/GPU-Vorprüfung erfolgreich. [Zähler](.artifacts/native-1789665836324/legacy-filtering.json), [Screenshot](.artifacts/native-1789665836324/filtered-models.png). Die laufende Benutzer-App und deren Originaldatenbank wurden nicht verändert.
- [Native Core-/Download-/Import-Regression](.artifacts/native-1789665971359/report.json): **27/27 bestanden**. Reale HF-Testgewichte werden weiterhin gefunden, strukturell geprüft und am Originalort eingebunden. Textdateien mit `.pth`/`.pt` werden nicht übernommen. Ein binärer unbestätigter Checkpoint bleibt als Kandidat separat zugänglich. Bekannte Modelldatei bleibt bei späterer Beschädigung sichtbar; erneute Prüfung, Abbruch, Entfernen nur der Referenz und Neustart funktionieren. Keine unbemerkten Frontendfehler.
- Ein erster separater Download-/Importlauf scheiterte vor dem Import: Der Test sendete Enter, bevor der erstmalige native Website-WebView bereit war. Er verwendet jetzt den vorhandenen, erst nach Bereitschaft aktivierten **Go**-Button. Der erfolgreiche Wiederholungslauf ist oben verlinkt; kein fehlgeschlagener Lauf wird mitgezählt.
- [Paketprüfung](.artifacts/package-verification-0.6.1.json): ZIP-CRC, 27 erlaubte Programm-/Runtime-Dateien, 24 Runtime-Hashes, UTF-8-Anleitung, Version, Paketprüfsummen und Identität beider getesteter EXE-Kopien mit dem ausgelieferten Programm bestätigt. Keine Benutzerbibliothek, Modelldateien oder Testdaten im Paket. SPEC und Originalprompt unverändert. Installer neu gebaut; dessen vollständiger Lebenszyklus wurde in 0.6.1 nicht erneut ausgeführt, letzter Nachweis unten für 0.6.0.

Grenzen: keine neue vollständige Suche über sämtliche realen Benutzerlaufwerke; automatische Ausschlüsse wurden in kontrollierten Rust-Suchbäumen geprüft, native Vollsuche weiterhin bewusst abgebrochen. Die alten Suchlaufzähler bleiben als historisches Ergebnis erhalten; die neue Anzeige filtert die vorhandenen Referenzen. Ausschlussverzeichnisse und typische Gewichtsnamen sind konservative Heuristiken. Unbekannte Formate/Namensschemata können in den Kandidaten stehen; gezielte Ordnersuche bleibt verfügbar. Keine allgemeine Modell-/Inferenzzertifizierung und keine Änderung des vollständigen Produktumfangs.

---

# Testergänzung 0.6.0

- `npm run build`, `npm test`, Rusttests und Tauri-/Inno-Releasebuild erfolgreich. **10 Frontendtests; 53 Rusttests bestanden, 1 ausdrücklich ignoriert.** Neue Rustprüfungen decken Parametergrenzen, echten Sampling-Fortschritt statt Tensor-Ladebalken, fehlende Runtime, PNG-Dekodierung/Abmessungen/Korruption, stabile Auftragsreihenfolge und Recovery sowie Schnellsuchwurzeln und HF-Cache-Pfadgrenzen ab.
- [Vollständige native Prüfung der finalen paketierten EXE](.artifacts/native-1789665002625/report.json): **49/49 bestanden**. Alle bisherigen Core-/HF-/OAuth-/Browser-/Download-/Importprüfungen und acht neue Bild-/Schnellsuchprüfungen. Neue Image- und Schnellsuch-IPC aus dem echten HF-WebView werden durch ACL abgewiesen. Kein unbemerkter Frontend-Laufzeitfehler.
- Schnellsuche schließt an den tatsächlich vorhandenen typischen Modellablagen/HF-Caches ab, findet den vorhandenen ComfyUI-SDXL-Checkpoint und erzeugt beim Wiederholen keine Duplikate. Keine vollständige Suche über alle Benutzerlaufwerke als abgeschlossen behauptet. [Suchdaten](.artifacts/native-1789665002625/quick-scan.json).
- Native Vorprüfung lehnt zusätzliche DLL und veränderte festgelegte Runtime-Datei ab. Ein strukturell gültiger, aber unvollständiger Safetensors-Container meldet UNet, CLIP-L, CLIP-G und beide VAE-Teile als fehlend. Ungültige Parameter/Sampler und parallele Generierungen werden abgewiesen.
- Echte UI-Generierung mit vorhandenem **Juggernaut XL v9** auf **RTX 4080, Vulkan**: PNG 512×512, 10 Schritte, CFG 5, Euler/Karras, Seed 42. Vorschau entspricht den PNG-Bytes. Formularänderung während des Auftrags verändert dessen Prompt nicht. Speichern erzeugt separate PNG-/Metadaten-Dateien; wiederholtes Speichern überschreibt nichts. Gespeicherte Vorschau funktioniert nach Entfernen des temporären Originals und App-Neustart. [Screenshot](.artifacts/native-1789665002625/image-generated.png).
- Realer Wechsel **Juggernaut A → DreamShaper XL Turbo B → Juggernaut A** ohne Gewichtsdownload erfolgreich; Hashidentität von A erhalten. B: 4 Schritte, CFG 2, DPM++ 2M/Karras; zweiter A-Lauf: 2 Schritte. Diese kurzen Läufe prüfen Ausführung/Modellwechsel, keine empfohlene Bildqualität. [Auftragsdaten](.artifacts/native-1789665002625/image-results.json), [Modelldetails](MODEL_COMPATIBILITY.md).
- Abbruch über den echten Studio-Button während Denoising beendet den Worker; kein fertiges Ergebnis ausgegeben. Erzwungenes Beenden des App-Prozesses während Denoising beendet dessen `sd-cli.exe`; Neustart zeigt unterbrochenen Auftrag, startet keine Inferenz und erhält Galerie und Auftragsreihenfolge. Prozessende geprüft; keine separate VRAM-Telemetrie-/Spitzenverbrauchsmessung.
- [Installer-Lebenszyklus der finalen Ausgabe](.artifacts/installer-1789665004154/report.json): **11 Prüfungen bestanden**, jeweils tatsächliche isolierte Installation/Neuinstallation/Deinstallation in System/Hell/Dunkel. Installierte EXE und alle 24 Runtime-Dateien entsprechen den erwarteten Hashes, Deinstallation entfernt bekannte Programmdateien und erhält hinzugefügte Benutzerdateien. Keine Benutzerinstallation oder Windows-Theme-Einstellung geändert. Portable-Ziel und simulierte alte NSIS-Installation werden abgewiesen.
- [Paketprüfung](.artifacts/package-verification-0.6.0.json): ZIP-CRC und 27 erlaubte Programm-/Runtime-Dateien, Hashes aller Runtime-Dateien, UTF-8-Anleitung, Byteidentität von gebauter/getesteter/ausgelieferter EXE und Installer sowie Versionen und Prüfsummen bestätigt. Keine Modelle, Nutzerdaten oder Zugangsdaten beigepackt. Runtime-Bootstrap mit demselben lokalen, hashgeprüften Archiv erfolgreich reproduziert. SPEC/Originalprompt unverändert.

Gefundene und korrigierte Fehler: Der erste Schnellsuch-UI-Test las noch das Ergebnis des vorherigen Ordnerscans; er wartet nun auf den richtigen Suchmodus und normalisiert Windows-Pfadpräfixe. Bildaufträge wurden nach Neustarts aufgrund von SQLite-REPLACE/rowid umsortiert; die Abfrage sortiert nun nach unveränderlicher Erstellungszeit, mit wiederholtem Neustarttest. Sporadische lokale HTTP-/Callback-Fehler wurden auf den übernommenen Socketmodus eingegrenzt: akzeptierte Verbindungen erhalten explizit blockierende Lesezugriffe mit Zeitlimit. Der Callback-Test verzögert nun absichtlich die ersten Requestbytes; alle Rusttests bestehen anschließend auch parallel. Grundlage: [Windows accept](https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-accept). Die früheren fehlgeschlagenen Läufe werden nicht als bestanden gezählt.

Explizite Grenzen: Der echte HF-Dateisymlink-Test kann ohne Windows-Symlinkprivileg hier keine Fixture erzeugen (Fehler 1314) und ist mit Begründung ignoriert. Seine syntaktischen Repository-/Blob-Grenzen sind separat getestet; kein realer Symlink-Ausführungstest behauptet. Ebenso offen: deaktiviertes Netzwerk/OS-Netzwerksperre, weitere GPUs, 768/1024-Pixel-Abnahme, OOM-/Disk-Fault-Injection, längere Last-/Benchmarkmessung, vollständige Modellherkunft/Lizenzzuordnung, 18+-Sperre, automatische Entwurfsbereinigung und vollständige Galerie/Medien-Recovery. Die Vorprüfung ist keine allgemeine Modell- oder Sicherheitszertifizierung. Sichtprüfung des realen Bildes und der Studio-/Galerieansicht erfolgt, keine vollständige Accessibility-Abnahme.

---

# Testergänzung 0.5.1

- Frontendbuild, Tauri-Release und Inno-Installer erfolgreich; **10 Frontendtests und 46 Rusttests bestanden**. Drei zusätzliche Rusttests prüfen mehrere Suchwurzeln, nicht verfügbare Wurzeln, gemeinsame Pfad-IDs mit Ordnersuche, Ressourcen-/Tiefengrenzen, Abbruch ohne Verlust vorhandener Einträge, Ausschluss von Netzlaufwerken und Migration alter Scan-Zustände.
- [Native Prüfung der paketierten EXE](.artifacts/native-1789662061019/report.json): **41/41 bestanden**. Der echte Button **Full scan** startet die Erkennung der tatsächlich vorhandenen lokalen Laufwerksbuchstaben; steigende Pfadzähler sind in der UI sichtbar. Währenddessen ist ein weiterer Scan gesperrt. **Cancel scan** beendet die Suche und übernimmt keine Teilresultate. Die sechs bisherigen Importtests sowie sämtliche bisherigen Core-/HF-/Browser-/Downloadprüfungen bestehen weiter.
- `model_scan_full` aus dem echten HF-Website-WebView wird nativ durch ACL abgewiesen. Keine unbemerkten Frontend-Laufzeitfehler. [Screenshot des Suchbuttons und Fortschritts](.artifacts/native-1789662061019/full-scan.png) vorhanden.
- Ein vollständiger Mehrwurzel-Lauf wurde in isolierten Testverzeichnissen abgeschlossen. Der native Suchlauf über echte Benutzerlaufwerke wurde bewusst abgebrochen; kein vollständiger PC-Durchlauf als getestet behauptet. Keine Modelle ausgeführt oder Originaldateien verändert.
- [Paketprüfung](.artifacts/package-verification-0.5.1.json): ZIP-CRC, exakt drei Programmdateien, UTF-8-Anleitung, Bytegleichheit mit getesteter EXE und gebautem Installer, Versionsnummern und SHA-256 bestätigt. SPEC und Originalprompt unverändert.
- Erster Rustbuild stoppte wegen zu breit geänderter Versionsnummern in Cargo.lock. Abhängigkeitsversionen vollständig wiederhergestellt; nur App-Version geändert. Danach alle Rusttests und der Releasebuild erfolgreich.

Weiter offen: vollständiger Lauf über einen großen realen PC, tatsächliches Abziehen eines Laufwerks, weitere Volume-Mountpoints ohne Laufwerksbuchstaben und sämtliche in der Importdokumentation genannten Format-/Runtime-Grenzen. Installer 0.5.1 gebaut; Lifecycle-Nachweis unten gilt 0.4.2.

---

# Testergänzung 0.5.0

- Frontendbuild, Tauri-Release und Inno-Installer erfolgreich. **10 Frontendtests und 43 Rusttests bestanden**. Acht neue Rusttests decken Safetensors-Struktur, Grenzen/Überlauf, doppelte Tensor-Namen, Index-Pfade/fehlende Teile, Referenzpersistenz, veränderte/fehlende Dateien, Abbruch, GGUF-/Pickle-Kandidaten und LoRA-Kennzeichnung ab.
- [Native Prüfung der paketierten EXE](.artifacts/native-1789661375616/report.json): **40/40 bestanden**. Alle bisherigen Core-/HF-/Browser-/OAuth-Abbruch-/Downloadprüfungen sowie sechs Importprüfungen. Reale HF-Testgewichte aus `hf-internal-testing/tiny-random-gpt2`: 453.864 Bytes, SHA-256 `8111d5afb0715dbf5a31396d31432cb56370ba23f6650a035ea0fc8a20b4e500`. Kein Modell geladen oder ausgeführt.
- Import über die echte Modellansicht mit Unicode-Ordnerpfad: Format, GB, Familienname, beschädigte Datei, ungeprüfter Checkpoint und fehlende Index-Teile korrekt. Junction zu einem anderen Testordner übersprungen. Wiederholter Scan ohne Duplikate; Quelldatei-Hash unverändert.
- Fehlende Datei wird bei geöffneter Ansicht erkannt; erneute Strukturprüfung erkennt Korruption und erfolgreiche Wiederherstellung. Abgebrochener Scan übernimmt keine neuen Referenzen. Relative Pfade abgewiesen. Entfernen aus der Liste erhält die Quelldatei. Referenzen und Originalhash überstehen App-Neustart.
- Native HF-Website kann `model_library_list`, `model_scan_start` und `model_library_forget` nicht aufrufen (ACL-Ablehnung). Alle fünf neuen Commands derselben lokalen Capability zugeordnet. Keine unbemerkten Frontend-Laufzeitfehler.
- [Screenshot](.artifacts/native-1789661375616/model-import.png) der echten Modellkarte visuell geprüft: Größe, Status, Pfad, Prüfumfang und Aktionen lesbar ohne Überlappung in der geprüften Fenstergröße. Kein vollständiger Accessibility-/Sprach-/Größen-Test.
- Ein erster nativer Lauf fand eine echte Fehlklassifizierung: Eine unmögliche Safetensors-Headerlänge erschien als ungeprüft. Dateilängen-/Überlaufprüfung erfolgt nun vor der Lesegrenze; zu kurze Dateien sind ungültig, tatsächlich übergroße Header bleiben ungeprüft. Rustregressionstest und vollständiger nativer Wiederholungslauf bestanden. Erster lokaler Rustlauf scheiterte außerdem an fehlendem `rc.exe` im PATH; Buildskript findet nun das installierte Windows SDK. Danach vollständige Rusttests bestanden.
- [Paketprüfung](.artifacts/package-verification-0.5.0.json): ZIP-CRC, genau drei Programmdateien, UTF-8-Anleitung, Bytegleichheit von gebauter/getesteter/ausgelieferter EXE und Installer sowie SHA-256 bestätigt. SPEC und Originalprompt unverändert. Keine Nutzermodelle oder echten Nutzerzugangsdaten verwendet/verändert.

Installer 0.5.0 neu gebaut; der unten dokumentierte Lebenszyklustest gilt **0.4.2**, ohne erneute Installation der 0.5.0. Weiter offen: echter Laufwerksausfall, alle Grenzfälle sehr großer Ordner/Indizes, HF-Caches mit Symlinks, native Ordnerdialog-Bedienung (Test verwendet Pfadeingabe), vollständige Runtime-/Lizenz-/Modellvalidierung und Inferenz. Strukturprüfung ist keine Sicherheits- oder Kompatibilitätszertifizierung.

---

# Testergänzung 0.4.2

- [Native Core-Prüfung der paketierten EXE](.artifacts/native-1789612479293/report.json): **15/15 bestanden**. Paketinhalt, CRC, EXE-Identität und SHA-256 geprüft.

- Frontendbuild, Tauri-Release und Inno-Setup kompilieren. 10 Frontendtests und 35 Rusttests bestanden. Ein paralleler erster Rust-Build fand RC.EXE nicht; der sequenzielle Lauf besteht.
- [Installer-Lebenszyklus](.artifacts/installer-1789612348112/report.json): 11 Prüfungen bestanden. Tatsächliche isolierte Installation/Neuinstallation/Deinstallation in System/Hell/Dunkel, App-Bytevergleich, Zusatzdateien erhalten, portabler Zielordner abgewiesen, simulierte alte NSIS-Installation ohne Änderungen abgewiesen. Systemmodus wählte entsprechend Windows dunkel.
- Kein echter Benutzer-Installer entfernt, kein Windows-Theme geändert. Neue separate Test-App-IDs, keine Verknüpfungen und kein Start der Benutzer-App. Keine visuelle Abnahme: Computer-Use-Kernel scheiterte an der Sandbox-Initialisierung (`apply deny-read ACLs`). Theme-Auswahl in Setup-/Uninstall-Protokollen geprüft.
- Offen: Systemmodus bei tatsächlich hellem Windows/hohem Kontrast, alle sichtbaren Installerseiten, fehlende WebView2-Runtime, echter NSIS-Wechsel und Codesignierung.

---

# Testergänzung 0.4.1

- Frontend-/Desktop-/NSIS-Build erfolgreich, **10 Frontendtests** und **35 Rusttests** bestanden.
- [Native Prüfung der paketierten EXE](.artifacts/native-1789611130190/report.json): **34/34 bestanden**. Echte HF-Suchkarte zeigt GB; Gesamtgröße stimmt mit der Summe der Dateien des konkreten GPT-2-Commits überein. Kleine echte Download-Auswahl und lokale Liste zeigen **< 0.01 GB**. Keine unbemerkten Frontendfehler.
- Fehlende/teilweise Größen, leere Listen, Null, kleine Werte, DE/EN und Überlaufgrenzen getestet. Neuer Größen-Command ist für Website-WebView gesperrt; vorhandene Download-/Browser-/Login-Abbruch-/Core-Prüfungen erneut durchlaufen.
- Erster Rustlauf: vorhandener lokaler HTTP-Test `cancellation_keeps_partial_and_bad_hash_never_publishes` schlug mit `download_resume_unsupported` statt `download_hash` fehl. Ohne Codeänderung bestand der vollständige Wiederholungslauf. Ursache dieses sporadischen Testfehlers ist nicht geklärt; nicht als behoben gewertet.
- ZIP-Inhalt/CRC, Identität der getesteten EXE, UTF-8-Anleitung und Paketprüfsummen verifiziert. Installer gebaut, Installation/Deinstallation nicht geprüft. Private/gated Größen und große Repositories gesondert offen; bei Abruffehlern wird unbekannt angezeigt.

---

# Testergänzung 0.4.0

[Native Prüfung der ausgelieferten EXE](.artifacts/native-1789610509905/report.json): **34/34 bestanden**. **34 Rusttests**, **8 Frontendtests**, Frontend-/Desktop-/NSIS-Build erfolgreich. Paket-CRC/Inhalt, EXE-Identität, UTF-8-Anleitung und SHA-256 bestätigt.

| Bereich | Implementierung | Verifikation |
| --- | --- | --- |
| Integrierter App-Login | Seit 0.3.1 vorhanden | Nutzer bestätigt tatsächlichen Login; keine automatische Refresh-/SSO-Abnahme |
| Dateiauswahl/Vorschau | Nativ aufgelöste Auswahl, Commit/Größe/Lizenz/Ziel, einmalige Plan-ID | Native UI ohne Vorauswahl; Vorschau startet keinen Transfer |
| Reale HF-Dateien | Rust HTTPS/Redirect-Allowlist/Streaming | 454.671 Bytes aus zwei Dateien auf festem Commit; LFS-SHA-256 und Git-Blob geprüft |
| Pause/Fortsetzung | Asynchroner Abbruch, tatsächliche Dateilänge und strikte Content-Range-Prüfung | Kontrollierter verzögerter HTTP-Transfer stoppt; Wiederöffnung setzt per Range am korrekten Byte fort |
| Fehler/Abbruch/Retry | Teile behalten, expliziter Neustart bei fehlender Resume-Unterstützung | HTTP 200 auf Range verwirft keine Teile; Cancel/Restart/Hashfehler nativ in Rust geprüft |
| Queue/Priorität/Recovery | Ein aktiver Transfer, priorisierte nächste Auswahl, Neustart pausiert | HTTP-Prioritätsfolge und erhaltene vorhandene Zieldaten geprüft |
| Veröffentlichung/lokale Liste | Geprüfte Kopie + Rename, keine Runtime-Behauptung | Tatsächliche Dateien/Hashes, erkennbare gleich große Korruption, erneute Prüfung und App-Neustart nativ bestanden |
| Sicherheitsgrenzen | Lokale Commands, validierte Windows-Pfade, HF-HTTPS-Hosts, keine CDN-Bearer-Header im Codepfad | Pfad-/Host-/Range-/Hash-Rusttests, reale Remote-ACL-Ablehnung für Downloadliste, manipulierte/verbrauchte Plan-Eingaben abgewiesen |

Offen: tatsächliche private/gated Transfers, Netz-/Disk-Fault-Injection aller Betriebssystemfälle, große Mehrdatei-Repositories, plattformübergreifende Laufwerksmigration, volle Accessibility, kompletter Rust-Audit und Installer-Lebenszyklus. Kein Modell ausgeführt. Ein früher Suchlauf am nicht indexierten internen HF-Repo ist kein bestandener Downloadnachweis; der finale Lauf nutzt dessen echte Website-Übergabe.

---

## Historische Prüfungen bis 0.3.1

# Testergänzung 0.3.1

[Native Prüfung der ausgelieferten EXE](.artifacts/native-1789609392616/report.json): **29/29 bestanden**, dazu **26 Rusttests**, **8 Frontendtests**, erfolgreicher Frontend-/Desktop-/NSIS-Build. ZIP-Inhalt/CRC, EXE-Identität, Anleitung und Paketprüfsummen bestätigt. Originalprompt/SPEC unverändert.

- Echte HF-Loginseite öffnet durch den App-Button im isolierten integrierten WebView; S256-PKCE vorhanden, privilegierte IPC abgewiesen, Passwortformular sichtbar. Keine Zugangsdaten eingegeben.
- Gefälschter Callback-State abgewiesen. Gültige Ablehnung über tatsächliche WebView-Navigation an den exakten Loopback-Endpunkt verarbeitet; Konto bleibt leer, App kehrt zur Kontoansicht zurück.
- Neuer Versuch hat frischen State; Abbruch beendet den Listener. Rusttest schließt falschen Host, Port, Pfad, Schema, Credentials und Fragment von der Callback-Ausnahme aus.
- Alle bisherigen Core-/öffentlichen HF-API-/Website-Prüfungen weiterhin bestanden. Vollständiger erfolgreicher Login mit einem echten Konto im integrierten Browser, Refresh und Drittanbieter-SSO nicht automatisiert geprüft.

---

## Historische Prüfungen bis 0.3.0

# Aktuelle Testergänzung 0.3.0

Stand: 17. September 2026. [Native Release-Prüfung](.artifacts/native-1789608618032/report.json) **26/26 bestanden**, Frontend **8/8**, Rust **25/25**. Die geprüfte EXE ist bytegleich im portablen Paket enthalten.

| Bereich | Implementierung | Prüfung |
| --- | --- | --- |
| App-OAuth | Public Client/PKCE/Windows Credential Manager | Nutzer bestätigt Login und Konto-Prüfung; automatischer Refresh/Kontowechsel weiter offen |
| Echte Website im Studio | Nativer separater Kind-WebView | Reale HF-Seite geladen; getrennte Screenshots visuell geprüft |
| Privilegiengrenze | Nur `webviews: ["main"]`, kein Fenster-/Remote-Match; Caller-Check | Vier echte Remote-IPC-Aufrufe durch ACL abgewiesen; Rust-Capability-Test |
| Navigation/Modellübergabe | HF-Allowlist, kontrollierte Popups/externe Links, Repo-Erkennung | Adressablehnung und echte Detailübergabe nativ; Domain-/Scheme-/IPv4-/IPv6-Grenzen in Rust |
| Lebenszyklus/Layout | Serialisierte Mutationen, Owner-ID, native Bounds | Tabwechsel, stale Owner, Zoom/Bounds nativ bestanden |
| Website-Sitzung | Eigener persistenter Profilordner | Synthetischer Cookie nach App-Neustart im isolierten WebView2-Testprofil vorhanden; kein echter Website-Login-Test |
| Core/API-Regression | Vorhandene reale Implementierung | 15 Core- und sechs HF-Prüfungen bestanden; keine unbehandelten UI-Fehler |
| Distribution | Portable ZIP/NSIS 0.3.0 | CRC, drei Dateien, UTF-8, EXE-Identität und Prüfsummen geprüft; Installer-Lebenszyklus offen |

Der frühere Lauf `.artifacts/native-1789608502556/report.json` gilt nicht als bestanden: Ein bereits autorisierter Standardbrowser schloss den Test-OAuth ab, bevor der erwartete offene Port gemessen wurde. Das Test-Credential wurde entfernt. `LOCAL_STUDIO_TEST_OAUTH_BROWSER=1` ist jetzt ein gesonderter Test für einen nicht angemeldeten Systembrowser; die routinemäßigen API-/Website-Tests starten ihn nicht. Keine Änderung an den Nutzerdaten oder der eigentlichen Nutzeranmeldung.

---

## Historische Testmatrix bis 0.2.1

# Testmatrix

Stand: 17. September 2026, Core + Hugging Face 0.2.1. „Geplant“, „implementiert“ und „getestet“ sind getrennte Aussagen. Ohne konkreten Nachweis gilt ein Test als ausstehend. Die Tabelle bündelt Anforderungen aus `SPEC.md`; Einzelprüfungen werden beim jeweiligen Arbeitspaket ergänzt. Der erste M0-Core-Pfad ist implementiert und nativ geprüft; M0 bleibt teilweise offen. Der erste M1-HF-Pfad ist implementiert; Medien-/KI-Inferenzbereiche bleiben offen.

| ID | SPEC | Meilenstein | Anforderung / erforderlicher Nachweis | Implementierung | Teststatus |
| --- | --- | --- | --- | --- | --- |
| DOC-01 | 0–123 | Alle | Vollständigen Masterprompt unverändert bewahren | `SPEC.md` vorhanden | Bestanden: SHA-256 gleich `prompt`, siehe Status |
| CORE-01 | 0–6 | M0 | Native Windows-App startet; ein Tauri/React/Rust/SQLite-Stack; keine simulierten Funktionen | Core implementiert | Bestanden: Frontend-/Tauri-/NSIS-Build 0.2.1, Release-E2E 22/22; Gesamt-M0 offen |
| CORE-02 | 7–8 | M0 | System/Light/Dark, Akzentfarbe, DE/EN/Fallback, UI-Zoom/Shortcuts; Einstellungen über Neustart | Implementiert | DE/EN/Theme, Zoom/Reset, Neustartpersistenz sowie konkurrierendes Speichern/Zoom und Schließen während Speicherung/Pfadaktualisierung nativ bestanden; Frontendtests; vollständige UI-Variantenabnahme offen |
| CORE-03 | 9 | M0/M3/M4 | Frei belegbare zentrale Shortcuts, Konflikte, Undo-Limit, Save/Undo/Redo/Ansicht | Zentrale Kürzel/Save ab 0.15/0.16, Editor-Undo/Redo mit Limit ab 0.19; weitere Medieneditoren offen | 0.19: Historie/Verzweigung unitgetestet, eigene Kürzel nativ über Neustart geprüft |
| CORE-04 | 10–11 | M0/M1/M5 | Einrichtung, Datenstamm und alle Einzelpfade; portable/Windows-Nutzerpfade; keine ungefragten großen Downloads | Einrichtung/Datenstamm implementiert; Einzelpfade/HF/Modelle offen | Einrichtung, Stammwechsel mit Originalerhalt/stabiler DB und portable Releasebetrieb nativ bestanden; Einzelpfade ausstehend |
| CORE-05 | 1, 26 | M0/M2 | CPU/RAM/GPU/VRAM/Disks real erkennen; unbekannte Werte; Kapazitätswarnung und optionale Livewerte | Inventar implementiert; Kapazitäts-/Livefunktionen geplant | Nativ Ryzen 9 9950X3D, RTX 4080, AMD/virtuelle Adapter und Laufwerke erkannt; unbekanntes VRAM korrekt unbekannt |
| CORE-06 | 4, 23, 112 | M0 | Echter SHA-256-Job: Referenzhash, Queue, Status, Fehler, Abbruch; UI bleibt bedienbar | Implementiert | Bestanden: echter Worker-Hash, sichtbares Ergebnis, wartender/laufender Abbruch und fehlende Datei; zwei Rusttests für aktive Jobs über dem 250er-Historienlimit und Sortierung; kein Inferenznachweis |
| CORE-07 | 52–54, 107–108 | M0/M3 | Sauberer Exit, Crashmarker/unterbrochene Jobs, Logs; später Sitzungs-/Medien-Recovery, Bereinigung mit Schutzregeln | Marker/Jobs/Logs implementiert; Medien-Recovery/Bereinigung geplant | Bestanden: sauberer Neustart und harter Abbruch mit unterbrochenem Job; vollständige Medien-Recovery ausstehend |
| MOD-01 | 12, 14–16 | M1 | HF-Suche/Pagination/Filter/Model Cards/Lizenzen, Repo/Revision/Variante; verwaltbar vs. ausführbar | Suche/Details/Commit/Dateien implementiert; Download/Verwaltung offen | Reale Suche (40 Treffer), Pagination, Aufgabenfilter, GPT-2-Details/Model Card, fehlende Revision und keine behauptete Runtime nativ bestanden |
| MOD-02 | 12–13 | M1 | OAuth/Logout/Kontowechsel, geschützter Token, falscher Token/gated ohne Zugang; HF-WebView-Sitzung ohne privilegierte IPC | Tokenpfad/Windows-Store und OAuth-Code implementiert; Client registriert, Browserlogin aktiviert; WebView offen | Falscher Token real abgewiesen; synthetischer Store-/Callback-Test bestanden. Echte positive Kontoanmeldung, Refresh, gated/private und WebView ungeprüft. Registrierung nach ausdrücklicher Freigabe abgeschlossen; nativer Browserstart und Callback-Abbruch geprüft |
| MOD-03 | 17–19 | M1 | Manueller Scan, Kandidat vs. erkannt, Import ohne Verschieben, fehlendes Modell/Laufwerk; Kopieren-Prüfen-Umschalten-Löschen | Geplant | Ausstehend; Crash/Abbruch während Verschieben testen |
| MOD-04 | 20–22 | M1/M2 | Updates nur auf Aktion, alte Daten bis Prüfung; Erweiterungen kontextbezogen; Downloads Pause/Resume/Abbruch/Retry/Priorität/Recovery | Geplant | Ausstehend; Netzwerkausfall und voller Datenträger testen |
| JOB-01 | 23–25 | M2/M7 | A läuft, B wählen/einreihen: A bleibt A; A/B/A-Einstellungen; kein Re-Download; ausgewählt vs. geladen | Geplant | Ausstehend |
| JOB-02 | 24, 26–27, 112–113 | M2/M7 | Echter Fortschritt/Phasen, Tabstatus, Ressourcenprüfung, OOM/Timeout/Worker-Shutdown, lokale Benchmarks, verständliche Fehler | Geplant; Core-Fehlerbasis implementiert | Ausstehend |
| GAL-01 | 34–39 | M2/M3 | Echte Galerieordner, sichere Pfadänderung, Explorer-Watcher, Drag/Strg+Drag, eindeutige Namen, temporäre Ergebnisse und Werkzeugtransfer | Geplant | Ausstehend; andere Laufwerke/Kollisionen testen |
| GAL-02 | 40–43, 117 | M3 | Metadaten/Einstellungen wiederherstellen, Tags/Favoriten/Suche, Raster/Liste, virtualisierte Thumbnails, Medienviewer | Geplant | Ausstehend |
| GAL-03 | 44–47 | M3 | Original erhalten, Herkunft/Versionsgruppen/Vorher-Nachher, bestätigter Papierkorb/Restore/Endlöschung | Geplant | Ausstehend; Original löschen darf andere Versionen nicht löschen |
| PRJ-01 | 48–51 | M3 | `.localstudio`-Container inkl. Medien, ohne Gewichte, exakte Referenzen; manuell speichern; projektlos arbeiten | Geplant | Ausstehend; auf zweitem PC ohne Modelle öffnen und Installation ablehnen |
| PRJ-02 | 50, 52–54, 107–108 | M3 | Undo-bezogene Containerbereinigung, Sitzungsrestore, Crash-Recovery, letzte 3 Recovery-Punkte, 7-Tage-Temporärregeln, ein Exitdialog | Geplant | Ausstehend; App während Arbeit hart beenden |
| ADULT-01 | 55–58 | M1/M2/M3/M5/M6 | Standard aus, gehashte PIN/Passwortsperre, Neustartsperre, modellbasierte Blur-/Metadatensperre, keine neue Analyse/Indextreffer gesperrter Medien | Geplant | Ausstehend; laufende Jobs bei Sperren erhalten |
| IMG-01 | 21, 59 | M2/M4 | Reale lokale T2I/I2I/Referenzbild-Ausgabe, echte Capability-Parameter, Seed, Auflösung, Varianten, LoRA/ControlNet/VAE | Geplant | Ausstehend; echtes Modell und Ergebnisdatei erforderlich |
| IMG-02 | 60–66 | M4 | Ebenen/Blend Modes, Transformation, Auswahl/KI-Auswahl/Maskenkorrektur, Pinsel/Korrektur, Text/Vektor, Navigation/Undo | 0.19: Crop/90°/Spiegeln/Resize, Ansicht, Undo/Redo und Entwürfe; übriger Umfang offen | Pixeltests und nativer Editor-/Recoverylauf bestanden |
| IMG-03 | 67–70 | M4 | PNG/JPEG/WebP/TIFF/Alpha, RAW-Entwicklung und Quellerhalt, ICC, 16/32 Bit, HDR/SDR-Tone-Mapping | 0.19: statische 8-Bit-PNG/JPEG/BMP, PNG-Alpha/RGB-ICC-Erhalt; weitere Formate/RAW/HDR offen | Alpha/ICC-Bytes/EXIF-Orientierung geprüft; höhere Bittiefe/Animation ausdrücklich abgewiesen; Farbmetrik offen |
| IMG-04 | 71–73 | M4 | Echte Denoise/Restore/Colorize/Upscale/Cutout/Erase/Extend-Modelle; Batch je Datei, Retry, Ziel/Dateinamenvorschau/Kollisionen | Geplant | Ausstehend |
| IMG-05 | 74–78 | M4 | Formatoptionen/Presets, EXIF/GPS/Profile/Gen-Metadaten, Resize, Wasserzeichen aus, mehrere Exportvarianten | 0.19: PNG/JPEG-Variantenexport, JPEG-Qualität, EXIF/GPS entfernt, Herkunft/Rezept lokal; übrige Optionen offen | Reale Dateien/Dimensionen/Originalhash/Herkunft nativ geprüft |
| AST-01 | 10, 28–31 | M5 | Lokales DE/EN-Chatmodell, definierte Toolaufrufe, zusammengehörige Aktionen, gesonderte Löschbestätigung, Präferenzen verwalten | Geplant | Ausstehend; explizite Modell-/Nutzerwahl und 18+-Sperre testen |
| ANA-01 | 32–33, 58 | M6 | Optionale lokale Bild-/Video-/Audioanalyse, Mehrmedienvergleich, bedarfsabhängiger Index, Änderungserkennung, Modi/geschützte Treffer | Geplant | Ausstehend |
| VID-01 | 79–80, 101 | M7 | Reale Videoerzeugung, zwei wechselbare Modelle gleicher Aufgabe, Animate und tatsächlich verarbeitete Motionparameter | Geplant | Ausstehend; beide Ausgaben und A/B/A-Nachweis |
| VID-02 | 81–84 | M8 | Mehrspur, Schnitt/Trim/Übergänge, Keyframes/Effekte, Proxy-Schalter; Export nutzt Original | Geplant | Ausstehend |
| VID-03 | 85–90 | M8/M9 | Lokale Untertitel/SRT/Diarization, Burn-in, Szenengrenzen, Stille-Schnittliste, Reframe und Tracking | Geplant | Ausstehend |
| VID-04 | 91–95 | M9 | Video-Inpainting/Matting/Interpolation/Restore/Stiltransfer, zeitliche Konsistenz und geeignete Alpha-Ausgabe | Geplant | Ausstehend |
| VID-05 | 96–98 | M8/M9/M10 | Mehrspur-Audio/DSP/Stems, unterstützte Container/Codecs/Hardware-Encoding, Lipsync/Gesichtsauswahl/Tracking/Versatz | Geplant | Ausstehend |
| AUD-01 | 99–100 | M10/M9/M4 | Reale wechselbare Musikmodelle, Waveform/Mehrspur/Schnitt/DSP, Stems, Image/Video/Music-Extend erzeugt neue Inhalte | Geplant | Ausstehend |
| WF-01 | 102–105 | M11 | Ein Graph für Schritt-/Node-Ansicht, Modell-/Parameterwahl, `.lsworkflow`, Referenzen ohne Gewichte, fehlende Abhängigkeiten | Geplant | Ausstehend; importierter Code/Shellbefehl muss abgewiesen werden |
| WF-02 | 103, 106 | M11/M0 | Abschaltbare, nicht wiederholt störende Vorschläge; nützliche Startseite mit realem Status | Startbasis implementiert; Vorschläge geplant | Native UI ohne Laufzeitfehler; Vorschläge ausstehend |
| SEC-01 | 3, 109–111 | Alle | Keine Uploads/Telemetrie standardmäßig; untrusted Cards/Archive/Projekte/Workflows, Pfadtraversal/Überschreiben, kein remote code/eval/Shell | Core-Grenzen implementiert; weitere Eingänge geplant | Settingsvalidierung, fehlende Datei und Sessionlock geprüft; begrenzte Core-Prüfung dokumentiert, npm audit 0, vollständiger Rust-Abhängigkeitsaudit offen; Modell-/Archiv-/Workfloweingänge ausstehend |
| SYS-01 | 2, 48 | M12 | Installer/portable, Dateizuordnung, kryptografisch geprüfte GitHub-Updates, portable ohne Selbstupdate | Release-EXE/NSIS gebaut; portable Marker implementiert; weitere Teile geplant | Release-Core mit portable Marker und ZIP-Inhalt/CRC/EXE-Identität geprüft; Installieren/Deinstallieren, Dateizuordnung und signierte Updates ausstehend |
| SYS-02 | 115–117 | M12/je Feature | Offline nach vollständiger Runtimeinstallation, große Bibliotheken/Galerien, flüssige UI, Accessibility, progressive Optionen | Geplant | Ausstehend |
| DOC-02 | 118–123 | Alle | SPEC/Plan/Status/Kompatibilität/Tests pflegen; aktuelle Originalquellen, reale Tests, kein Scopeverlust oder erfundene Fertigmeldung | Dokumente vorhanden | Fortlaufend; Core-Nachweise unten dokumentiert |

## Prüfprotokoll für Core 0.1.1

| Prüfung | Implementierung / Ziel | Ergebnis und Nachweis |
| --- | --- | --- |
| Frontend-Build | Produktionsoberfläche | Bestanden: `npm run build` |
| Frontendtests | Bestehende Verhaltenstests | Bestanden: `npm test`, 8/8 |
| Rusttests | Core und zwei neue Joblisten-Regressionen | Bestanden: 12/12 über `scripts/desktop.ps1 test` / Cargo |
| Aktive Jobs trotz großer Historie | Alle aktiven Jobs plus höchstens 250 abgeschlossene Jobs; stabile gemeinsame Sortierung | Bestanden: zwei neue Rusttests, darunter 301 aktive und 300 abgeschlossene Jobs, eindeutige IDs und Abbruch aller sichtbaren aktiven Jobs |
| Speichern bei gleichzeitigem Zoom | Speicher-/Bearbeitungssperre und serialisierte Schreibvorgänge | Bestanden im nativen 0.1.1-Release; [alter 0.1.0-Release reproduziert den Fehler](.artifacts/native-1789605675623/report.json) mit verzögertem echtem IPC, ohne simulierte Backenddaten |
| Schließen während Speicherung | Speicherung und Pfadaktualisierung vor Exit abwarten | Bestanden nativ: tatsächliche Schreiboperation und Pfadaktualisierung verzögert, danach sauberer Neustart mit gespeicherten Werten |
| Native Windows-Release-App | Paketierte 0.1.1-EXE in isolierter portabler Kopie | Bestanden: [15/15 Prüfungen](.artifacts/native-1789605849765/report.json), einschließlich Hash, Abbruch, Persistenz, Crash-Recovery und ohne unbehandelte Frontendfehler |
| Native visuelle Prüfung | Neue Beschriftung „Calculate checksum“ | Bestanden im betrachteten Screenshot 04; lesbar ohne Überlappung; vollständige UI-/Accessibility-Abnahme offen |
| Release-/NSIS-Build | EXE und Setup 0.1.1 | Bestanden; Installation/Deinstallation weiterhin ausstehend |
| Portable ZIP | Drei Programmdateien, CRC, EXE-Identität, Anleitung | Bestanden: getestete EXE bytegleich, UTF-8-Anleitung für 0.1.1, ZIP 3.784.957 Bytes |
| Paketprüfsummen | ZIP und Setup 0.1.1 | Bestanden: [SHA256SUMS-0.1.1.txt](releases/SHA256SUMS-0.1.1.txt) entspricht beiden Paketen; Setup 2.864.161 Bytes |
| Begrenzte Sicherheitsprüfung | Vorhandener M0-Hash-Core | Kein hoher/kritischer Sicherheitsfehler im geprüften Umfang bestätigt; [Umfang und Grenzen](docs/SECURITY_REVIEW.md) |
| JavaScript-Abhängigkeiten | Bekannte Advisories | `npm audit` am 17. September 2026: 0 bekannte Schwachstellen |
| Rust-Abhängigkeiten | Vollständiger Dependency-Audit | Ausstehend; Rusttests sind kein Sicherheitsnachweis für alle Abhängigkeiten |
| Hugging-Face-Login / Modelle / KI | M1 und folgende Meilensteine | Nicht implementiert und nicht getestet |

Ein vorausgehender Timeout aufgrund des Testharness wurde nicht als Produktfehler gewertet. Die Core-0.1.0-Nachweise unten bleiben als historische Basis erhalten; die aktuellen Ergebnisse stehen oben.

## Historisches Prüfprotokoll für Core 0.1.0

| Prüfung | Ergebnis | Nachweis |
| --- | --- | --- |
| SPEC entspricht Originalprompt | Bestanden | Beide Dateien SHA-256 `2e3232ef5a607123326d3732679e28a5758106a5d8db61a7420b2e47b71d4bdd` |
| Frontend-Build | Bestanden | `npm run build`: Produktions-Frontend erfolgreich gebaut |
| Verhaltenstests Frontend | Bestanden | `npm test`: 8/8 Tests |
| Rust-Tests | Bestanden | `cargo test --manifest-path src-tauri/Cargo.toml`: 10/10 Tests, inkl. Sessionlock und fehlender-Datenstamm-Reparatur |
| Native Windows-App | Bestanden | [Debug-E2E](.artifacts/native-1789604766537/report.json): 11/11; [Release-E2E](.artifacts/native-1789604938456/report.json): 13/13; echte UI, keine unbehandelten Laufzeitfehler |
| Hash/Persistenz/Abbruch/Recovery | Bestanden | Beide nativen Berichte: echter Hash, fehlende Datei, Queue-/laufender Abbruch, Neustart, Crash-Recovery ohne falsches Resume; Release zusätzlich Zoom/Reset und Stammwechsel |
| Native visuelle Prüfung | Bestanden im geprüften Umfang | Setup- und Settings-Screenshots visuell geprüft; kein Überlauf in diesen Ansichten |
| Release- und NSIS-Build | Bestanden | Tauri erzeugt Release-EXE und NSIS-Setup; Installer nicht installiert/deinstalliert |
| Portable Core-Lauf | Bestanden | Tatsächliche Release-EXE in isoliertem Ordner mit portable Marker; 13/13 native E2E-Prüfungen |
| Portable ZIP | Bestanden | Drei erwartete Dateien; CRC sauber; eingebettete EXE bytegleich mit getesteter Release-EXE; UTF-8-Anleitung und SHA256SUMS geprüft |
| Installer-Installation/Deinstallation | Ausstehend | Setup erfolgreich gebaut, aber nicht installiert oder deinstalliert |

Prüfplattform: Windows 11 Pro, AMD Ryzen 9 9950X3D (32 logische Kerne), NVIDIA GeForce RTX 4080 mit gemeldeten 17171480576 VRAM-Bytes, Treiber 616.56. AMD- und virtuelle Adapter wurden erkannt; deren VRAM blieb unbekannt. Das bestätigt Hardwareerkennung, keine KI-Backend-Kompatibilität.

Technische Tests ersetzen die vollständige Windows-Abnahme nicht. Fehlende Voraussetzungen als konkretes Hindernis dokumentieren; nicht als bestandenen Test behandeln.

## Historischer Nachweis 0.2.0

[Release-E2E](.artifacts/native-1789607116990/report.json): 21/21 native Checks, 21 Rusttests und 8 Frontendtests bestanden. Der Test verwendet eine Kopie von `releases/Local Studio Hub 0.2.0/Local Studio.exe`, eigenes Profil und echte öffentliche API-Aufrufe. Testkonten wurden nicht simuliert. Der Windows-Secret-Store-Test nutzt ausschließlich einen eigenen synthetischen Credential-Eintrag, der danach gelöscht wird. ZIP-Inhalt/CRC/EXE-Identität und Paketprüfsummen geprüft; Setup nur gebaut, nicht installiert.

Im damaligen Build 0.2.0 war der OAuth-Browserlogin mangels Registrierung deaktiviert; diese Grenze ist in 0.2.1 behoben. Positive Kontoanmeldung und Refresh sind nicht Ende-zu-Ende geprüft; siehe [genaue Grenzen](docs/HUGGING_FACE.md). Frühere 0.1.x-Abschnitte sind historische Nachweise.

## Aktueller Nachweis 0.2.1

[Release-E2E](.artifacts/native-1789607515635/report.json): **22/22 native Checks**, **21 Rusttests**, **8 Frontendtests** bestanden. Geprüft wurde die paketierte EXE aus `releases/Local Studio Hub 0.2.1/Local Studio.exe`. Neu: aktiver OAuth-Anmeldebutton, erfolgreicher Windows-Browseraufruf, realer neuer Loopback-Port der isolierten App, HTTP 400 bei falschem State, weiter ausstehender Login, anschließend Abbruch und geschlossener Port ohne angemeldetes Konto. Die übrigen Core-/HF-Prüfungen bestehen weiterhin.

[Anonymer Provider-Check](.artifacts/oauth-provider-0.2.1.json): offizieller Autorisierungsendpunkt antwortet mit HTTP 302 zur Hugging-Face-Loginseite, deren Antwort HTTP 200 ist. Kein Konto, keine Cookies und kein Tokenaustausch verwendet. Die einmalige vorherige Registrierung ist durch ausdrückliche Nutzerfreigabe autorisiert; Antwort siehe [öffentliche Client-Metadaten](docs/huggingface-oauth-client.json).

ZIP-Inhalt/CRC, Anleitung, EXE-Identität und Prüfsummen geprüft. Vollständige echte Kontoanmeldung/Refresh, Installer-Lebenszyklus und Rust-Abhängigkeitsaudit bleiben offen. Der Browser-Automationsdienst war technisch nicht erreichbar; kein visueller Nachweis der externen Loginseite.

## 2026-09-19 – Downloadübersicht (gezielte Prüfung)
- `npm.cmd run build`: bestanden (TypeScript + Frontend; bestehende Bundlegrößenwarnung). Kein Desktop-/Installer-Build.
- `npm.cmd test -- src/download-overview.test.ts`: 2 Tests bestanden, Restzeit ohne Messwert sowie DE/EN-Minuten-/Stundenrundung.
- `node scripts/check-download-overview.mjs`: bestanden, isolierter Headless Edge mit echten React-/WindowFrame-Komponenten und simulierten IPC-Antworten. Mehrere Downloads, aktive Filterung, Fortschritt/Restzeit, Prüfung, Abschlussentfernung, Stoppen des Pollings, Escape/Fokusrückgabe, Außenklick, Symbol-Toggle, Navigation, Leer-/Fehlerzustand und 150%-Zoom; App-Update inkl. initial unbekannter Geschwindigkeit, Byte-Differenzmessung und Abschluss.
- Nach erstem Testlauf Fokus-Rückgabe nach Escape korrigiert; abschließender Browserlauf bestanden. Bericht: `.artifacts/download-overview-browser.json`.
- Keine echten Netzwerk-Downloads, Rust-, Inferenz- oder Installertests wiederholt; Backend und Downloadtransport unverändert. Native Desktop-Abnahme dieser neuen Übersicht steht noch aus.

## 2026-09-26 – Navigation (gezielte Prüfung)

- `npm.cmd run build`: bestanden; TypeScript und Vite-Produktionsbuild erfolgreich. Die bereits bekannte Warnung zur Größe des Hauptbundles bleibt bestehen.
- `npm.cmd test -- --run`: 14 Testdateien und 54 Frontendtests bestanden.
- `git diff --check`: bestanden.
- Geprüft wurden Frontend-Kompilierung und bestehende direkte Frontend-Abhängigkeiten. Rust-, Inferenz-, Netzwerk-, Installer- und Updateprüfungen wurden nicht wiederholt, da diese Bereiche unverändert sind.
- Eine native visuelle Abnahme der neuen Navigation bei verschiedenen Fensterbreiten steht noch aus.

## 2026-09-26 – ComfyUI-Download und Installationssuche (gezielte Prüfung)

- `npm.cmd run build`: bestanden; TypeScript und Vite-Produktionsbuild einschließlich Einrichtungsdialog und Downloadübersicht erfolgreich.
- `scripts/desktop.ps1 check`: bestanden; Rust-/Tauri-Kompilierung einschließlich neuem typisiertem IPC `comfy_detect` und geändertem `comfy_download` erfolgreich.
- `cargo test --manifest-path src-tauri/Cargo.toml comfy::tests`: 2/2 neue Tests bestanden. Geprüft wurden die feste Paket-Allowlist und das Abweisen absoluter bzw. aus dem Installationsordner ausbrechender Archivpfade.
- Die offizielle GitHub-Release-API wurde am 26. September 2026 gegen Release `v0.37.0` geprüft. Alle vier erwarteten Windows-Pakete waren mit plausibler Größe und SHA-256-Digest vorhanden.
- `git diff --check`: bestanden. Ein echter Mehrgigabyte-Download, Entpacken mit Windows `tar.exe`, Start der frisch installierten Engine und Bildinferenz bleiben als native End-to-End-Prüfung offen. Unveränderte Galerie-, Projekt-, Assistent-, Update- und Installer-Suiten wurden nicht wiederholt.
- Release 0.33.0: optimierte Windows-EXE und Inno-Installer erfolgreich gebaut. Das portable ZIP enthält 80 erlaubte Dateien; alle 77 Runtime-Dateien stimmen mit ihren Manifesten überein. EXE SHA-256 `41f7a2852104affd980a485195bc97bcf7c0b61f9a83b810ea9eb5e5416684da`, ZIP `300d28d9dda2e820bdaa5300127b461f89f478a116b1c27e9beb6d50840c4664`, Installer `634698d95674ff3c40c31452bbcee8c9cffc4090b65ff0077b92a6541d5507a1`. Update-Manifest und Signatur stimmen mit dem eingebetteten öffentlichen Schlüssel überein.

## 2026-09-27 – Modellnavigation und Civitai (gezielte Prüfung)

- `npm.cmd test -- --run src/civitai-api.test.ts src/hub-filters.test.ts`: 5/5 Frontendtests bestanden. Geprüft wurden direkte Civitai-Dateizulassung und die unveränderten Hugging-Face-Filterabhängigkeiten.
- `npm.cmd run build`: TypeScript und Vite-Produktionsbuild bestanden; die bekannte Warnung zur Größe des Hauptbundles bleibt bestehen.
- `cargo test --manifest-path src-tauri/Cargo.toml civitai::tests`: 7/7 bestanden (185 andere Rusttests gefiltert). Neu geprüft: echte Civitai-/Auth-Subdomains werden akzeptiert, HTTP, Userinfo und Lookalike-Domains abgewiesen.
- [Nativer Civitai-Debuglauf](.artifacts/native-1790464822727/report.json) und [optimierter 0.36.18-Releaselauf](.artifacts/native-1790465083074/report.json): jeweils 5/5 bestanden. Die echte Windows-App zeigte die dreiteilige Modellquellen-Leiste, öffnete die reale Anmeldung unter `auth.civitai.com` im isolierten Child-WebView, führte eine reale öffentliche Civitai-Suche samt Detail-IPC aus und zeigte Treffer ohne unbehandelte Frontendfehler.
- Der erste native Lauf fand `browser_bounds`, weil die Browserfläche teilweise unterhalb des Fensters lag. Nach sichtbarer Rechteckbegrenzung und Scroll-Aus-/Einblendung bestand der Wiederholungslauf. Eine echte Kontoanmeldung mit persönlichen Zugangsdaten, ein privater Download sowie unveränderte Inferenz-, Galerie-, Projekt-, Update- und Installerabläufe wurden nicht wiederholt.
- Releasepakete 0.36.18: 80 Dateien im Portable-ZIP, davon 77 gegen die vier Runtime-Manifeste geprüft. EXE SHA-256 `f5f2a4fce05461ab650863a1f83f207b113e6fd32387efc0658a45b6533cbb32`, ZIP `9c2a348bfd52f1f306fa4b0e9585921b3a5698b22c2cc425a4aebb88432cf9a4`, Installer `96cd8666ca40ce697a5f456761e8f9827f3acb25ec0a7559d64d62e990aeea93`. `verify-release.mjs` bestätigte Versionen, URLs, Größen, SHA-256 und die Signatur gegen den eingebetteten öffentlichen Schlüssel. Installation/Deinstallation wurde für diese unveränderte Installerlogik nicht erneut ausgeführt.
- GitHub-Release `v0.36.18` veröffentlicht. `verify-published-release.mjs` lud Installer und Portable-ZIP vollständig öffentlich zurück und bestätigte beide Hashes sowie Größen, alle fünf Asset-Digests, Latest-Release-Status und die Ed25519-Signatur. Bericht: `.artifacts/github-release-verification-0.36.18.json`.

## 2026-09-27 – Rule34-Tagimport (gezielte Prüfung)

- `npm.cmd run build`: TypeScript und Vite-Produktionsbuild bestanden; die bekannte Warnung zur Größe des Hauptbundles bleibt bestehen.
- `npm.cmd test -- --run src/TagImporter.test.ts`: 2/2 Tag-Parser-Tests bestanden.
- `cargo test --manifest-path src-tauri/Cargo.toml civitai::tests`: 9/9 bestanden (185 andere Rusttests gefiltert). Geprüft wurden zusätzlich die strikte Rule34-URL-Zulassung, Lookalike-/HTTP-Abweisung, Gruppierung, Deduplizierung und leere Antworten.
- [Nativer Rule34-Debuglauf](.artifacts/native-1790465752236/report.json) und [optimierter 0.36.19-Releaselauf](.artifacts/native-1790466003479/report.json): Die echte Windows-App öffnete jeweils einen realen Rule34-Post im isolierten Child-WebView, erkannte dessen Post-ID und übernahm 43 Einträge über den typisierten IPC-Befehl. Keine unbehandelten Frontendfehler. Der erste Start innerhalb der Dateisandbox wurde von Windows mit `Zugriff verweigert` beendet; die autorisierten nativen Läufe bestanden.
- Releasepakete 0.36.19: 80 Dateien im Portable-ZIP, davon 77 gegen die vier Runtime-Manifeste geprüft. EXE SHA-256 `faacd4ba7115b54cfde9e5619d11d5e4a937928cbfda1d2114efb95b6e5672ff`, ZIP `804e14babb36649b7b7fea7788cd6ed0323c6d65c167bbf26bf90a3e88d7a7d5`, Installer `0cb45a3a65f691a29c551d5d32dd74903b76e94e1fe1967bfe074d9d3d9e91d0`. `verify-release.mjs` bestätigte Versionen, URLs, Größen, SHA-256 und die Signatur gegen den eingebetteten öffentlichen Schlüssel. Installation/Deinstallation wurde für die unveränderte Installerlogik nicht erneut ausgeführt.
- GitHub-Release `v0.36.19` veröffentlicht. `verify-published-release.mjs` lud Installer und Portable-ZIP vollständig öffentlich zurück und bestätigte beide Hashes sowie Größen, alle fünf Asset-Digests, Latest-Release-Status und die Ed25519-Signatur. Bericht: `.artifacts/github-release-verification-0.36.19.json`.

## 2026-09-27 – Galerie-Speicherziel (gezielte Prüfung)

- `npm.cmd test -- --run src/image-api.test.ts`: 2/2 bestanden. Geprüft wurden der einmalige Rückfall vom nicht mehr vorhandenen Unterordner auf die Galerie-Wurzel sowie das unveränderte Durchreichen von Speicherfehlern und Fehlern beim Speichern direkt in die Wurzel.
- `npm.cmd run build`: TypeScript und Vite-Produktionsbuild bestanden; die bekannte Warnung zur Größe des Hauptbundles bleibt bestehen.
- Die lokalen Nutzerdaten wurden ausschließlich gelesen. Vier aktuelle vollständige temporäre PNG-Aufträge ohne `savedPath` bestätigten den gemeldeten Zustand; die Dateien und die vorhandene Galerie wurden nicht verändert.
- Rust-Backend, Inferenz, Projekte, Galerie-Dateioperationen, Updates und Installation sind unverändert und wurden gemäß dem gezielten Prüfumfang nicht erneut vollständig ausgeführt.
- Releasepakete 0.36.20: 80 Dateien im Portable-ZIP, davon 77 gegen die vier Runtime-Manifeste geprüft. EXE SHA-256 `43dd1adbca86014c6245a0fae2fc938f7eaf86fd2681555ee0d299b61da664fc`, ZIP `0d389074bfe039e1c176dce1b844e2d744f36bd1d77ade7c88729f678f00d1fe`, Installer `c1acbffb15489b92183cc66c7f6e7c33aee4834b86b674bd7253d951983a0e67`. Versionen, URLs, Größen, Hashes, Runtime-Manifeste und Ed25519-Signatur wurden lokal geprüft. Der unveränderte Installer-Lebenszyklus wurde nicht erneut ausgeführt.
- GitHub-Release `v0.36.20` veröffentlicht. Der vollständige öffentliche Rückdownload bestätigte Installer und Portable-ZIP, beide Größen und SHA-256-Werte, alle fünf Asset-Digests, Latest-Release-Status und die Ed25519-Signatur. Bericht: `.artifacts/github-release-verification-0.36.20.json`.

## 2026-09-27 – Direkte Galerieablage (gezielte Prüfung)

- `cargo test --manifest-path src-tauri/Cargo.toml image_engine::workspace::tests`: 11/11 bestanden. Der angepasste Speichertest prüft, dass die erzeugte PNG direkt im gewählten Galerieordner liegt, einen eindeutigen Local-Studio-Dateinamen trägt und dort kein Unterordner entsteht.
- Frontend, Inferenz, Downloads, Projekte, Update- und Installerabläufe wurden nicht wiederholt, weil sich ausschließlich der lokale Rust-Dateizielpfad beim manuellen Speichern änderte.

## 2026-09-27 – Menüleiste und native Browserflächen (gezielte Prüfung)

- `npm.cmd test -- --run src/native-surface.test.ts src/image-api.test.ts`: 5/5 bestanden. Neu geprüft wurden das Abschneiden einer nach oben gescrollten Fläche bei exakt 36 Pixeln, vollständiges Ausblenden außerhalb des Inhalts und Begrenzung aller vier Kanten.
- `npm.cmd run build`: TypeScript und Vite-Produktionsbuild bestanden; die bekannte Warnung zur Größe des Hauptbundles bleibt bestehen.
- `cargo test --manifest-path src-tauri/Cargo.toml browser_bounds`: 2/2 bestanden. Sowohl Hugging-Face- als auch Civitai-Browsercontroller weisen native Positionen in der Titelleiste ab.
- Die übrigen gezielten Browser-Tests bestanden: 5/5 Hugging-Face- und 9/9 bestehende Civitai-/Tag-Tests; die neue Civitai-Grenzprüfung lief zusätzlich im gemeinsamen `browser_bounds`-Filter. HTTP, Lookalike-Domains, unsichere Post-URLs und privilegierte Website-IPC bleiben gesperrt.
- [Nativer Civitai-Lauf](.artifacts/native-1790470155367/report.json): 5/5 bestanden; echte öffentliche Civitai-Suche, integrierte Kontoseite, Modellnavigation und keine unbehandelten Frontendfehler.
- [Abschließender nativer Menülauf](.artifacts/native-1790470282683/report.json): 6/6 bestanden. Datei-, Bearbeiten-, Ansicht- und Hilfe-Menüs bedienten echte Projekt-, Zoom-, Update- und Editorabläufe auf Deutsch und Englisch. Zwei vorherige Läufe erreichten bereits das Dateimenü, stoppten aber an der veralteten Testannahme `Cancel` statt `Close` im Update-Center; die Produktausführung war dabei nicht fehlgeschlagen.
- [Optimierter 0.36.21-Menülauf](.artifacts/native-1790470512163/report.json): ebenfalls 6/6 bestanden; dieselben nativen Datei-, Bearbeiten-, Ansicht-, Hilfe-, Projekt-, Update- und Editorpfade liefen in der Release-EXE ohne unbehandelte Frontendfehler.
- Unveränderte Inferenz, Galerie-Dateioperationen, Downloads und Installer-Lebenszyklus wurden nicht erneut vollständig ausgeführt.
- Releasepakete 0.36.21: 80 Dateien im Portable-ZIP, davon 77 gegen die vier Runtime-Manifeste geprüft. EXE SHA-256 `5687af15e74bc5b2fadb7c6098326eec77889d2577079f7833feb0a13520356d`, ZIP `d013563a62aae9eb69105a6cc439007a17194d61021861ea96e3f71a53488e12`, Installer `65c9980ca97328a6be2bc0a53241e21f08649313834e0b9e8cef7b40bfbcaaef`. Versionen, URLs, Größen, Hashes, Runtime-Manifeste und Ed25519-Signatur wurden lokal geprüft.
- GitHub-Release `v0.36.21` veröffentlicht. Der vollständige öffentliche Rückdownload bestätigte Installer und Portable-ZIP, beide Größen und SHA-256-Werte, alle fünf Asset-Digests, Latest-Release-Status und die Ed25519-Signatur. Bericht: `.artifacts/github-release-verification-0.36.21.json`.
- Unveränderte Inferenz-, Projekt-, Galerie-, Update- und Installationsabläufe wurden gemäß dem gezielten Prüfumfang nicht erneut ausgeführt.

## 2026-09-27 – Studio-Galerie (gezielte Prüfung)

- `npm.cmd run build`: bestanden; TypeScript und Vite-Produktionsbuild prüfen die neue Studio-Galerie, Ordnererstellung und Thumbnail-Einbindung. Die bekannte Bundlegrößenwarnung bleibt unverändert.
- `npm.cmd test -- --run src/thumbnail-queue.test.ts`: 1/1 bestanden. Die vorhandene lokale Warteschlange für sichtbare Vorschaubilder bleibt funktionsfähig.
- Keine Inferenz-, Rust-, Galerie-Dateioperations-, Update- oder Installerprüfungen wiederholt: Der bestehende, typisierte Ordner-IPC blieb unverändert; geändert wurden ausschließlich Studio-React-Ansicht und CSS.

## 2026-09-27 – Dynamisches Windows-App-Icon (gezielte Prüfung)

- `npm.cmd run build`: bestanden; die Akzentwahl und der IPC-Aufruf kompilieren im Produktions-Frontend.
- `cargo test --manifest-path src-tauri/Cargo.toml desktop_features::tests`: 1/1 bestanden. Geprüft wurde die enge Annahme ausschließlich decodierbarer 64×64-PNG-Daten für das native Icon.
- Eine visuelle Taskleistenabnahme benötigt einen Neustart einer neu gebauten Windows-EXE; Installer, Inferenz und übrige Oberflächen wurden nicht erneut geprüft.

## 2026-09-27 – Popup-Position unter der Menüleiste (gezielte Prüfung)

- `npm.cmd run build`: bestanden.
- `node scripts/check-download-overview.mjs`: bestanden. Der echte React-/WindowFrame-Dialogpfad prüft weiterhin aktive Downloads, Fortschritt, Escape, Außenklick, Fokusrückgabe und 150%-Skalierung.
- Die Benachrichtigungsansicht nutzt dieselbe geänderte Positionsregel; keine Netzwerk-, Inferenz-, Installer- oder vollständige native Desktopprüfung wiederholt.

## 2026-09-27 – Einheitlicher App-Akzent (gezielte Prüfung)

- `npm.cmd run build`: bestanden.
- `npm.cmd test -- --run src/window-icon.test.ts`: 1/1 bestanden; Kontrastfarbe des gemeinsamen Logos bleibt für helle und dunkle Akzentfarben lesbar.
- Keine native Sichtprüfung oder Installer-Prüfung wiederholt. Die sichtbare Windows-Taskleistenaktualisierung erfordert weiterhin einen neu gestarteten Prozess.

## 2026-09-27 – Studio-Kategorien fuer Video und Programmieren (gezielte Pruefung)

- `npm.cmd run build`: bestanden; TypeScript und Vite-Produktionsbuild pruefen die entfernte Chat-Navigation sowie die beiden neuen Studio-Tabs.
- Keine Inferenz-, ComfyUI-, Rust-, Installer- oder vollstaendige native UI-Pruefung wiederholt: Geaendert wurden nur React-Navigation, WIP-Inhalt und dessen CSS.

## 2026-09-27 – Release 0.36.26 (gezielte Pruefung)

- `scripts/native-25.mjs release36`: 3/3 bestanden mit der neuen Release-EXE; Skalierung bei 75 % und 125 %, Canvas, Akzent/Icon und LoRA-Auswahl liefen ohne Frontendfehler.
- `scripts/verify-package-bytes.ps1`: bestanden; portable Archiv und Installer enthalten dieselben EXE-Bytes sowie 80 erwartete Dateien und die vier Runtime-Saetze.
- `scripts/verify-release.mjs`: bestanden; Installer und Portable stimmen in Groesse und SHA-256 mit dem lokal signierten Update-Manifest fuer 0.36.26 ueberein.
- Nicht erneut ausgefuehrt: Inferenz, ComfyUI, Modell-Downloads, Galerie-Dateioperationen und eine vollstaendige Installer-Installation. Diese Pfade waren von Navigation, WIP-Inhalt, Versionierung und Paket-Anleitung nicht betroffen.
- `scripts/verify-published-release.mjs`: bestanden. Installer und Portable-ZIP wurden vollstaendig von GitHub zurueckgeladen; alle fuenf Asset-Digests, Release-Status und die Ed25519-Signatur stimmen mit den lokalen Release-Dateien ueberein. Bericht: `.artifacts/github-release-verification-0.36.26.json`.

## 2026-09-27 – Zusätzliche ComfyUI-LoRA-Ordner und Galerie-Rückfall (gezielte Prüfung)

- `cargo test --manifest-path src-tauri/Cargo.toml extra_model_paths_register_safe_external_lora_folders`: 1/1 bestanden. Der Test registriert einen frei benannten externen LoRA-Ordner, prüft den YAML-Eintrag für ComfyUI und die idempotente Wiederholung.
- `npm.cmd test -- --run src/image-api.test.ts`: 2/2 bestanden. Der einmalige sichere Rückfall eines nicht mehr vorhandenen Galerie-Unterordners auf die Hauptgalerie bleibt abgedeckt.
- `npm.cmd run build`: bestanden. Der Produktions-Frontendbuild kompiliert die sofortige Rücksetzung der Studio-Galerie sowie die erweiterten Fehlermeldungen. Die bekannte Bundlegrößenwarnung bleibt bestehen.
- Kein echter ComfyUI-Neustart oder Inferenzlauf wurde ausgeführt; die Prüfung belegt die sichere Registrierung und den IPC-nahen Frontendpfad, nicht die Modellausführung mit einer konkreten LoRA. Installer, Update und übrige Galerie-Dateioperationen blieben unverändert.

## 2026-09-27 – Release 0.36.27 (Paketprüfung)

- Produktionsbuild, Installer und Portable-ZIP erstellt. `verify-release.mjs` und `verify-package-bytes.ps1` bestätigen Version, Signatur, exakte Paketgrößen und SHA-256; das Portable-ZIP enthält 80 erwartete Dateien.
- SHA-256: EXE `7aa4c135edaf6133f1cfbba5cf606d55eec0288efae34d830aff9283d226238d`, ZIP `c9c370d6794f67fb229f47005b5c46641a7f1c07bb1fd8ccfa3acfbde57d3067`, Installer `75138bee98b0ef03103996190635a55e2dd3968ba17b785c6aa3bf17891acd5d`.
# GIF-Studio 0.36.32 — gezielte Prüfung (2026-09-30)

- Öffentlicher Release-Abgleich: Installer und portable ZIP vollständig heruntergeladen und SHA-256 geprüft; alle fünf GitHub-Assets sowie die Ed25519-Signatur des Update-Manifests stimmen (`.artifacts/github-release-verification-0.36.32.json`).
- `npm.cmd run build`: bestanden; die neue dreiteilige React-Oberfläche und der Tag-Import kompilieren.
- `scripts/desktop.ps1 check`: bestanden; Rust-IPC, Modellkatalog und Tauri-Berechtigungen kompilieren.
- Rusttest `wan_catalog_lists_only_video_diffusion_models`: bestanden; Wan-Safetensors/GGUF werden gelistet, andere Dateien ausgeschlossen.
- `gif_studio::tests`: 2/2 bestanden; darunter echte GIF-Erzeugung und Dekodierung aus zwei Bildern.
- Isolierter nativer Windows-Test `scripts/check-gif-studio32.mjs`: dreiteilige Arbeitsfläche, Galerie-Auswahl als Startbild und Frame, lokale Bildvorschau, echter GIF-Export, Tastatur-Anpassung der Seitenbreite und Screenshots bestanden (`.artifacts/gif-studio32-1790784410351`). Die native UI musste mit Desktop-Zugriff laufen, weil die Sandbox Tauri beim Fenster-Setup blockierte.
- Grenze: Ein GPU-Wan-Lauf mit lokalem ComfyUI wird hier nicht simuliert; die tatsächliche Inferenz bleibt von der Installation und der verfügbaren Hardware abhängig.
# Wan-GIF-VAE-Fix 0.36.33 — gezielte Prüfung (2026-09-30)

- Öffentlicher Release-Abgleich: Installer und portable ZIP vollständig heruntergeladen und per SHA-256 geprüft; alle fünf Assets und die Ed25519-Update-Signatur stimmen (`.artifacts/github-release-verification-0.36.33.json`).
- Betroffenes lokales ComfyUI-Protokoll gelesen: Sampling 20/20 abgeschlossen; Dekodierung scheiterte mit „expected ... 48 channels, but got 16“. Beide VAE-Dateien und der `Wan22ImageToVideoLatent`-Node sind in der laufenden lokalen Engine vorhanden.
- `scripts/desktop.ps1 check`: bestanden nach der versionsgebundenen VAE- und Latent-Node-Auswahl.
- Rusttest `wan_vae_family_matches_the_selected_model`: bestanden für das gemeldete unversionierte GGUF, Wan 2.2, beide VAE-Namen und die konkrete Kanalfehler-Erkennung.
- `npm.cmd run build`: bestanden; die neuen spezifischen Fehlermeldungen kompilieren.
- Isolierte native End-to-End-Aufträge gegen die installierte lokale ComfyUI-Engine: Wan 2.1 GGUF erzeugte mit 5 Frames und 1 Sampling-Schritt ein echtes 285483-Byte-GIF (`.artifacts/wan-vae33-1790787290792`); Wan 2.2 Safetensors erzeugte ebenso ein echtes 284183-Byte-GIF (`.artifacts/wan-vae33-1790787427425`). Beide Testbilder waren neutral und blieben in isolierten Local-Studio-Datenordnern. Ein einzelner Sampling-Schritt belegt die technische Ausführung, nicht die Bildqualität bei üblichen Einstellungen.

# GIF-Bestätigung, promptloses I2V und Rechtsklick-Löschen 0.36.34 — gezielte Prüfung (2026-09-30)

- Öffentlicher Release-Abgleich: Installer und portable ZIP vollständig von GitHub zurückgeladen; alle fünf Asset-Digests und die Ed25519-Signatur stimmen (`.artifacts/github-release-verification-0.36.34.json`).
- `npm.cmd run build`: bestanden; GIF-Arbeitsfläche, ungespeicherte Ergebnisliste, Beenden-Dialog und beide Galerie-Kontextmenüs kompilieren.
- Rusttest `gif_stays_temporary_until_saved_and_uses_unique_ids`: bestanden. Zwei Ergebnisse bleiben außerhalb der Galerie, erhalten verschiedene UUIDs, werden mit verschiedenen Namen gespeichert und danach aus dem temporären Bestand entfernt.
- Rusttests `wan_`: 3/3 bestanden. I2V/TI2V sowie das gemeldete unmarkierte Wan-GGUF bleiben zugelassen; eindeutig benannte T2V-Dateien werden nicht im Bild-zu-GIF-Katalog angeboten.
- Isolierter nativer Test `scripts/check-gif-studio32.mjs`: temporäres Ergebnis, ausdrückliches Speichern, UUID-Dateiname, Rechtsklickmenü, Verschieben in den Papierkorb und Tastatur-Skalierung bestanden (`.artifacts/gif-studio32-1790797090031`).
- Isolierter echter Wan-2.1-GGUF-Auftrag gegen die lokale ComfyUI-Engine erzeugte aus einem Startbild mit leerem Prompt, fünf Frames und einem Sampling-Schritt ein 694197-Byte-GIF (`.artifacts/wan-vae33-1790797118289`). Das belegt den technischen promptlosen I2V-Pfad, nicht die Ausgabequalität mit normalen Einstellungen.
- Keine vollständige Regression der unveränderten Bild-, Video-, Download-, Update- oder Installer-Installationspfade wiederholt.

# Vulkan-Bild-zu-GIF 0.36.35 — gezielte Prüfung (2026-09-30)

- Öffentlicher Release-Abgleich: Installer und portable ZIP vollständig von GitHub zurückgeladen; alle fünf Asset-Digests und die Ed25519-Signatur stimmen (`.artifacts/github-release-verification-0.36.35.json`).
- `npm.cmd run build`: bestanden; Engine-Umschaltung, drei lokale Komponentenauswahlen, optionale Prompts und bestehender Ergebnisablauf kompilieren.
- `scripts/desktop.ps1 check`: bestanden; neuer typisierter IPC-Befehl, Main-Window-Berechtigung, Runtime-Aufruf und temporäre Frameverarbeitung kompilieren.
- Rusttest `native_video_inputs_and_frame_sequences_are_strictly_bounded`: bestanden. Eingabeformate und eine exakt vollständige, deterministisch benannte Framefolge werden geprüft; zusätzliche oder fehlende Frames werden abgewiesen.
- Reale gebündelte Runtime `stable-diffusion.cpp cc515a0`: Wan 2.2 TI2V, UMT5 und passende Wan-2.2-VAE wurden mit Startbild, leerem Prompt, Vulkan0, 512 × 288 Pixeln, fünf Frames und einem Sampling-Schritt ausgeführt. Die Diffusionsberechnung lief auf Vulkan, die VAE-Dekodierung auf CPU; fünf PNG-Frames wurden erfolgreich geschrieben (`.artifacts/vulkan-gif-probe22vaecpu`).
- Isolierter nativer UI-Test `scripts/check-gif-studio32.mjs`: Vulkan-Umschaltung und alle drei Komponentenauswahlen waren in der Release-EXE sichtbar; der bestehende temporäre GIF-, UUID-Speicher- und Rechtsklick-Papierkorbpfad blieb funktionsfähig (`.artifacts/gif-studio32-1790799073599`).
- Ein erster GPU-VAE-Versuch scheiterte nach erfolgreichem Sampling nachvollziehbar an der VRAM-Spitze. Daraus folgt die fest eingebaute CPU-VAE-Zuordnung. Ein normaler Qualitätslauf, ein echter AMD-Handheld-Lauf und die übrigen unveränderten Funktionsbereiche wurden nicht erneut geprüft.

# Video-Studio 0.37.0 — gezielte Prüfung (2026-10-04)

- Frontend TypeScript/Vite Release-Build bestanden. Rust: vier Video-Tests, vier Wan-Tests und ein Test der ComfyUI-Modellpfadkonfiguration bestanden. Geprüft: explizite Modi, Grenzen, Pfad/UUID-Schutz, SQLite-Unterbrechungserkennung, echte H.264-MP4-Kodierung/Dauer, portable eingebettete Metadaten nach Umbenennen, Abbruch, Headererkennung und Ausschluss von Komponenten.
- Echter nativer Windows-WebView und lokaler ComfyUI-Auftrag: Wan 2.1 T2V 1.3B und Wan 2.2 TI2V 5B erzeugen Prompt-Videos; Wan 2.2 erzeugt zusätzlich ein Video mit Referenzbild. Alle drei MP4s wurden bestätigt gespeichert und die eingebetteten Parameter wieder gelesen. Eigener laufender Auftrag erfolgreich abgebrochen. Evidenz: .artifacts/video-studio-1791138422206/report.json.
- Das unmarkierte nsfw_wan_14b_e15_q4_k.gguf ist anhand seines realen Headers T2V (16 Eingangskanäle), nicht I2V. Der neue Katalog meldet supportsImage=false/supportsPrompt=true. Die bisherige Annahme allein anhand des Dateinamens wird dadurch korrigiert.
- KI-Testumfang: 128×128 Pixel, fünf Frames, zwei Schritte, FPS 10; Nachweis technischer Funktion und Modellwechsel, keine normale Qualitätsabnahme. Die zwei T2V-Modelle erfüllen den ersten Modellwechselnachweis für M7; weitere Animate/Motion-Funktionen bleiben offen.
- Vulkan übernimmt den in 0.36.35 real geprüften nativen Wan-Framepfad; Abbruch-Unterstützung wurde ergänzt. Kein neuer vollständiger Vulkan-MP4-Inferenzlauf und kein AMD-Handheld-Lauf für diesen Build. Wan 2.1 I2V mit CLIP Vision wurde anhand der offiziellen Workflowgrundlage implementiert, aber nicht erneut auf GPU ausgeführt. Wan 2.2 High-/Low-Noise-14B wird ausdrücklich nicht angeboten.
- Neue SQLite-Persistenz und Erweiterung des Modellpfads wurden nach den GPU-Läufen mit den gezielten Rusttests geprüft; die Inferenz selbst wurde dafür nicht unnötig wiederholt. Unveränderte Bild-, Download-, Update-, Installer-Installations- und weitere KI-Suites wurden nicht erneut ausgeführt.
- Endgültige Release-EXE: isolierter nativer Video-Test bestanden, einschließlich echtem MP4-Decoding, expliziten Modi, Referenzabmessungen/Entfernen, FPS-Validierung, Galerie-Speichern und Projekt-/Timeline-Übergabe (.artifacts/video-studio-1791139376293/report.json). Isolierter GIF-Abhängigkeitstest bestanden: Bildabmessungen, Canvas, Top-Layer-Popovers, temporäres Ergebnis, Rechtsklick-Papierkorb und Tastatur-Panelbreite (.artifacts/gif-studio32-1791139389892). Keine Nutzerdateien verändert.
- Release-Paketprüfung bestanden: Installer identisch zum gebauten Installer, Portable-EXE identisch zur geprüften Release-EXE; 80 erlaubte ZIP-Dateien und alle Runtime-Hashes stimmen. Öffentliche GitHub-Downloads von Installer/ZIP vollständig zurückgeladen, fünf Asset-Digests und Update-Signatur geprüft (.artifacts/github-release-verification-0.37.0.json).

# Referenzbild-Drop und Laufzeitlimits — gezielte Prüfung (2026-10-04)

- TypeScript/Vite und cargo check bestanden. Zwei Ressourcen-/Abbruchtests und vier Video-Tests (einschließlich echter MP4-Kodierung und Abbruch) bestanden. Debug-Test-EXE kompiliert; keine neue Distribution erzeugt.
- Isolierter echter Windows-WebView: kontrolliertes Referenz-Drop-Ereignis übernimmt eine echte Bilddatei, stellt I2V und Abmessungen ein, verwirft ungeeignete Dateitypen und übernimmt im Bildstudio ein geprüftes 256×256-PNG. Weiterhin MP4-Wiedergabe, Speichern und Timeline-Übergabe bestanden (.artifacts/video-studio-1791143245434/report.json). Physisches Ziehen aus Explorer und native Hover-Hervorhebung wurden nicht automatisiert; der unveränderte Tauri-Drop-Hook wurde um Referenzrouting/Hervorhebung ergänzt.
- Kein erneuter GPU-Qualitätslauf und kein künstlich mehrstündiger Auftrag. Entfernung der Laufzeit-Abbruchzweige in ComfyUI/Vulkan/Warteschlange/MP4 statisch abgeglichen; manuelles Abbrechen bleibt über die bestehenden Tokens und Prozessgruppen erhalten. Unverwandte Suites nicht wiederholt.


# Bildstudio / KI-Bildbearbeitung — gezielte Prüfung (2026-10-04)

- npm.cmd run build: bestanden, einschließlich finaler Auftragsweiterleitung, maskierter Bearbeitung und reduzierter Modellwahl. Bestehende Warnung zur Bundlegröße bleibt.
- Rust image_engine::edit::tests: 1/1 bestanden. JPEG-Arbeitskopie mit modellgültigen Abmessungen, unveränderte Originalbytes, eigene Maskendatei und Ablehnung ungültiger Masken/Daten. Rust image_engine::reference::tests: 2/2 bestanden, einschließlich Prüfung unveränderter Eingabebytes und pixelgenauer Erhaltung schwarzer Maskenbereiche einschließlich Alpha/weicher Kanten. Debug-App mit neuen IPC-Kommandos kompiliert.
- node scripts/check-image-edit-studio.mjs: bestanden in echter isolierter Windows-WebView2-App. Keine Referenzsteuerung unter Bild erstellen; validierter PNG-Drop über kontrolliertes Ereignis, sichtbare Bildvorschau, Rechteckmarkierung per Pointer, Undo/Redo, lokale Auswahlwiederherstellung nach Wechsel zum Ebeneneditor. Keine JS-Laufzeitfehler. Finaler Nachweis: .artifacts/image-edit-studio-1791145213242. Screenshot der Oberfläche visuell geprüft. Ein physischer Explorer-Drag wurde nicht automatisiert.
- Separater echter Vulkan-Inpainting-Versuch mit DreamShaperXL_Turbo_V2 und 512×512: Arbeitskopie/Maskierung und Queueaufnahme erfolgreich; Generierung scheiterte nach Samplingbeginn mit image_memory (kein freier GPU-Speicher für Diffusionsgewichte). Nachweis: .artifacts/image-edit-studio-1791144577595, Job b3f0e8fc-d9e4-4e9a-9c7d-43dc6a0e30a9. Kein erfolgreicher vollständiger GPU-Lauf oder Qualitätsnachweis für diese Änderung. Die anschließend ergänzte CPU-VAE-Option ist typgeprüft, aber nicht erneut mit GPU-Inferenz geprüft.
- Unveränderte Video-/GIF-Inferenz, Installer und Veröffentlichung nicht erneut geprüft; kein neues Distributionspaket erzeugt. Der optionale Referenz-Drop-Abschnitt im Videoprüfskript wurde auf Bild bearbeiten umgestellt, aber nicht als komplette Videosuite erneut ausgeführt.


# Release 0.37.1 — gezielte Buildprüfung (2026-10-04)

- scripts/desktop.ps1 build: bestanden. TypeScript/Vite, optimierter Rust/Tauri-Build, verifizierte Runtime-Dateien und Inno-Installer kompiliert. Die bestehende Vite-Bundlegrößenwarnung und Linker-Informationswarnung bleiben.
- LOCAL_STUDIO_TEST_EXE=src-tauri/target/release/local-studio.exe node scripts/check-image-edit-studio.mjs: bestanden in der echten isolierten Release-App; Nachweis .artifacts/image-edit-studio-1791145927411. Bereits dokumentierte Rust-Maskenprüfungen werden wiederverwendet. Kein weiterer GPU-Lauf, keine vollständige Regression und kein erneuter Installationsdurchlauf; der dokumentierte GPU-Speicherfehler bleibt als Grenze in den Releasehinweisen.

- Paketprüfung bestanden: exakt 80 freigegebene ZIP-Dateien, Release-EXE identisch, Runtime-Hashes korrekt, Installer identisch und Versionsdateien konsistent. Nachweis .artifacts/package-bytes-verification-0.37.1.json. Installer SHA-256 201002a884ca2386ab7ca9616c7d93c5a0962cb32d66a458f7f0ce6c8d895090; Portable SHA-256 50625bb16d36339b7bc008bb167ab25e7bdee53ae9b1544aec714ac87f0ac9b9.
- Öffentliche Gegenprüfung bestanden: beide GitHub-Pakete vollständig zurückgeladen, Größen und SHA-256 korrekt; alle fünf Asset-Digests entsprechen lokalen Dateien. Ed25519-Signatur gegen eingebetteten öffentlichen Schlüssel verifiziert; Version 0.37.1 ist Latest. Nachweis .artifacts/github-release-verification-0.37.1.json.


# Wan-LoRAs — gezielte Verifikation (2026-10-20)

- npm.cmd run build und cargo check: bestanden; typisierte GIF-/Videoanfragen und neue LoRA-Oberfläche kompilieren. Debug-App mit Änderungen erfolgreich gebaut. Bestehende Bundlegrößen-/Linker-Informationswarnungen bleiben.
- cargo test --manifest-path src-tauri/Cargo.toml loras --lib: 3/3 bestanden. ComfyUI-LoRA-Verkettung vor Sampling bei unverändertem CLIP, Ablehnung ungültiger Stärke/Anzahl/Dateiendung/Prüfsumme, Windows-Schreibsperre sowie gemeinsames neutrales Vulkan-Staging, Promptstärke und Bereinigung.
- node scripts/check-gif-loras.mjs: bestanden in isolierter echter Windows-App. Kontrollierte Bibliothek und abgefangene Generierungsanfragen prüfen Auswahl, Stärke 0.65, identische LoRA-IPC-Daten für ComfyUI und Vulkan, lokale Wiederherstellung nach Studio-Wechsel und Entfernen. Zusätzlich weist das echte Rust-IPC eine ungültige Stärke mit image_lora zurück. Nachweis .artifacts/gif-loras-1792519628660. Tauri-Invoke ist unveränderlich; der Test ersetzt die Core-Weiterleitung ausschließlich im lokalen Test-WebView über Playwright-Routing.
- Grenze: Keine vollständige GPU-Generierung mit einem echten Wan-LoRA-Modell, keine Qualitäts-/Kompatibilitätsgarantie und kein neuer Installer. Keine unveränderten Inferenz-, Installer- oder vollständigen Regressionstests wiederholt. Vorläufige Testläufe scheiterten an Test-Interception bzw. frühem Reload, nicht an der Produktfunktion; finaler Lauf bestanden.


# Release 0.37.2 — gezielte Buildprüfung (2026-10-20)

- scripts/desktop.ps1 build: bestanden. TypeScript/Vite, optimiertes Rust/Tauri, verifizierte Runtimes und Inno-Installer kompiliert. Bestehende Bundlegrößen-/Linker-Informationswarnungen bleiben.
- node scripts/check-gif-lora-release.mjs: bestanden in echter isolierter Release-App ohne Test-IPC. Version aus echtem bootstrap bestätigt; lokale Testauswahl, Stärke, Speicherung, Enginewechsel und Entfernen geprüft. Nachweis .artifacts/gif-lora-release-1792519877893. Die zuvor bestandenen drei Rust-LoRA-Tests und der kontrollierte native Anfrageübergabetest aus 97bd75d werden wiederverwendet.
- Kein vollständiger GPU-Wan-LoRA-Lauf, keine vollständige Regression und kein erneuter Installationsdurchlauf. Diese Grenzen stehen in den Releasehinweisen.

- Paketprüfung bestanden: 80 freigegebene ZIP-Dateien, EXE/Installer identisch mit Build, alle Runtime-Hashes und Versionsdateien korrekt. Update-Metadaten lokal mit bestehendem Ed25519-Schlüssel verifiziert. Nachweis .artifacts/package-bytes-verification-0.37.2.json.
- Öffentliche Gegenprüfung bestanden: Installer und ZIP vollständig von GitHub zurückgeladen, Größen und SHA-256 identisch; alle fünf Asset-Digests korrekt, Update-Signatur gültig und Version 0.37.2 als Latest bestätigt. Nachweis .artifacts/github-release-verification-0.37.2.json. Portable SHA-256 68f1bfe45654f14ed3c24583fcb76fbb429be9d488c38ca30ec5d8285b3f5f87; Installer SHA-256 71b2fbf0b6c4099b772436a426cce5adb0ac6b0919fc1cfbf438b52c93284d34.

# IP-Adapter / 0.38.0 – gezielte Verifikation (2026-12-05)

- TypeScript/Vite und optimierter Rust/Tauri-Build bestanden. Bestehende Bundlegrößen-/Linker-Informationswarnungen bleiben. Vitest src/image-api.test.ts: 2/2 bestanden.
- cargo test ip_adapter --lib: 5/5 bestanden. Unabhängige Referenz-/Ausgabeabmessungen, Grenzen/ungültige Enginekombinationen, Legacy-Deserialisierung, Dateisperre/SHA-Änderungsschutz, unveränderliche PNG-Auftragskopie und Wiederaufnahme; IP-Adapter-Verkettung nach LoRA bei unverändertem CLIP/VAE; externe Suchpfade/YAML-Escaping; Projektformat-6-Roundtrip ohne Gewichtsdateien. Ein erster Testlauf scheiterte am nicht als Safetensors benannten Test-Checkpoint; Fixture korrigiert, final bestanden.
- cargo test projects:: --lib: 20/20 bestanden, einschließlich bestehender Format-/Integritäts-/Recovery-/Originalschutzpfade. Dies ist die direkte Regression für das erweiterte Projektformat; keine vollständige Produktsuite.
- node scripts/check-ip-adapter.mjs: bestanden mit finaler Release-EXE in echter isolierter Windows-WebView2-App. PNG-Import/Vorschau über echtes Rust-IPC, Auswahl/Stärke/Modus/Zeitraum und unabhängige Ausgabegröße; kontrolliert abgefangene ComfyUI-Auftragsdaten; Auswahl/Vorschau nach Studio-Wechsel, Deaktivierung und ungültiger Zeitraum; fehlende Erweiterung sperrt Generieren; echtes Rust-IPC weist Vulkan plus IP-Adapter ab. Keine JS-Laufzeitfehler. Nachweis: .artifacts/ip-adapter-1796425319204/report.json. Screenshot der Oberfläche visuell geprüft. Discovery und Queue-Aufnahme kontrolliert ersetzt; dies ist kein erfolgreicher GPU-Inferenznachweis.
- Frühe native Teststarts scheiterten am Sandbox-Zugriff auf den lokalen Debugport bzw. nicht mehr passenden Assets eines Zwischenbuilds. Mit lokalem Debugportzugriff und synchronem finalem Release-Build bestanden. Keine Nutzerdateien oder laufende Nutzer-Engine verändert.
- Grenze: Auf diesem Rechner fehlen ComfyUI_IPAdapter_plus und passende Adapter-/CLIP-Vision-Gewichte; kein vollständiger GPU-IP-Adapter-Lauf oder visueller Qualitäts-/Architekturkompatibilitätsnachweis. Kein erneuter Installationsdurchlauf, keine unverwandten KI-/Download-/Privacy-Suites. Grenzen stehen auch in den Releasehinweisen.
- Abschließender nativer Lauf mit zusätzlicher visueller Kontrolle des aufgeklappten IP-Adapter-Bereichs ebenfalls bestanden: .artifacts/ip-adapter-1796425426046/report.json und controls.png. Keine weitere Inferenzprüfung behauptet.
- Installer/Portable-Paketprüfung bestanden: 80 erlaubte ZIP-Dateien, Runtime-Hashes korrekt, archivierte EXE und Installer identisch zum finalen Build; Versionsdateien konsistent (.artifacts/package-bytes-verification-0.38.0.json). Update-Metadaten mit bestehendem Ed25519-Schlüssel signiert und lokal gegen den eingebetteten öffentlichen Schlüssel verifiziert. ZIP SHA-256 96ca44621590b95ece13ac3a09abc512b9bb5e1f4cc58d1646dc50ead463bd36; Installer SHA-256 0398764888cd6bc59dd3383dc314afe392540c06224e1d313e4f408b065f029f.
- Öffentliche Gegenprüfung bestanden: node scripts/verify-published-release.mjs hat Installer und ZIP vollständig zurückgeladen, Größe/SHA-256 sowie alle fünf GitHub-Asset-Digests geprüft, die Update-Signatur verifiziert und 0.38.0 als Latest bestätigt. Nachweis: .artifacts/github-release-verification-0.38.0.json. Die oben genannten Inferenz-/Installationsgrenzen bleiben unverändert.
# Comic Studio – gezielte Verifikation (2026-12-05)

- TypeScript/Vite-Build bestanden; bestehende Bundlegrößenwarnung bleibt. Vitest `comic-state`, `creative-state` und `image-api`: 7/7 bestanden. Promptreihenfolge, unabhängige Szenenkopien, Umsortieren, lange Storyboards und unverzerrte Panelgeometrie geprüft.
- Rust `ip_adapter --lib`: 7/7 bestanden. Mehrfachreferenzen, unveränderliche Auftragskopien, Dateisperren/Bereinigung, geteilte Encoding-Knoten und Invalidierung bei geänderten Eingaben sowie bisheriger einzelner IP-Adapter geprüft. Rust `projects:: --lib`: 21/21 bestanden, einschließlich Comic-Roundtrip mit Referenzen, Seed und Sprechblase, Referenzschutz und Legacy-Projekten. Debug-App kompiliert.
- `node scripts/check-comic-studio.mjs`: bestanden in isolierter echter Windows-WebView2-App. Projekt anlegen, Charakter/Storyboard bearbeiten, speichern und laden; kontrollierte sequenzielle Zwei-Szenen-Generierungsanfragen mit getrennten Stil-/Charakter-/Kompositionsgewichten; tatsächliche lokale Projektmedien, Sprechblasen-Komposition und PNG-Galerieexport. Keine JS-Laufzeitfehler. Nachweis `.artifacts/comic-1796427499536/report.json`; Screenshot visuell geprüft. Inferenz und Auftragsübernahme sind ausdrücklich Test-Fixtures; kein GPU-Nachweis.
- Encoder-/Embeds-Eingaben mit dem offiziellen Quellstand von [ComfyUI_IPAdapter_plus](https://github.com/cubiq/ComfyUI_IPAdapter_plus/blob/main/IPAdapterPlus.py) abgeglichen. Die lokale Erweiterung und passende Gewichte fehlen weiterhin: kein vollständiger GPU-Comiclauf, kein visueller Konsistenz-/Qualitätsnachweis. ComfyUI bestimmt Cache-Wiederverwendung und Speicherverdrängung.
- Kein neuer Installer oder GitHub-Release, kein Installationsdurchlauf und keine vollständige oder fachfremde Regression. Die abschließende Projektwechsel-Absicherung beim Referenzimport und konservative Ablehnung konkurrierend angelegter Comfy-Eingaben wurden kompiliert; im nativen Test wird dieser Konkurrenzfall nicht provoziert.

# Release 0.39.0 – gezielte Buildprüfung (2026-12-05)

- `scripts/desktop.ps1 build`: bestanden. TypeScript/Vite, optimierter Rust/Tauri-Build, verifizierte Runtimes und Inno-Installer kompiliert. Bestehende Bundlegrößen-/Linkerhinweise bleiben. Die oben dokumentierten Comic-Unit- und kontrollierten Serienprüfungen werden für den unveränderten Funktionscode wiederverwendet.
- `node scripts/check-comic-release.mjs`: bestanden mit der finalen Release-EXE in echter isolierter Windows-WebView2-App, ohne abgefangene Produkt-IPC. Versionsabfrage, Position der Comic-Navigation, Charakter-/Storyboard-Bearbeitung, Projekt speichern/laden mit Referenzen und Seeds, feste Adaptermodi, tatsächliche Sprechblasen-Komposition und PNG-Galerieexport. Keine JS-Laufzeitfehler. Nachweis `.artifacts/comic-release-1796428963907/report.json`; Screenshot visuell geprüft. Der erste Lauf scheiterte nach Reload an einer auf 144×19 geschrumpften Testfläche; mit expliziter Testfläche 1440×940 bestanden.
- Paketprüfung bestanden: exakt 80 freigegebene ZIP-Dateien, identische Release-EXE/Installer, Runtime-Prüfsummen und konsistente Versionen. Nachweis `.artifacts/package-bytes-verification-0.39.0.json`. Installer SHA-256 `d10ba33fc7fa3b95666b2ee917fb0570c64651ebdf5b9049c3a2ca4e85e55927`; Portable SHA-256 `9e0aa0784bdd4203242d32336ba4d4b4983bce004923be5cdbd48ed8541cffb9`.
- `scripts/verify-release.mjs`: signierte Update-Metadaten gegen den unveränderten eingebetteten öffentlichen Schlüssel verifiziert; Paketgrößen und SHA-256 entsprechen exakt dem Manifest. Kein vollständiger GPU-Comiclauf, kein neuer Installationsdurchlauf, keine vollständige Regression. Grenzen stehen in den Releasehinweisen.
- Öffentliche Gegenprüfung bestanden: `scripts/verify-published-release.mjs` hat Installer und Portable-ZIP vollständig von GitHub zurückgeladen, Größen/SHA-256 sowie alle fünf Asset-Digests verglichen, die Update-Signatur verifiziert und 0.39.0 als Latest bestätigt. Nachweis `.artifacts/github-release-verification-0.39.0.json`. Die dokumentierten Inferenz- und Installationsgrenzen bleiben bestehen.

# Comic-Modell-Dropdown – Quellstand nach 0.39.0 (2026-12-05)

- `npm.cmd run build`: bestanden. Gemeinsame Auswahlkomponente für Bild-/Comic-Studio typgeprüft und gebündelt; bestehende Bundlegrößenwarnung bleibt. Keine Rust-Änderung, kein neuer Installer.
- `node scripts/check-comic-studio.mjs`: bestanden mit aktueller Entwicklungsoberfläche und bestehendem Debug-Backend in isolierter Windows-App. Kontrollierter Modellkatalog: Modellwahl im Bildstudio, gemeinsamer GB-Text, SDXL-Auswahl im Comic Studio bei ausgefiltertem Qwen-GGUF, Übereinstimmung des Modellpfads und Erhalt nach Projekt-/UI-Neuladen. Bestehende kontrollierte Serienanfragen sowie echte Projekt-/Kompositions-/Exportpfade weiterhin bestanden; keine JS-Laufzeitfehler. Nachweis `.artifacts/comic-1796429628978/report.json`.
- Zwei Vorläufe korrigierten Test-Fixtures: erwartete dezimale GB statt GiB und Zurücksetzen des nicht existierenden Bildstudio-Testmodells vor echtem Projektspeichern. Kein echter Modell-/GPU-Lauf, keine vollständige oder fachfremde Regression, kein weiterer GitHub-Distributionsbuild.

# Release 0.39.1 – gezielte Buildprüfung (2026-12-05)

- `scripts/desktop.ps1 build`: bestanden. TypeScript/Vite, optimierter Rust/Tauri-Build, verifizierte Runtimes und Inno-Installer kompiliert. Bestehende Bundlegrößen-/Linkerhinweise bleiben. Kontrollierte Dropdown-/Filterprüfungen und unveränderte Backendprüfungen aus den vorherigen Abschnitten werden wiederverwendet.
- `node scripts/check-comic-release.mjs`: bestanden mit finaler Release-EXE in echter isolierter Windows-App und unverändertem Produkt-IPC. Versionsabfrage, vorhandenes und geladenes Modell-Dropdown, gespeicherter manueller Modellpfad nach Reload, Charakter-/Storyboard-Bearbeitung, echtes Projektspeichern/-laden, Sprechblasen-Komposition und PNG-Galerieexport. Keine JS-Laufzeitfehler. Nachweis `.artifacts/comic-release-1796430484463/report.json`; Oberfläche visuell geprüft. Keine echten Modellgewichte/GPU-Inferenz.
- Paketprüfung bestanden: 80 freigegebene ZIP-Dateien, identische EXE/Installer, Runtime-Prüfsummen und konsistente Versionen. Nachweis `.artifacts/package-bytes-verification-0.39.1.json`. Installer SHA-256 `5e6878c92db03325f8962a04685076fcc05735e1af16f69c6e52aa0b9bd1c0df`; Portable SHA-256 `e5b7510cf546589a9434d11c37c09ebc189ef965eca4f2f121de77c1f4ccc636`.
- Keine vollständige Regression oder neue Installationsprüfung; GPU-Comicqualitätsprüfung steht weiter aus. Grenzen sind in docs/RELEASE_0.39.1.md dokumentiert.
- Signierte Update-Metadaten lokal gegen den unveränderten eingebetteten öffentlichen Schlüssel verifiziert. Öffentliche Gegenprüfung durch `scripts/verify-published-release.mjs` bestanden: Installer und ZIP vollständig zurückgeladen, Größen/SHA-256 sowie alle fünf GitHub-Asset-Digests korrekt, Update-Signatur gültig und 0.39.1 als Latest bestätigt. Nachweis `.artifacts/github-release-verification-0.39.1.json`.

# Comic-Eingaben / Wiederherstellung – Quellstand nach 0.39.1 (2026-12-05)

- Offene Nutzer-App über Windows-Accessibility geprüft: Comic-Dropdown und Textfelder tatsächlich deaktiviert, keine bloß verdeckten Eingaben. Projekt-/Generierungsaktionen und normaler Wiederherstellungszustand getrennt; Nutzermedien und Projekte nicht verändert.
- `npm.cmd run build`: bestanden; bestehende Bundlegrößenwarnung bleibt. `cargo test comic_roundtrip --lib`: 1/1 bestanden, erweitert um echten SQLite-Neustart, Recoveryflag und erhaltenen Comic-Seed. Debug-Backend neu gebaut.
- `node scripts/check-comic-recovery.mjs`: bestanden, Nachweis `.artifacts/comic-recovery-1796431662682/report.json`. Tatsächlicher Neustart einer isolierten Windows-App, deaktivierte Felder vor Recovery, sichtbarer Fortsetzen-Hinweis, explizites Fortsetzen über bestehendes IPC, gleiche Projekt-ID und erhaltene Szene/Seed. Textfelder danach bearbeitbar, Dropdown kann Auswahl ändern; Änderungen über tatsächliches Autosave-IPC persistent geprüft. Keine JS-Laufzeitfehler. Vorher-/Nachher-Screenshots; Hinweis visuell geprüft.
- Vorläufe warteten nicht zuverlässig auf vollständige Autosicherung vor dem absichtlichen App-Abbruch; Test prüft nun explizit den erwarteten persistierten Snapshot. Automatische Update-Suche nur in der isolierten Testkonfiguration deaktiviert, um fremde Update-Dialoge auszuschließen. Kein echter Modell-/GPU-Lauf, keine vollständige Regression oder neuer Installer/Release.

# Release 0.39.2 – gezielte Buildprüfung (2026-12-05)

- `scripts/desktop.ps1 build`: bestanden. TypeScript/Vite, optimierter Rust/Tauri-Build, verifizierte Runtimes und Inno-Installer kompiliert. Bestehende Bundlegrößen-/Linkerhinweise bleiben. Die vorhandene SQLite-/Comic-Recovery-Prüfung wird für unveränderten Backendcode wiederverwendet.
- `LOCAL_STUDIO_TEST_EXE=src-tauri/target/release/local-studio.exe node scripts/check-comic-recovery.mjs`: bestanden in echter isolierter Release-App. Version 0.39.2 per Produkt-IPC geprüft, Projekt mit gespeicherter Szene und Seed angelegt, App tatsächlich beendet/neu gestartet, schreibgeschützten Zustand nachgewiesen und über „Comic fortsetzen“ aufgehoben. Dropdown und Textfelder danach bedienbar, Änderungen tatsächlich persistent geprüft. Keine JS-Laufzeitfehler. Nachweis `.artifacts/comic-recovery-1796431899062/report.json`.
- Kein vollständiger GPU-Comiclauf, keine allgemeine Regression oder neuer Installationsdurchlauf. Grenzen stehen in docs/RELEASE_0.39.2.md. Vorherige Oberflächen-/Backendnachweise werden für unveränderte Funktionen wiederverwendet.
- Paketprüfung bestanden: 80 freigegebene ZIP-Dateien, identische Release-EXE/Installer, geprüfte Runtimes und konsistente Versionen. Nachweis `.artifacts/package-bytes-verification-0.39.2.json`. Installer SHA-256 `a744b0eb72349fe1e3c726aa2907aac2a6fa9f74e94d8b6396ea351dc72d5865`; Portable SHA-256 `0b6b1c630c6b8b6e34a2dc3a0d1d6ac2a3ceca66b06fc81c730ad3f18a558f4a`.
- Signierte Update-Daten lokal gegen den unveränderten eingebetteten öffentlichen Schlüssel verifiziert. Öffentliche Gegenprüfung bestanden: Installer und ZIP vollständig zurückgeladen, Größen/SHA-256 und alle fünf Asset-Digests korrekt, Update-Signatur gültig und 0.39.2 als Latest bestätigt. Nachweis `.artifacts/github-release-verification-0.39.2.json`. Dokumentierte Inferenz-/Installationsgrenzen bleiben bestehen.

# Release 0.39.3 – Update-/Beenden-Korrektur (2026-12-05)

- `scripts/desktop.ps1 build`: bestanden. TypeScript/Vite, optimierter Rust/Tauri-Build, verifizierte Runtimes und Inno-Installer kompiliert. Bestehende Bundlegrößen-/Linkerhinweise bleiben. Kein fachfremder Rust-/KI-Regressionslauf für diese Frontendkorrektur.
- `scripts/check-update-recovery.mjs`: Entwicklungsoberfläche mit vorhandenem Debug-Backend bestanden (`.artifacts/update-recovery-1796432557475/report.json`). Mit finaler Release-EXE erneut bestanden: `.artifacts/update-recovery-1796432721980/report.json`, Version 0.39.3 per echtem Produkt-IPC geprüft.
- Echte isolierte Windows-App: bearbeitbares schmutziges Projekt bietet weiterhin voreingestelltes Speichern; nach tatsächlichem Neustart bleibt das geschützte Projekt ohne versteckte Speicherauswahl. Automatisches Update-Popup, Abbrechen ohne Aktivierung, erneutes Bestätigen erreicht kontrollierte Update-Aktivierung und echten sauberen Programmabschluss ohne Projektspeichern. Gleiche Projekt-ID und Szene nach Neustart vorhanden. Keine JS-Laufzeitfehler. Updateangebot, Paketdownload und Installer-Aktivierung sind ausdrücklich Test-Fixtures; kein Installer ausgeführt.
- Ein Vorlauf scheiterte am nicht freigegebenen künstlichen Eventversand. Test nutzt jetzt den automatischen Update-Popup-Pfad; Desktop-Berechtigungen wurden nicht erweitert. Keine vollständige Regression oder neue Installationsprüfung; Grenzen stehen in docs/RELEASE_0.39.3.md.
- Paketprüfung bestanden: 80 freigegebene ZIP-Dateien, identische Release-EXE/Installer, geprüfte Runtimes und konsistente Versionen. Nachweis `.artifacts/package-bytes-verification-0.39.3.json`. Installer SHA-256 `c6f57e3c0c135fbab205e216835c5c8c230e3a59adea8a55fc5453a57aef4b4e`; Portable SHA-256 `f863c767e16934d1a8a5064d8f8a5186267b8d1edd6676323a5e1aae8cf1b75c`.
