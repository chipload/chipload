# The operations being edited: names given to new operations, and the short description
# of what an operation cuts (crates/chipload-gui/src/editor.rs).

# The name of a duplicated operation.
editor-name-copy = { $name } (copia)

# What an operation cuts, shown in the operation list. The stock is the material block.
editor-summary-whole-stock = tutto il grezzo
# Where the shapes come from: a DXF file, a traced picture or a text, by number.
editor-summary-dxf = disegno { $id }
editor-summary-image = immagine { $id }
editor-summary-model = modello { $id }
editor-summary-text = testo { $id }
editor-summary-group = gruppo { $id }
# A drawing layer (user's name); the source is one of the three texts above.
editor-summary-layer = layer { $layer }
editor-summary-layer-of = layer { $layer } di { $source }
editor-summary-all-of = tutto { $source }
# Some of the source's shapes were left out of the operation.
editor-summary-left-out = { $source } tranne { $count } esclusi
editor-summary-not-in-drawing = forme non nel disegno
editor-summary-no-geometry = nessuna geometria

# What an operation still lacks, under its field and in the list of problems. "Use
# selection" is the button that gives the operation the selected shapes.
editor-choose-side = scegli il lato della contornatura (interno, esterno o sulla linea)
editor-no-geometry = nessuna geometria: seleziona i contorni, poi Usa selezione
editing-grouped-for-op = Il testo e le forme scelti insieme sono raggruppati come { $name }, così la lavorazione segue il testo quando cambia
editing-traced-with-others = Le forme ricalcate di un'immagine non possono essere lavorate insieme ad altre forme: seleziona solo l'immagine, o solo le altre forme
editing-group-refused = Impossibile raggruppare le forme per la lavorazione
editing-op-refused = La lavorazione non è stata aggiunta: il progetto non potrebbe essere salvato con le sue forme
