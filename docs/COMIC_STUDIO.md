# Comic Studio

Comic Studio steht direkt rechts neben **Bild erstellen**. Ein Comic gehört zum bestehenden Local-Studio-Projekt; es gibt keinen zweiten Projektmanager. Die normale Datei-Menüleiste, Öffnen/Speichern und Wiederherstellung bleiben zuständig.

Nach einem Neustart kann der letzte Arbeitsstand zunächst schreibgeschützt sein. **Comic fortsetzen** im Hinweis über den Einstellungen stellt das Projekt mit seinen Referenzen, Szenen und Seeds wieder her und gibt die Eingaben frei. In Version 0.39.1 erfolgt dies noch über die Glocke → **Projekt wiederherstellen**.

## Serie einrichten

1. Comic im aktuellen Projekt anlegen und einen vollständigen SDXL-Checkpoint aus dem Modell-Dropdown wählen. Die Liste verwendet dieselbe Bibliothek wie das Bildstudio und zeigt die Größe in GB; Qwen-GGUFs werden hier ausgefiltert. Eigene Dateien können weiterhin direkt gewählt werden. Die Liste wird beim Öffnen des Comic-Bereichs aktualisiert. Bildformat, Schritte, Guidance und Sampler einstellen.
2. Der globale Stil-Prompt und Negative Prompt gelten für die Serie. Charaktere erhalten Namen, feste Prompts und optional eigene IP-Adapter-Referenzen.
3. Unter Zeichenstil, Charakter und Komposition die vorhandene IP-Adapter-Auswahl öffnen, Bild und passende Adapter-/CLIP-Vision-Safetensors auswählen und übernehmen. Referenzbilder werden in den Projektmedien gespeichert; Gewichte bleiben externe Dateien. Jeder Kanal hat eine eigene Stärke und einen Samplingzeitraum. Stil verwendet „style transfer“, Charakter „linear“, Komposition „composition“.
4. Die zusätzliche Gewichtung unter der Referenz kann unmittelbar eingestellt werden. Eine Szene kann die globale Kompositionsreferenz überschreiben. Nicht benötigte Referenzen deaktivieren.

Benötigt werden ComfyUI und ComfyUI_IPAdapter_plus einschließlich **IPAdapterEncoder / IPAdapterEmbeds**. Es erfolgt keine automatische Installation von Modellcode oder Abhängigkeiten. Keine FaceID- oder regionale Charakterzuordnung: Mehrere Referenzen beeinflussen die gesamte Szene; Identität und räumliche Trennung sind keine Garantie.

## Storyboard und Generierung

- Szenen hinzufügen, benennen, Prompt schreiben und auftretende Charaktere auswählen. Promptreihenfolge: globaler Stil → feste Charakter-Prompts → Szenen-Prompt. Seeds werden je Szene gespeichert und bleiben beim erneuten Generieren erhalten; „Neuer Seed“ ändert sie bewusst.
- Eine Szene oder die gesamte Serie starten. Die Serie arbeitet nacheinander und stellt höchstens ihren aktuellen Auftrag in die bestehende Bildwarteschlange. Stoppen bricht diesen Auftrag ab. Der Arbeitsbereich kann gewechselt werden; ein Projektwechsel stoppt die alte Serie. Nach einem App-Abbruch startet keine Serie eigenmächtig erneut.
- Duplizieren kopiert Prompt, Seed, Charaktere, Sprechblasen und gegebenenfalls das vorhandene Bild mit neuen Szenen-/Sprechblasen-IDs. Umsortieren funktioniert per Ziehen oder Pfeiltasten-Schaltflächen. Lange Storyboards werden in Gruppen von 40 Einträgen angezeigt; dies begrenzt nicht die Szenenzahl.
- Bereits fertige Aufträge können ausdrücklich übernommen werden. Szenenbilder liegen als Projektmedien vor und können gegen andere Projektbilder ausgetauscht werden. „Im Bildeditor bearbeiten“ verwendet das vorhandene KI-Bearbeitungsstudio. Dessen Ergebnis ins Projekt übernehmen und anschließend als Szenenbild auswählen.
- Ergebnisse werden der Szene und dem Projekt zugeordnet, nicht automatisch als einzelne Galeriebilder gespeichert. Die bestehende Auftrags-/Ergebnisverwaltung bleibt erhalten.

## Comicseiten

Seiten folgen der Storyboard-Reihenfolge. Spalten, Zeilen, Seitenmaß und Abstand bestimmen die Panels. Bilder werden ohne Verzerrung eingepasst. Pro Szene lassen sich mehrere Sprechblasen mit Text, relativer Position/Größe und Schriftgröße anlegen. X/Y/Breite/Höhe beziehen sich auf das Panel (0–1). Langer Text wird an der Blasengrenze abgeschnitten; Größe und Text daher in der Seitenvorschau prüfen.

„Seite zusammensetzen“ erzeugt die Komposition über den bestehenden Ebenenrenderer. Sprechblasen werden mit der lokalen Systemschrift auf einer transparenten PNG-Ebene gerendert. Ihre editierbaren Texte/Positionen bleiben zusätzlich im Comic gespeichert. Identische Overlays werden wiederverwendet. Der Ebeneneditor kann die Komposition weiterbearbeiten; erneutes Zusammensetzen ersetzt dessen aktuelle Bildkomposition und verwendet wieder die Comic-Einstellungen.

Einzelne oder alle Seiten lassen sich als PNG/JPEG in die Galerie exportieren. Der vorhandene Export vergibt eindeutige Namen. Bestehende Dateien und Originalbilder werden nicht überschrieben.

## Speicher, Cache und Kompatibilität

Comic-Projekte nutzen **Projektformat 7**. Referenzen, Charaktere, Storyboard, Seeds, Sprechblasen und Einstellungen werden im Projekt gesichert. Alte Projekte und alte Anfragen mit einem einzelnen IP-Adapter bleiben lesbar. Ältere App-Versionen können Format 7 nicht öffnen. Modellgewichte sind nicht im Projekt enthalten und müssen auf einem anderen PC neu zugeordnet werden.

Es gibt keinen kleinen festen Szenenzähler. Es gelten Ressourcen-/Containergrenzen: 10.000 Medien, zusammen 2 GiB Medien, 32 MiB Manifest und 24 MiB Bearbeitungsdaten; bei großen Serien gegebenenfalls mehrere Projekte verwenden. Pro Szene bis zu 14 Charaktere beziehungsweise insgesamt 16 Referenzkanäle. Seiten unterstützen bis zu 4 × 6 Panels, höchstens 16 Megapixel und maximal 8192 Pixel pro Seite.

Die Konditionierung wird nach den LoRAs vor den Sampler geschaltet. Identische Adapter-/Vision-Loader werden im Graph geteilt. Referenz-Encoding-Knoten haben stabile, von Prompt/Seed/Anwendungsgewicht unabhängige Eingaben; Bild-/Gewichtsprüfsummen ändern ihre Identität. ComfyUI kann unveränderte Embeddings zwischen Szenen wiederverwenden. Bei deaktiviertem oder verdrängtem ComfyUI-Cache ist erneutes Encoding möglich. Es gibt keinen unbegrenzten zusätzlichen GPU-Cache in Local Studio. Inferenz, Medien und Prompts bleiben lokal.

Verifikation steht separat in TEST_MATRIX.md. Die Serienorchestrierung wurde mit gekennzeichneten Inferenz-Fixtures geprüft; ein vollständiger GPU-Comiclauf mit echten Adaptergewichten und eine visuelle Konsistenz-/Qualitätsabnahme stehen aus.
