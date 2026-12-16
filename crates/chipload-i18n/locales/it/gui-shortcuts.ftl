# Help > Keyboard shortcuts (crates/chipload-gui/src/app/shortcuts.rs).

shortcuts-window = Scorciatoie da tastiera

# The window's group headings: menus (File, Edit, View, Help), the Generate button, and
# what is done on the canvas or while drawing a shape.
shortcuts-group-file = File
shortcuts-group-edit = Modifica
shortcuts-group-generate = Calcola
shortcuts-group-view = Vista
shortcuts-group-help = Aiuto
shortcuts-group-canvas = Area di disegno
shortcuts-group-drawing = Disegno di forme

# What each keyboard shortcut does.
shortcuts-copy-selector = Copia la selezione come selettore (JSON)
shortcuts-save-as = Salva come
shortcuts-redo = Ripeti
shortcuts-copy = Copia le forme disegnate selezionate
shortcuts-cut = Tagliare le forme disegnate selezionate (copia, poi elimina)
shortcuts-paste = Incollale (nel punto del cursore, sull'area di disegno)
shortcuts-new = Nuovo progetto
shortcuts-open = Apri un progetto
shortcuts-import = Nuovo progetto da un DXF o SVG
shortcuts-save = Salva
shortcuts-export = Esporta G-code: chiede la prima volta, poi lo stesso file
shortcuts-export-as = Esporta G-code come… (chiede sempre)
shortcuts-quick-menu = Menu rapido: aggiungi un’operazione o applica uno stile alla selezione
shortcuts-compass = La bussola sulla selezione: spostare, ruotare, copiare e serie
shortcuts-quit = Esci
shortcuts-undo = Annulla
shortcuts-move-up = Sposta su la lavorazione
shortcuts-move-down = Sposta giù la lavorazione
shortcuts-generate = Calcola il percorso utensile e il G-code
shortcuts-fit = Adatta la vista
shortcuts-top-view = Vista dall'alto
shortcuts-grid = Mostra o nascondi la griglia
shortcuts-snap = Attivare o disattivare l’aggancio
shortcuts-simulate = Simula o modifica
shortcuts-measure = Misura: due clic danno distanza e angolo
shortcuts-panels = Nascondi tutti i pannelli per l'area di disegno più grande, o rimettili
shortcuts-this-list = Questo elenco

# Mouse actions and keys that aren't menu shortcuts: the keys column (key names as on the
# keyboard), then what they do.
shortcuts-click = Clic
shortcuts-click-select = Seleziona un contorno
shortcuts-ctrl-click = Ctrl+clic
shortcuts-ctrl-click-what = Aggiungi un contorno alla selezione, o toglilo
shortcuts-right-click = Clic destro
shortcuts-right-click-what = Seleziona un contorno o il suo layer; ripristina un inizio anello spostato
shortcuts-scroll = Rotellina
shortcuts-scroll-what = Zoom nel punto del cursore
shortcuts-drag = Trascina
shortcuts-drag-what = Seleziona con un riquadro: da sinistra a destra ciò che è dentro, da destra a sinistra ciò che tocca; Maiusc aggiunge, Ctrl aggiunge o toglie
shortcuts-pan-drag = Trascina col tasto destro o centrale, Spazio+trascina
shortcuts-pan-drag-what = Sposta la vista
shortcuts-delete = Delete
shortcuts-delete-what = Elimina la selezione: forme disegnate, un testo, un'immagine o un DXF nell'area di disegno; un'operazione, una passata di ripresa, un utensile o una voce di libreria nel Browser
shortcuts-escape = Escape
shortcuts-escape-clear = Annulla la selezione
# A ring: a profile's closed path; its start can be dragged on the canvas.
shortcuts-drag-start = Trascina l'inizio di un anello
shortcuts-drag-start-what = Sposta il punto in cui inizia l'anello
shortcuts-drop = Rilascia un file
shortcuts-drop-what = Apri un progetto .chipload, o iniziane uno da un .dxf o .svg
shortcuts-click-point = Posiziona un punto (si aggancia a estremi, centri e punti medi)
shortcuts-alt = Alt
shortcuts-alt-what = Tieni premuto: niente aggancio
shortcuts-enter = Enter, doppio clic
shortcuts-enter-what = Termina una polilinea; senza strumento, disegna di nuovo con l'ultimo
shortcuts-backspace = Backspace
shortcuts-backspace-what = Togli l'ultimo punto
shortcuts-escape-stop = Smetti di disegnare
shortcuts-drag-handle = Trascina una maniglia
shortcuts-drag-handle-what = Sposta un punto, il centro o un angolo; ruota un rettangolo
shortcuts-drag-middle = Trascina una linea di una polilinea
shortcuts-drag-middle-what = Sposta quel segmento
shortcuts-ctrl-drag-middle = Ctrl+trascina una linea di una polilinea
shortcuts-ctrl-drag-middle-what = Inserisci lì un punto
shortcuts-shift-drag-middle = Shift+trascina una linea di una polilinea
shortcuts-shift-drag-middle-what = Curva il segmento in un arco
shortcuts-draw-polyline = Disegna una polilinea
shortcuts-draw-circle = Disegna un cerchio
shortcuts-draw-rectangle = Disegna un rettangolo
shortcuts-draw-ellipse = Disegna un'ellisse
shortcuts-type-value = Digita un numero
shortcuts-type-value-what = Un punto esatto: x,y  @dx,dy  lunghezza  lunghezza<angolo
shortcuts-shift = Maiusc
shortcuts-shift-what = Tieni premuto: la linea a passi di 15°
shortcuts-drag-shape = Trascina una forma disegnata
shortcuts-drag-shape-what = Spostala, o le forme selezionate con essa; si aggancia, Maiusc tiene passi di 15°
shortcuts-orbit-drag = Trascina nella vista 3D
shortcuts-orbit-drag-what = Orbita; Maiusc+trascina sposta la vista
shortcuts-draw-arc = Disegna un arco
shortcuts-draw-slot = Disegna un'asola
shortcuts-draw-polygon = Disegna un poligono
shortcuts-offset = Offset delle forme selezionate
shortcuts-trim = Taglia forme disegnate
shortcuts-construction = Geometria di costruzione: per le prossime forme disegnate, o la selezione
shortcuts-group = Raggruppa la selezione
shortcuts-ungroup = Separa
shortcuts-draw-spline = Disegna una spline
shortcuts-mirror = Specchia rispetto a un asse
