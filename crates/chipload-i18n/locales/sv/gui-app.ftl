# The main window: opening, importing, saving and exporting, parts, rest passes, the
# selection (crates/chipload-gui/src/app/mod.rs).

# The heading of the right-hand panel.
app-properties = Egenskaper

app-start-hint = Importera en DXF eller SVG (Ctrl+I) för att starta ett projekt, eller öppna ett (Ctrl+O).

app-cannot-open = Kan inte öppna { $file }:
app-project = Projekt: { $file }
app-old-schema = Filen har schemaversion { $version }; när du sparar skrivs version { $current }.

app-new-project = Nytt projekt.
# $what: a machine or tool from the user's library, e.g. machine "Router".
app-started-with = Startade med { $what }.
app-new-project-next = Rita former från menyn Rita, eller hämta in en ritning med Lägg till DXF eller SVG. Kontrollera skivan under uppspänningen, maskinen under Maskin och verktyget under Verktyg.
app-units-missing = { $file } anger inte vilka enheter den använder; välj mm eller tum.
app-px-missing = { $file } anger sin storlek bara i pixlar; välj dess pixlar per tum.
app-cannot-import = Kan inte importera { $file }:
app-new-project-from = Nytt projekt från { $file } ({ $shapes } former).
app-import-next = Markera konturer och välj sedan Ny konturfräsning eller Ny ficka. Kontrollera skivan under uppspänningen, maskinen under Maskin och verktyget under Verktyg.

# Followed by the list of problems.
app-project-incomplete = Projektet är inte komplett:
app-lost-geometry = Några operationer förlorade sin geometri: välj den igen
app-could-not-update-drawing = Kunde inte uppdatera ritningen:
app-could-not-add = Kunde inte lägga till { $file }:
app-could-not-move-drawing = Kunde inte flytta ritningen:

# The distance between a grid's cells; $dy and $gap carry their unit.
app-pitch-set = Delning { $dx } × { $dy } ({ $gap } mellanrum)
app-pitch-needs-plan = Kunde inte sätta delningen från ett mellanrum: detaljen måste planeras först.
app-instance-needs-plan = Kunde inte placera den nya instansen: detaljen måste planeras först.

app-deleted-part = { $count ->
    [0] Raderade detaljen { $name } (Ctrl+Z tar tillbaka den)
    [one] Raderade detaljen { $name } och dess operation (Ctrl+Z tar tillbaka den)
   *[other] Raderade detaljen { $name } och dess { $count } operationer (Ctrl+Z tar tillbaka den)
}
app-part-needed = Ett projekt behöver minst en detalj
app-board-surface-stays = Planfräsning av hela skivan hör till uppspänningen och ligger kvar först i den

# A rest pass clears what a larger tool left in a pocket.
app-could-not-add-rest-pass = Kunde inte lägga till restbearbetning: { $error }
app-could-not-add-floor-pass = Kunde inte lägga till ett bottenpass: { $error }
app-setup-refused = Kunde inte ändra uppspänningarna: { $error }
app-dowels-placed = Placerade styrhålen igen, fria från båda sidornas skär. Nollpunkten följde med första pinnen om den låg där.
app-setup-has-operations = Uppspänningen har detaljer med operationer: flytta dem till en annan uppspänning eller radera dem först.
app-exported-setup = Bara uppspänning ”{ $name }”: gör en annan uppspänning aktiv och exportera den också.
app-floor-no-endmill = Ingen pinnfräs i projektet eller i ditt verktygsbibliotek
app-rest-with-corners = Fickan har dogbone- eller T-bone-hörn, och restbearbetning kan ännu inte kombineras med dem. Hörnen når redan dit en restbearbetning skulle nå.
# $tool: a tool number such as T3.
app-rest-tool-missing = Verktyg { $tool } finns inte i projektet: ge fickan ett verktyg först.
app-rest-no-smaller = Ingen pinnfräs mindre än { $tool } ({ $diameter }) i projektet eller ditt verktygsbibliotek. Lägg till en under Verktyg och högerklicka sedan på fickan igen.
app-now-rest-pass = Operation { $op } är nu restbearbetning av operation { $parent }; den fräses efter den följd av fickor den hör till

