# The Browser's Drawing folder: the project's DXFs with their layers, its pictures, texts
# and drawn shapes (crates/chipload-gui/src/app/sources.rs).

# The folder's name: everything that is drawn, a noun.
sources-drawing = Ritning
sources-drawing-hover = Ritningsfiler, bilder, texter och ritade former; högerklicka för att lägga till
sources-add-dxf = Lägg till DXF eller SVG…
sources-add-dxf-hover = En till detalj: en DXF eller SVG som placeras och uppdateras för sig
# "File > Import DXF" names a menu item.
sources-add-dxf-disabled-hover = Arkiv > Importera DXF eller SVG… startar ett projekt från en
sources-import-image = Importera bild…
sources-import-image-hover = Spåra en bild till former, för V-gravyr
sources-add-text = Lägg till text
sources-add-text-hover = Skriv en text och klicka sedan där den börjar
sources-no-shapes = Inga former än.
# The name of drawing files (DXF, SVG) in the file dialog's filter.
sources-dxf-filter = Ritningar (DXF, SVG)

# Rows of the folder. $file: the picture's file name; $text: what the text says.
sources-image-title = { $file } (bild { $id })
sources-text-title = { $text } (text { $id })
# Rows for the shapes drawn in the app, by kind.
sources-rectangles = Rektanglar
sources-circles = Cirklar
sources-polylines = Polylinjer
sources-other-paths = Övriga banor

sources-dxf-hover = Klick markerar hela filen: en operation gjord från den följer dess uppdateringar. Läge och skala visas i Egenskaper; högerklicka för mer
sources-image-hover = Klick markerar hela bilden: en operation gjord från den följer när den spåras om. Storlek och läge visas i Egenskaper; dubbelklicka för spårningsinställningar
sources-text-hover = Klick markerar hela texten: en operation gjord från den följer dess ändringar. Innehåll, typsnitt, storlek och läge finns i Egenskaper
sources-drawn-hover = Klick markerar formerna; Ctrl+klick lägger till dem
sources-layer-hover = Klick markerar detta lager i denna fil: en operation gjord från det fräser bara detta lager i filen

# Right-click menu items, verbs.
sources-select = Markera
sources-show = Visa
sources-hide = Dölj
sources-show-only-layer = Visa bara detta lager
sources-show-all-layers = Visa alla lager
sources-show-only-layer-hover = Bara lagren med detta namn visas, i varje DXF, bild, text och sorts ritad form (Alt+klick på ögat). Igen: alla lager visas. Dolda former fräses ändå.
sources-place = Placera…
sources-place-hover = Flytta, vrid eller skala denna ritningsfil, i dess egenskaper
sources-update-from-dxf = Uppdatera från en DXF eller SVG…
sources-update-from-path = Uppdatera från en sökväg…
sources-remove-dxf-hover = Ta bort denna ritningsfil och dess former
sources-trace-settings = Spårningsinställningar…
sources-trace-settings-hover = Tröskel, utjämning, konturer eller mittlinjer; storlek och läge finns i dess egenskaper
sources-remove-image-hover = Ta bort bilden och dess former
sources-remove-text-hover = Ta bort texten och dess bokstäver

# Followed by the project's problems, one per line.
sources-project-incomplete = Projektet är inte komplett:
# Followed by the error on its own line.
sources-remove-dxf-failed = Kunde inte ta bort ritningsfilen:
sources-explode = Bryt upp i former…
sources-explode-hover = Gör om denna fils former till ritade former som du kan ändra; kopplingen till filen försvinner
sources-explode-image-hover = Gör om de spårade formerna till ritade former som du kan ändra; bilden försvinner
sources-explode-text-hover = Gör om bokstäverna till ritade former som du kan ändra; orden kan inte redigeras längre
sources-explode-failed = Kunde inte bryta upp ritningsfilen:
sources-join-failed = Kunde inte foga ihop formerna:
sources-drawn-layer-hover = Klicka för att markera de här formerna; ögat döljer dem
sources-shape-hover = Klicka för att markera den; Ctrl+klick lägger till eller tar bort; högerklicka för att byta namn, kopiera eller radera
sources-rename = Byt namn…
sources-copy-shape = Kopiera
sources-delete-shape = Radera
sources-polygons = Polygoner
sources-splines = Splines
sources-ellipses = Ellipser

sources-contour-row = #{ $id }  { $state }
sources-contour-state = { $state ->
    [hole] hål
    [open] öppen
    [invalid] ogiltig
    [construction] hjälpgeometri
   *[outer] yttre
}
sources-contour-size = { $width } × { $height }
sources-contour-hover = Klick väljer bara den här konturen och visar den på ritytan; Ctrl+klick lägger till eller tar bort den, som på ritytan
sources-select-layer = Välj lager
