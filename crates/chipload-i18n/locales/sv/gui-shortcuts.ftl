# Help > Keyboard shortcuts (crates/chipload-gui/src/app/shortcuts.rs).

shortcuts-window = Kortkommandon

# The window's group headings: menus (File, Edit, View, Help), the Generate button, and
# what is done on the canvas or while drawing a shape.
shortcuts-group-file = Arkiv
shortcuts-group-edit = Redigera
shortcuts-group-generate = Beräkna
shortcuts-group-view = Visa
shortcuts-group-help = Hjälp
shortcuts-group-canvas = Rityta
shortcuts-group-drawing = Ritning

# What each keyboard shortcut does.
shortcuts-copy-selector = Kopiera markeringen som selektor (JSON)
shortcuts-save-as = Spara som
shortcuts-redo = Gör om
shortcuts-copy = Kopiera de markerade ritade formerna
shortcuts-cut = Klipp ut de valda ritade formerna (kopiera, sedan ta bort)
shortcuts-paste = Klistra in dem (vid markören, över ritytan)
shortcuts-new = Nytt projekt
shortcuts-open = Öppna ett projekt
shortcuts-import = Nytt projekt från en DXF eller SVG
shortcuts-save = Spara
shortcuts-export = Exportera G-kod: frågar första gången, sedan samma fil
shortcuts-export-as = Exportera G-kod som… (frågar alltid)
shortcuts-quick-menu = Snabbmeny: lägg till en operation eller använd en stil för markeringen
shortcuts-compass = Kompassen på markeringen: flytta, vrid, kopiera och mönster
shortcuts-quit = Avsluta
shortcuts-undo = Ångra
shortcuts-move-up = Flytta upp operationen
shortcuts-move-down = Flytta ner operationen
shortcuts-generate = Beräkna verktygsbana och G-kod
shortcuts-fit = Anpassa vyn
shortcuts-top-view = Vy uppifrån
shortcuts-grid = Visa eller dölj rutnätet
shortcuts-snap = Slå på eller av fästning
shortcuts-simulate = Simulera eller redigera
shortcuts-measure = Mät: två klick ger avstånd och vinkel
shortcuts-panels = Dölj alla paneler för största ritytan, eller ta tillbaka dem
shortcuts-this-list = Den här listan

# Mouse actions and keys that aren't menu shortcuts: the keys column (key names as on the
# keyboard), then what they do.
shortcuts-click = Klick
shortcuts-click-select = Markera en kontur
shortcuts-ctrl-click = Ctrl+klick
shortcuts-ctrl-click-what = Lägg till en kontur i markeringen, eller ta bort den
shortcuts-right-click = Högerklick
shortcuts-right-click-what = Markera en kontur eller dess lager; återställ en flyttad slingstart
shortcuts-scroll = Scrolla
shortcuts-scroll-what = Zooma vid markören
shortcuts-drag = Dra
shortcuts-drag-what = Markera med en ruta: från vänster till höger det som ligger helt inuti, från höger till vänster det den rör; Skift lägger till, Ctrl lägger till eller tar bort
shortcuts-pan-drag = Höger- eller mittendra, Mellanslag+dra
shortcuts-pan-drag-what = Panorera
shortcuts-delete = Delete
shortcuts-delete-what = Radera det markerade: ritade former, en text, en bild eller en DXF på ritytan; en operation, en restbearbetning, ett verktyg eller en post i biblioteket i bläddraren
shortcuts-escape = Escape
shortcuts-escape-clear = Rensa markeringen
# A ring: a profile's closed path; its start can be dragged on the canvas.
shortcuts-drag-start = Dra en slingas start
shortcuts-drag-start-what = Flytta var slingan börjar
shortcuts-drop = Släpp en fil
shortcuts-drop-what = Öppna ett .chipload-projekt, eller starta ett från en .dxf eller .svg
shortcuts-click-point = Placera en punkt (fäster mot ändar, centrum och mittpunkter)
shortcuts-alt = Alt
shortcuts-alt-what = Håll ned: fäst inte
shortcuts-enter = Enter, dubbelklick
shortcuts-enter-what = Avsluta en polylinje; utan verktyg, rita igen med det senaste
shortcuts-backspace = Backspace
shortcuts-backspace-what = Ta bort den senaste punkten
shortcuts-escape-stop = Sluta rita
shortcuts-drag-handle = Dra ett handtag
shortcuts-drag-handle-what = Flytta en punkt, centrum eller ett hörn; vrid en rektangel
shortcuts-drag-middle = Dra en linje i en polylinje
shortcuts-drag-middle-what = Flytta det segmentet
shortcuts-ctrl-drag-middle = Ctrl+dra en linje i en polylinje
shortcuts-ctrl-drag-middle-what = Infoga en punkt där
shortcuts-shift-drag-middle = Shift+dra en linje i en polylinje
shortcuts-shift-drag-middle-what = Böj segmentet till en båge
shortcuts-draw-polyline = Rita en polylinje
shortcuts-draw-circle = Rita en cirkel
shortcuts-draw-rectangle = Rita en rektangel
shortcuts-draw-ellipse = Rita en ellips
shortcuts-type-value = Skriv ett tal
shortcuts-type-value-what = En exakt punkt: x,y  @dx,dy  längd  längd<vinkel
shortcuts-shift = Skift
shortcuts-shift-what = Håll ned: linjen i steg om 15°
shortcuts-drag-shape = Dra en ritad form
shortcuts-drag-shape-what = Flytta den, eller de markerade formerna med den; den fäster, Skift håller steg om 15°
shortcuts-orbit-drag = Dra i 3D-vyn
shortcuts-orbit-drag-what = Rotera; Skift+dra panorerar
shortcuts-draw-arc = Rita en båge
shortcuts-draw-slot = Rita ett spår
shortcuts-draw-polygon = Rita en polygon
shortcuts-offset = Förskjut de markerade formerna
shortcuts-trim = Trimma ritade former
shortcuts-construction = Hjälpgeometri: för nästa ritade former, eller markeringen
shortcuts-group = Gruppera markeringen
shortcuts-ungroup = Dela upp grupp
shortcuts-draw-spline = Rita en spline
shortcuts-mirror = Spegla kring en linje