app-generate-before-export = Beräkna (F5) innan du exporterar G-kod.
app-planning-then-export = Planerar alla detaljer och exporterar sedan
app-planning-part-then-export = Planerar detaljen { $name } och exporterar sedan
app-could-not-export = Kunde inte exportera { $path }:
app-dxf-exported = Skrev { $path }.
app-could-not-export-dxf = Ritningen exporterades inte:
app-sheet-failed = G-koden exporterades, men uppsättningsbladet { $path } kunde inte skrivas:
app-exported-n-files = Exporterade { $count } filer: byt verktyg och nollställ Z mellan dem, men behåll nollpunkten i X och Y.
app-sheet-for-operator = Uppsättningsblad för operatören: { $path }
app-exported-files = Exporterade { $count } filer bredvid { $path }
app-exported-files-sheet = Exporterade { $count } filer och uppsättningsbladet { $sheet } bredvid { $path }
app-exported = Exporterade { $path }
app-export-all-running = Beräknar och skriver varje uppspänning…
app-exported-all = Exporterade { $setups } uppspänningar, { $count } filer, bredvid { $path }
app-export-all-failed = Uppspänningarna kunde inte exporteras; inget skrevs
app-export-all-stopped = Exporten av alla uppspänningar avbröts oväntat; kanske skrevs inget
app-exported-sheet = Exporterade { $path } och uppsättningsbladet { $sheet }

app-cannot-save-yet = Projektet kan inte sparas än:
app-could-not-save = Kunde inte spara { $path }:
app-saved = Sparade { $path }

# What is selected on the canvas.
app-nothing-selected = Inget markerat.
# $count contours selected; $what says how (one of the texts below); $list their numbers.
app-selected = { $count } markerade ({ $what }): { $list }
app-selection-layer = lager { $layer }
app-selection-dxf = ritning { $id }
app-selection-image = bild { $id }
app-selection-model = modell { $id }
app-selection-text = text { $id }
# $source: one of the three texts above.
app-selection-left-out = { $source }, { $count } utelämnade
app-left-out-of-op = Utelämnad ur { $op }; Ctrl+klicka igen för att ta med den
app-back-in-op = Med i { $op } igen
app-selection-contours = konturer
# Open contours (not closed) are not cut.
app-open-not-cut = Öppna (fräses inte): { $list }

# File menu, for a project started without a drawing.
app-import-dxf-into-project = Importera DXF eller SVG till projektet…
app-import-dxf-into-project-path = Importera DXF eller SVG till projektet från sökväg…
# File menu, a new version of the project's drawing.
app-update-drawing-from-dxf = Uppdatera ritning från DXF eller SVG…
app-update-drawing-from-path = Uppdatera ritning från sökväg…

# The Nest window (docs/specs/nesting.md §7)
nest-menu = Nästla…
nest-menu-hover = Nästla…: varje instans av uppspänningens detaljer placeras på skivan så tätt det går, åtskilda av mellanrummet; först en förhandsvisning, i en dialog
nest-again = Nästla igen
nest-again-hover = Nästla uppspänningen igen med mellanrum, kant och vridningar från förra gången, utan dialog
nest-all = Nesta om alla uppspänningar
nest-all-hover = Nesta om alla skivor som en samling per ämne: den första fylls först, sedan nästa; det som inte får plats på någon hamnar på nya skivor. En skiva som blir tom behålls.
nest-all-disabled-hover = Kräver två eller fler uppspänningar som kan nestas (egen storlek, inte tvåsidiga eller i delar)
nest-all-running = Nestar om alla uppspänningar…
nest-title = Nästla: { $setup }
nest-title-one = Nästla
nest-board-follows = Skivan följer ritningen: nästlingen ger den den här storleken, med hörnet i ritningens origo.
nest-board = Skiva
nest-gap = Mellanrum
nest-gap-hover = Minsta avståndet mellan det två instanser fräser: en remsa skiva som håller plattan styv och flikarna kvar
nest-margin = Kant
nest-margin-hover = Platsen som lämnas vid skivans kant, för skruvar eller tvingar
nest-goal = Mål
nest-goal-hover = Vad nästlingen gör så litet som möjligt, sedan den placerat så mycket som möjligt
nest-goal-compact = Kompakt
nest-goal-compact-hover = Den minsta rutan kring delarna: ett block i nedre vänstra hörnet, resten av skivan ett L runt det
nest-goal-low = Håll toppen fri
nest-goal-low-hover = Delarna så lågt som möjligt, över hela bredden: en remsa överst lämnas fri
nest-goal-left = Håll högra sidan fri
nest-goal-left-hover = Delarna så långt till vänster som möjligt, över hela höjden: en remsa till höger lämnas fri
nest-part = Detalj
nest-count = Antal
nest-count-hover = Hur många gånger detaljen fräses: instanser läggs till eller tas bort först, aldrig själva detaljen
nest-turns = Vridning
nest-turns-none = Som den ligger
nest-turns-half = Halva varv
nest-turns-quarter = Kvarts varv
nest-turns-every-15 = Var 15:e grad
nest-running = Nästlar…
nest-stale = Inställningarna ändrade: Förhandsvisa för att se nästlingen
nest-apply = Verkställ
nest-preview = Förhandsvisa
nest-stopped-unexpectedly = Nästlingen stannade oväntat
