# Messages of the app services (crates/chipload-pipeline): problems found with the
# post-processor a project uses.

# $post is the post-processor's name, $units the G-code units the machine is set to, as
# written in the project file ("inch"). "units" is a key of the post's config file.
pipeline-post-units = postprocessorn { $post } skriver bara G-kod i mm (dess konfiguration har inte "{ $units }" under units)

## Planning notes

pipeline-drawing-outside-stock = Ritningen sträcker sig utanför ämnet
# $count is how many times the part is cut. $x0 and $y0 are numbers without their unit; $x1, $y1
# and $stock_y bring it; $stock_x is a number without it.
pipeline-copies-beyond-stock = De { $count } instanserna fräser X{ $x0 } till { $x1 }, Y{ $y0 } till { $y1 }, utanför ämnet ({ $stock_x } × { $stock_y }); kontrollera ämnet eller detaljens instanser.
# As pipeline-copies-beyond-stock, for one part of several; $part is its name.
pipeline-part-copies-beyond-stock = Detalj { $part }: de { $count } instanserna fräser X{ $x0 } till { $x1 }, Y{ $y0 } till { $y1 }, utanför ämnet ({ $stock_x } × { $stock_y }); kontrollera ämnet eller detaljens instanser.
# $label is an operation's label, $layer a layer's name, $sources where the layer's shapes
# come from (DXF and picture names, joined with pipeline-and).
pipeline-layer-clash = { $label }: lagret "{ $layer }" finns i { $sources }; operationen fräser alla. Begränsa den till ett (markera lagret under den DXF:en i bläddraren)
# Names joined: "a.dxf and b.dxf".
pipeline-and = { $list } och { $last }
# Where shapes come from: a DXF's or picture's name, or one without a name.
pipeline-source-named = { $name }
pipeline-source-dxf = DXF { $id }
pipeline-source-image = bild { $id }
pipeline-source-drawn = ritade former

## The time estimate (after planning and generating)

# A duration: "45 s", "12 min 30 s", "1 h 05 min". $minutes after hours has two digits.
pipeline-duration-seconds = { $seconds } s
pipeline-duration-minutes = { $minutes } min { $seconds } s
pipeline-duration-hours = { $hours } h { $minutes } min
# The durations are pipeline-duration-… texts; $changes is the number of tool changes.
pipeline-estimate = Uppskattad tid: { $total } (fräsning { $cutting }, snabbförflyttningar { $rapids }, spindel { $spindle }){ $changes ->
    [0] {""}
    [one] , plus { $changes } verktygsbyte
   *[other] , plus { $changes } verktygsbyten
}
# The lines under it start with spaces, written {"  "}: keep them, they indent the line.
# $name is the part's name.
pipeline-estimate-part = {"  "}Detalj { $number } ({ $name }): { $time }
pipeline-estimate-part-counted = {"  "}Detalj { $number } ({ $name }): { $time }; { $counts }
# $label is an operation's label.
pipeline-estimate-operation = {"  "}{ $label }: { $time }
# An operation under its part: indented deeper.
pipeline-estimate-part-operation = {"    "}{ $label }: { $time }
# One G-code file of a project written one file per tool.
pipeline-estimate-file = {"  "}Fil { $number }: { $time }
pipeline-counts = fräsning { $cutting }, nedgång { $plunging }, snabbförflyttningar { $rapids }, { $lifts ->
    [one] { $lifts } lyft
   *[other] { $lifts } lyft
}
pipeline-estimate-counts = {"  "}Totalt: { $counts }.
pipeline-estimate-operation-counted = {"  "}{ $label }: { $time }; { $counts }
pipeline-estimate-part-operation-counted = {"    "}{ $label }: { $time }; { $counts }
# $rate is a feed ("5000 mm/min").
pipeline-estimate-rapids-assumed = {"  "}Vid de programmerade matningarna (snabbförflyttningar med { $rate }, antaget: ange maskinens maxmatning för en bättre uppskattning); acceleration och hörn gör den verkliga tiden längre.
pipeline-estimate-rapids = {"  "}Vid de programmerade matningarna (snabbförflyttningar med maskinens maxmatning, { $rate }); acceleration och hörn gör den verkliga tiden längre.

## Chip load

pipeline-chip-load-title = Matning per tand (vid skärmatningen):
# $label is an operation's label, $load a pipeline-chip-load… text.
pipeline-chip-load-line = {"  "}{ $label }: { $load }
# $load brings its unit ("0.042 mm/tooth").
pipeline-chip-load = { $load }
pipeline-chip-load-no-flutes = ange verktygets antal skär för att se matningen per tand
pipeline-chip-load-no-rpm = ange verktygets spindelvarvtal för att se matningen per tand
pipeline-chip-load-no-tool = inget verktyg
# The hover text next to an operation's chip load. Tool diameters $small_tool (a number)
# and $large_tool (with its unit); chip loads $wood_low, $aluminium_low and
# $aluminium_high (numbers) and $wood_high (with its unit).
pipeline-chip-load-hint = Matning per tand: hur tjock spån varje skär tar, matning / (spindelvarvtal × antal skär). För tunn spån och verktyget gnider och blir varmt; för tjock och det kan gå av. Den beror på materialet, verktyget och maskinen; som en grov riktlinje tar trä och plast med { $small_tool }–{ $large_tool } verktyg ofta { $wood_low }–{ $wood_high }, aluminium { $aluminium_low }–{ $aluminium_high }. Kontrollera verktygstillverkarens värden.

## The drawing's facts (after importing)

# $units is "mm" or "inch", as the DXF gives them or the user chose them.
pipeline-report-units = Enheter: { $units } ({ $from ->
    [dxf] från DXF:en
    [svg] från SVG:en
   *[user] valda av dig
})
# Numbers without their unit, except $height, which brings it.
pipeline-report-extents = Utsträckning: X { $x0 } .. { $x1 }, Y { $y0 } .. { $y1 } ({ $width } x { $height })
# $items lists DXF entity types with their counts ("LINE 4, ARC 2").
pipeline-report-imported = Importerat: { $items }
pipeline-report-flattened = Plattat till 2D: { $items }
pipeline-report-ignored = Ignorerat: { $items }
pipeline-report-no-issues = Anmärkningar: inga
pipeline-report-issues = Anmärkningar ({ $count }):
# One issue of the import (a dxf-… text), indented.
pipeline-report-issue = {"  "}[{ $severity ->
    [warning] varning
   *[error] fel
}] { $issue }
pipeline-report-issue-on = { $issue } (kontur { $contour })
pipeline-report-contours = Konturer ({ $count }):
# A row of the contour table, in a fixed-width font: $id, $state and $layers are padded
# with spaces to line up. The coordinates are numbers without their unit.
pipeline-report-contour = {"  "}#{ $id } { $state } lager { $layers } X { $x0 } .. { $x1 }  Y { $y0 } .. { $y1 }
# A contour's state in the table: keep it short.
pipeline-report-contour-state = { $state ->
    [open] öppen
    [invalid] OGILTIG
    [hole] hål
   *[outer] yttre
}

## The G-code checker's findings (check-… texts), placed in the program

# A finding on a line of the program; $message is the finding.
pipeline-check-line = rad { $line }: { $message }
# A finding in one of several G-code files: $file is the file's number.
pipeline-check-file = fil { $file }: { $message }
# A finding on a line of one of several G-code files.
pipeline-check-file-line = fil { $file }, rad { $line }: { $message }

## Errors: a change or run the project refuses

# The independent checker refused the program; each finding follows on its own line.
pipeline-error-check-failed = G-kodkontrollen underkände programmet:
# One more finding (a pipeline-check-… text) on a line of its own, indented, after $list.
pipeline-error-check-finding =
    { $list }
    {"  "}{ $finding }
# Words of the command line or another library, kept as they are.
pipeline-text = { $text }

## Reports of changes to the drawing

# $x0 and $y0 are lengths without their unit, $x1 and $y1 with it; $width and $length the
# stock's size, the first without its unit.
pipeline-stock-fit = Ritningen (X{ $x0 } till { $x1 }, Y{ $y0 } till { $y1 }) sträcker sig utanför ämnet ({ $width } × { $length }); kontrollera uppspänningens ämne.

## Placing a DXF: moving, turning and scaling it

# $count is how many DXFs the project has, $dxfs their numbers and names ("1 part-a, 2 part-b").
pipeline-place-which-dxf = projektet har { $count } DXF:er ({ $dxfs }): ange vilken som ska placeras
pipeline-no-dxf = det finns ingen DXF { $id }
pipeline-place-nothing-imported = projektet har ingen importerad ritning att flytta
# What is placed, when the project has a single DXF (otherwise it is the DXF's name).
pipeline-place-the-drawing = den importerade ritningen
# $dx and $dy are numbers as typed, without a unit.
pipeline-place-cannot-move = kan inte flytta ritningen med ({ $dx }, { $dy })
pipeline-place-already-there = Ritningen är redan där; inget flyttades.
# $what is pipeline-place-the-drawing or a DXF's name; $degrees without its unit.
pipeline-place-turned = Vred { $what } { $degrees }° { $direction ->
    [ccw] moturs
   *[cw] medurs
}
pipeline-place-reset = Satte tillbaka { $what } där DXF:en har den
# $factor is a scale factor ("2", "0.5").
pipeline-place-scaled = Skalade { $what } ×{ $factor }
# $scaled is pipeline-place-scaled; $width is a length without its unit, $height with it.
pipeline-place-scaled-size = { $scaled } (nu { $width } × { $height })
# $dx is a length without its unit, $dy with it.
pipeline-place-moved = Flyttade { $what } med X{ $dx } Y{ $dy }
# $done is one of the texts above; $placement a pipeline-placement text.
pipeline-place-done = { $done }; den är nu { $placement }.
pipeline-place-moved-starts = { $count ->
    [one] Flyttade { $count } startpunkt med den.
   *[other] Flyttade { $count } startpunkter med den.
}
pipeline-place-moved-corners = Flyttade { $count } hörnval med den.
pipeline-place-moved-tabs = { $count ->
    [one] Flyttade { $count } handplacerad brygga med den.
   *[other] Flyttade { $count } handplacerade bryggor med den.
}
pipeline-place-drawn-stay = Former ritade i Chipload ligger kvar där de är.
pipeline-place-other-dxfs-stay = De andra DXF:erna ligger kvar där de är.
pipeline-place-work-zero-stays = Arbetsnollpunkten ligger kvar i punkten X{ $x }, Y{ $y }; kontrollera att den fortfarande är där du vill ha den.
pipeline-place-margin = marginalen måste vara 0 eller mer, fick { $got }
pipeline-place-stock-follows = ämnet är centrerat på ritningen och följer den, så att justera ritningen mot det ändrar ingenting: välj först en ämnesplacering vid ritningens origo
pipeline-cut-outline = Skärets kontur: { $width } × { $length } (X { $x0 } … { $x1 }, Y { $y0 } … { $y1 }, med verktyget): det minsta ämne som rymmer jobbet.
# $got is a number as typed, in degrees, without a unit.
pipeline-place-rotation = vridningen måste vara ett antal grader, fick { $got }
pipeline-place-scale = skalan måste vara ett tal större än 0, fick { $got }
# Scale factors: the result, and the smallest and largest allowed.
pipeline-place-scale-range = det skulle skala ritningen ×{ $factor } från DXF:en; den måste hålla sig mellan ×{ $min } och ×{ $max }
# $what is "width" or "height"; $got a length without its unit.
pipeline-place-size = { $what ->
    [height] höjden
   *[width] bredden
} måste vara större än 0, fick { $got }
pipeline-place-no-size = den importerade ritningen har ingen { $what ->
    [height] höjd
   *[width] bredd
} att skala
# How a DXF is placed: "scaled ×2, turned 90°, moved X12.000 Y-3.500 from the DXF".
pipeline-placement-as-dxf = som i DXF:en
pipeline-placement-from-dxf = { $parts } från DXF:en
pipeline-placement-and = { $list }, { $last }
pipeline-placement-scaled = skalad ×{ $factor }
pipeline-placement-turned = vriden { $degrees }°
# $dx and $dy are lengths without their unit.
pipeline-placement-moved = flyttad X{ $dx } Y{ $dy }
# After scaling: $within and $off are lengths, $factor the scale factor.
pipeline-scale-curves = { $count ->
    [one] { $count } form från splines eller ellipser approximerades
   *[other] { $count } former från splines eller ellipser approximerades
} inom { $within } i den tidigare storleken; skalade ×{ $factor } kan de avvika upp till { $off } från sina kurvor. Uppdatera från DXF:en för att approximera dem igen i den här storleken.
pipeline-scale-contours = Slutna konturer: { $was } före, { $now } nu; glapp sammanfogas inom { $within } i den nya storleken. Kontrollera importrapporten och operationernas urval.
# --units is an option of the command line.
pipeline-scale-units = Om DXF:ens enheter är fel, ange dem i stället vid uppdatering (--units), så att projektet sparar dem.

## Adding, updating and removing a DXF

# $file is the DXF's file, $id its number, $name its name in the project.
pipeline-dxf-added = Lade till { $file } som { $kind } { $id } "{ $name }": { $count } { $count ->
    [one] form
   *[other] former
}.
# $operations are operation numbers ("2, 5"); $name a DXF's name.
pipeline-dxf-pinned = { $count ->
    [one] Operation { $operations } fortsätter att bara fräsa { $name }: den nya DXF:en har också dess lager.
   *[other] Operationerna { $operations } fortsätter att bara fräsa { $name }: den nya DXF:en har också deras lager.
}
pipeline-dxf-removed = Tog bort { $kind } { $id } "{ $name }" och { $count ->
    [one] dess { $count } form
   *[other] dess { $count } former
}.
# $label is an operation's label; $shapes shape numbers ("S3, S4").
pipeline-dxf-shapes-gone = { $label }: formerna { $shapes } finns inte längre; välj dess geometri igen
pipeline-dxf-gone = { $label }: dess DXF finns inte längre; välj dess geometri igen
pipeline-dxf-updated = Uppdaterad från { $file }: { $unchanged } oförändrade, { $changed } ändrade, { $added } tillagda, { $removed } borttagna.
# $placement is a pipeline-placement text.
pipeline-dxf-placed-as-before = Placerad som tidigare: { $placement }.
pipeline-dxf-geometry-changed = { $label }: geometrin har ändrats (formerna { $shapes }); kontrollera dess verktygsbana
pipeline-dxf-layer-updated = { $label }: lagret { $layer } använder nu den uppdaterade ritningen; kontrollera dess verktygsbana

## Pictures and texts

# $number is an operation's number.
pipeline-left-out-found = Operation { $number }: { $count ->
    [one] dess { $count } utelämnade form hittades igen.
   *[other] dess { $count } utelämnade former hittades igen.
}
pipeline-left-out-lost = Operation { $number }: { $count } utelämnade { $count ->
    [one] form
   *[other] former
} hittades inte igen: välj formerna som ska utelämnas igen.
pipeline-no-image = det finns ingen bild { $id }
# $error is the PNG writer's own words.
pipeline-image-png-failed = när bilden skrevs: { $error }
# drawing.images is a place in the project file; $error the decoder's own words.
pipeline-image-unreadable = drawing.images: bilden för bild { $id } kan inte läsas: { $error }
# $file is the picture's file; $width a length without its unit, $height with it;
# $threshold a grey level (0–255); $picked "yes" when the threshold was picked from the
# picture; $lines "yes" for centre lines, "no" for outlines.
pipeline-image-traced = Spårade { $file } ({ $width } × { $height }, tröskel { $threshold }{ $picked ->
    [yes] , vald
   *[no] {""}
}): { $count } { $lines ->
    [yes] { $count ->
        [one] mittlinje
       *[other] mittlinjer
    }
   *[no] { $count ->
        [one] form
       *[other] former
    }
} på lager { $layer }.
pipeline-image-background = { $file } ({ $width } × { $height }): inte spårad, en bakgrund att rita över
pipeline-image-nothing-black = Inget är svart: ändra tröskeln, eller invertera om bilden är ljus på mörkt.
# $narrow is a length without its unit, $wide with it.
pipeline-image-strokes = Streck { $narrow } till { $wide } breda: fräs dem med följ bana.
pipeline-image-closed-lines = { $count ->
    [one] { $count } sluten linje: en konturfräsning eller ficka kan fräsa runt den, som runt vilken kontur som helst.
   *[other] { $count } slutna linjer: en konturfräsning eller ficka kan fräsa runt dem, som runt vilken kontur som helst.
}
pipeline-image-dots = { $count } { $count ->
    [one] prick för liten för en mittlinje utelämnad.
   *[other] prickar för små för en mittlinje utelämnade.
}
# $area is the smallest piece's area in mm², without its unit.
pipeline-image-specks = { $count } { $count ->
    [one] fläck mindre än { $area } mm² borttagen.
   *[other] fläckar mindre än { $area } mm² borttagna.
}
pipeline-image-black-at-border = Svart når bildens kant och sluts längs den; om det är bakgrunden, invertera.
pipeline-image-without-arcs = { $count ->
    [one] { $count } form behölls som linjer: dess bågar kom för nära en annan form.
   *[other] { $count } former behölls som linjer: deras bågar kom för nära en annan form.
}
pipeline-image-unsimplified = { $count } { $count ->
    [one] form behölls som spårad: utjämningen fick den att korsa sig.
   *[other] former behölls som spårade: utjämningen fick dem att korsa varandra.
}
pipeline-no-text = det finns ingen text { $id }
pipeline-no-group = det finns ingen grupp { $id }
pipeline-group-imported = form { $shape } hör till en DXF eller en bild, som håller ihop sina former: bara ritade former och texter kan grupperas
pipeline-group-no-name = en grupp behöver ett namn
pipeline-ungroup-cut-texts = operation { $op } skär gruppen ”{ $name }”, som har texter: välj först om operationens former, eller ta ut texterna ur gruppen
# $text is the text's first line in quotes; $error why (a toolpath-error text).
pipeline-text-join-failed = { $text }: kunde inte sammanfoga bokstävernas överlappande konturer: { $error }
pipeline-text-arc-long = rad { $line } av { $text } är längre än sin cirkel ({ $round } runt): gör radien större, eller texten mindre
pipeline-text-arc-centre = rad { $line } av { $text } skulle nå sin cirkels mitt: gör radien större
pipeline-text-along-long = rad { $line } av { $text } är { $length } lång, längre än formen den följer ({ $shape } där): gör texten mindre, eller flytta den längs formen
pipeline-text-along-offset = rad { $line } av { $text } ligger { $offset } från formen den följer, och då blir ingen linje kvar där formen böjer skarpare: minska avståndet eller radavståndet
pipeline-text-along-tight = Rad { $line } av { $text } går runt en böj som är snävare än bokstäverna är höga (radie { $radius }): bokstäverna trängs ihop där och kan gå in i varandra.
pipeline-text-along-stays = { $text } behåller sina bokstäver där de är; den kan inte följa sin form: { $why }
pipeline-text-along-let-go = { $text } följer inte längre form { $shape }, som är borta: den skrivs rak där den var.
pipeline-shape-followed = det går texter längs form { $id } ({ $texts }): lägg till --straighten-texts för att skriva dem raka där de är och sedan ta bort den
pipeline-text-font-missing = Typsnittet ”{ $font }” finns inte på den här datorn. { $text } behåller sina bokstäver och fräses som de är; för att ändra ord eller storlek, välj ett annat typsnitt.
pipeline-text-no-font = Det finns inget typsnitt ”{ $font }” på den här datorn. Inbyggda: { $fonts }; `chipload text fonts` listar även datorns.
pipeline-text-moved = Flyttade { $text }: { $count } { $count ->
    [one] bokstav
   *[other] bokstäver
} som de är (typsnittet finns inte på den här datorn)
# $text is the text's first line in quotes; $height its height; $width the box's width
# without its unit, $tall its height with it.
pipeline-text-wrote = Skrev { $text } i { $font }, { $height } hög ({ $width } × { $tall }): { $count } { $count ->
    [one] form
   *[other] former
} på lager { $layer }.
# $missing are the characters the font has no letter for.
pipeline-text-missing = { $font } har ingen bokstav för "{ $missing }": utelämnad.
pipeline-text-missing-arabic = { $font } har inga arabiska bokstäver: ”{ $missing }” utelämnat. Välj Noto Naskh Arabic eller Noto Kufi Arabic.
pipeline-text-dropped = { $count } { $count ->
    [one] kontur för liten att fräsa utelämnad.
   *[other] konturer för små att fräsa utelämnade.
}

## Errors: operations and tools

# `tool use` is a command of the command line: keep it as written.
pipeline-no-tool-use = projektet har inget verktyg { $tool }; kopiera in ett från ditt bibliotek med `tool use`
pipeline-no-tool = projektet har inget verktyg { $tool }
# $number is the operation's number as listed, $count how many the project has.
pipeline-no-operation = det finns ingen operation { $number }; projektet har { $count }
pipeline-name-copy = { $name } (kopia)
pipeline-op-move-same = operation { $number } är redan där
pipeline-op-board-surface = planfräsning av hela skivan hör till uppspänningen och ligger kvar först i den
pipeline-tab-no-ring = operation { $number } har ingen kontur inom en verktygsdiameter från { $at }; `chipload op tabs` listar dess bryggor
pipeline-tab-none-there = operation { $number } har ingen brygga inom en verktygsdiameter från { $at }; `chipload op tabs` listar dess bryggor
pipeline-tab-no-tabs = operation { $number } har inga bryggor: bara en konturfräsning med bryggor har några att placera
pipeline-corner-none-there = operation { $number } har inget hörn vid { $at }; `chipload op corners` listar dess hörn
pipeline-corner-not-profile-or-pocket = operation { $number } har inga hörn att välja: bara konturfräsningar och fickor har dogbones
pipeline-no-setup = ingen uppspänning { $id } i projektet
pipeline-setup-name-empty = en uppspänning behöver ett namn
pipeline-last-setup = ett projekt behöver minst en uppspänning
pipeline-setup-not-a-back = uppspänning { $id } är inte baksidan av någon annan: ange --back-of först
pipeline-back-text = { $label } fräser texten { $text } på baksidan: den läses rätt från framsidan, där den är ritad, så på baksidan läses den spegelvänd. För att den ska läsas rätt där, bryt upp den (text explode) och spegla dess former (shape mirror)
pipeline-mirrored-text = Delen { $part } är spegelvänd: dess text { $text } läses baklänges på skivan, och rätt när stycket vänds med framsidan nedåt
pipeline-surface-over-pins = { $label } planfräser baksidan över styrpinnarna, { $depth } djupt: sätt pinnarna minst { $depth } under baksidan, annars träffar fräsen dem
pipeline-dowels-there = framsidan har redan styrhål: operation { $number }
pipeline-dowels-none = framsidan har inga styrhål att ta bort
pipeline-dowels-not-two = styrhålsoperationen skär { $count } styrhålscirklar, och att placera dem igen kräver dess två: ta bort dem och lägg till dem igen
pipeline-dowels-missing = { $back } läggs tillbaka med styrpinnar, och { $front } har inga styrhål för dem: lägg till dem, eller lägg tillbaka mot ett anslagshörn
pipeline-dowels-no-shapes = det finns inga former på skivan att lägga styrhålen utanför
pipeline-dowels-tight = bara { $room } mellan skären och skivans kant på vändaxeln, och ett styrhål behöver { $needed }: hålen görs där ändå; flytta dem, eller gör skivan större eller styrpinnarna mindre, om det inte passar
pipeline-dowels-broken = fräser in i ett styrhål efter att det är gjort, så styrpinnen sitter inte fast: flytta hålet längs vändaxeln, bort från fräsningarna
pipeline-name-dowels = Styrhål
pipeline-setup-has-parts = uppspänning { $name } har { $count } del(ar); flytta dem till en annan uppspänning först, eller ta bort dem med den
pipeline-no-setup-cut = ingen uppspänning är på och har något att fräsa
pipeline-not-a-pocket = operation { $number } är inte en ficka; bara fickor kan restbearbetas
# $reason is one of the pipeline-rest-… texts.
pipeline-operation-refused = operation { $number }: { $reason }
pipeline-rest-dogbones = den har dogbones, och dogbones och restbearbetning kan inte kombineras än; dogbone-hörn behöver ingen restbearbetning
pipeline-rest-not-endmill = verktyg { $tool } är inte en pinnfräs
pipeline-not-a-vcarve = operation { $number } är inte en V-gravyr; bara V-gravyrer har ett bottenpass
pipeline-not-a-relief = operation { $number } är inte en relief; bara reliefer har ett grovpass
pipeline-floor-not-endmill = verktyg { $tool } är inte en pinnfräs; ett bottenpass fräser med en
pipeline-rest-before-not-endmill = verktyg { $tool } före den är inte en pinnfräs
pipeline-rest-not-smaller = verktyg { $tool } ({ $diameter }) är inte mindre än verktyg { $before } ({ $before_diameter }) före den
# $dxfs lists the project's DXFs by number and name ("1 part-a, 2 part-b").
pipeline-update-which-dxf = projektet har { $count } DXF:er ({ $dxfs }): ange vilken som ska uppdateras
# `tool use` is a command of the command line: keep it as written.
pipeline-surface-no-endmill = projektet har ingen pinnfräs: en planfräsning behöver en (kopiera in en med `tool use`)
pipeline-setup-no-parts = Uppspänningen har ingen detalj att lägga planfräsningen i: lägg först till en detalj
# $type is the tool's type as written in the project file (drill, vbit).
pipeline-surface-not-endmill = verktyg { $tool } är av typen { $type }; en planfräsning behöver en pinnfräs

## Errors: drawn shapes

pipeline-shape-not-drawable = bara cirklar, rektanglar och polylinjer kan ritas
# $kind is the shape's kind as written in the project file (circle, rectangle, polyline).
pipeline-shape-kind = formen { $id } är av typen { $kind }; dess typ kan inte ändras
pipeline-no-shapes-given = inga former angivna
pipeline-shape-twice = formen { $id } är angiven två gånger
pipeline-no-shape = det finns ingen form { $id }
pipeline-shape-imported-copy = formen { $id } importerades från DXF:en; bara ritade former kan kopieras eller speglas
pipeline-shapes-no-extent = formerna har ingen utsträckning
pipeline-shapes-no-item = formbiblioteket har ingen ”{ $name }”
pipeline-shapes-file-empty = ”{ $name }” har inga former
pipeline-shapes-nothing-to-save = markera former eller texter att spara
pipeline-shapes-exists = formbiblioteket har redan ”{ $name }”
pipeline-shapes-flat = formerna har ingen bredd eller höjd att skala till
pipeline-shapes-group-exists = formbiblioteket har redan en grupp ”{ $name }”
pipeline-shapes-no-group = formbiblioteket har ingen grupp ”{ $name }”
pipeline-shapes-group-not-empty = gruppen ”{ $name }” är inte tom: flytta eller ta bort det som finns i den först
pipeline-shapes-file-error = { $path }: { $error }
pipeline-shape-imported-transform = form { $id } är inte en ritad form: bara ritade former kan flyttas, vridas eller skalas (bryt upp dess DXF först)
pipeline-reference-points = de två punkterna ligger för nära varandra för att mäta en längd mellan dem
pipeline-reference-length = den nya längden måste vara större än 0, fick { $got }
pipeline-stretch-size = storleken måste vara större än 0, fick { $got }
pipeline-stretch-flat = formerna har ingen utsträckning åt det hållet att sträcka
pipeline-construction-imported = formen { $id } är ingen ritad form: bara ritade former kan vara hjälpgeometri (bryt upp dess DXF först)
pipeline-construction-used = { $label } anger hjälpgeometri, som aldrig fräses: den kan inte köras förrän den bearbetar andra former.
pipeline-transform-not-numbers = flytten, vridningen och mittpunkten måste vara tal
pipeline-shapes-copy-imported = bara ritade former kan kopieras, inte importerade
# "Update drawing from DXF" is the command in the app's File menu.
pipeline-shape-imported-change = formen { $id } importerades från DXF:en och kan inte ändras här; ändra ritningen och använd Uppdatera ritning från DXF

## Errors: parts and instances

pipeline-no-part = Det finns ingen detalj { $id } i projektet
# $id is an instance's number in the part (2 on).
pipeline-no-instance = Detaljen "{ $part }" har ingen instans { $id }
pipeline-part-name-empty = En detalj måste ha ett namn
pipeline-part-name-taken = En annan detalj heter "{ $name }"
pipeline-last-part = Ett projekt behöver minst en detalj: det här är den sista
pipeline-part-has-operations = Detaljen { $name } har { $count ->
    [one] { $count } operation
   *[other] { $count } operationer
}: flytta dem till en annan detalj först, eller ta bort dem tillsammans med den
pipeline-part-no-operation = Det finns ingen operation { $number } i projektet
pipeline-part-cuts-nothing = Detaljen fräser ingenting
pipeline-copies-gap = Mellanrummet måste vara 0 eller mer, fick { $got }

## Errors: the simulation

# $min is a length without its unit, $max and $got with it.
pipeline-simulate-cell-size = cellstorleken måste vara mellan { $min } och { $max }, fick { $got }
# $cell is the size of one cell, a length.
pipeline-simulate-too-many-cells = en cell på { $cell } ger { $cells } celler för det här ämnet, fler än { $most }; använd en större cell
pipeline-simulate-stock-too-large = ämnet är för stort för att simulera med celler på { $cell } (fler än { $most } celler)
# $error is the PNG encoder's own words.
pipeline-simulate-png = PNG: { $error }

## Post-processors

pipeline-post-no-settings = ingen inställningsmapp, alltså ingen postprocessor "{ $name }"
pipeline-post-no-folder = Ingen postprocessor "{ $name }": den är inte inbyggd, och det finns ingen posts-mapp
# Why a project's copy of a user post can't be compared with its file.
pipeline-post-no-posts-folder = ingen posts-mapp
# What a post-processor is, one line each (Settings, Library). $name, $extension,
# the paths and the units (mm, inch) and modes (files, program) are written as in its file.
pipeline-post-name = Namn: { $name }
pipeline-post-controllers = För: { $controllers }
pipeline-post-builtin = Inbyggd
pipeline-post-yours = Din egen
pipeline-post-settings = Inställningar: { $path }
pipeline-post-template = Mall: { $path }
pipeline-post-extension = Filändelse: { $extension }
pipeline-post-decimals = Decimaler: { $mm } (mm), { $inch } (inch)
pipeline-post-units-list = G-kodens enheter: { $units }
pipeline-post-arcs = Bågar: { $arcs ->
    [arcs] G2/G3
   *[lines] som korta linjer (G1)
}
pipeline-post-tool-changes = Flera verktyg: { $modes }
# $seconds is a time in seconds, without its unit.
pipeline-post-dwell = Spindelns väntetid: { $seconds } s
pipeline-post-no-dwell = Spindelns väntetid: ingen

## The tool library and machine profiles

# $error is why the library file couldn't be read (a job-library-error text).
pipeline-library-defaults = { $error } (använder inbyggda standardvärden)
pipeline-library-no-profile = det finns ingen maskinprofil som heter "{ $name }"
# What a new project started with. $how is "profile" (asked for) or "default".
pipeline-library-machine = maskin: { $name } ({ $how ->
    [default] standardprofil
   *[profile] profil
})
pipeline-library-tool = verktyg { $tool }: { $name } (standardverktyg)
pipeline-library-material = material: { $name } (standardmaterial)
pipeline-library-thickness = ämnets tjocklek: { $thickness } (standard)
pipeline-library-no-tool = det finns inget verktyg som heter "{ $name }" i verktygsbiblioteket
# What a new project started with, as chosen in the new project dialog or on the command line.
pipeline-start-tool = verktyg { $tool }: { $name }
pipeline-start-no-tools = inga verktyg: lägg till ett under Verktyg innan du genererar
pipeline-start-material = material: { $name }
pipeline-start-thickness = ämnets tjocklek: { $thickness }
pipeline-start-board-fit = skiva: anpassad runt ritningen, { $margin } marginal
pipeline-start-board-size = skiva: { $x } × { $y }, centrerad på ritningen
# $where is "top" or "bottom".
pipeline-start-z-zero = Z-nollpunkt: { $where ->
    [bottom] offerskivan (skivans undersida)
   *[top] skivans ovansida
}
# $error is why the post can't be used (a post-error text).
pipeline-library-post-unusable = postprocessor "{ $name }": { $error }
pipeline-library-unknown-post = Maskinen "{ $name }": den här Chipload har ingen postprocessor "{ $post }"; projekt som använder den kan inte göra G-kod förrän den har det
pipeline-material-chosen = Material: { $name }
pipeline-material-none = Materialet { $name } är inte längre valt; matningarna förblir som de är
pipeline-material-op-set = Operation { $op } ({ $name }): matningar från { $material }
pipeline-material-tool-speed = Verktyg { $tool } går på { $rpm } rpm, som { $material } anger
pipeline-material-op-kept = Operation { $op } ({ $name }): verktyg { $tool } har inga värden för { $material }; dess matningar ändras inte
pipeline-material-tool-not-in-library = Verktyg { $tool } finns inte i ditt verktygsbibliotek: spara det där först (tool save), sedan kan dess värden sparas i ett material

## Recovery copies

# $reason is the operating system's words, or the text below.
pipeline-recovery-io = Kan inte skriva återställningskopian { $path }: { $reason }
pipeline-recovery-locked = redan låst

## Dragging a picture's or text's box

pipeline-box-turn-centre = vridhandtaget ligger på centrum
pipeline-box-no-size = ramen har ingen storlek
# $min is the smallest size, a length.
pipeline-box-too-small = den kan inte vara mindre än { $min }
pipeline-box-no-corner = en ram har inget hörn { $corner }

## G-code files

# One of several G-code files: $name is its file name, $operations the numbers of the
# operations it cuts ("1, 3").
pipeline-gcode-file = { $name } (verktyg { $tool }, operationerna { $operations })

## Explode a DXF, join close ends (docs/specs/explode-and-join.md)

pipeline-dxf-exploded = Bröt upp { $kind } { $id } "{ $name }" i { $count } ritade { $count ->
    [one] form
   *[other] former
}. Projektet känner inte längre till { $kind }-filen.
# $shapes shape numbers ("S3, S4"); $tolerance a length.
pipeline-explode-split = { $count ->
    [one] Form { $shapes } bestod av delar som inte möts: varje del är nu en egen form.
   *[other] Formerna { $shapes } bestod av delar som inte möts: varje del är nu en egen form.
}
pipeline-explode-circle-start = { $count ->
    [one] Cirkel { $shapes } börjar nu i sin högra punkt, moturs, som ritade cirklar gör: fräsningen kan börja på ett annat ställe på den.
   *[other] Cirklarna { $shapes } börjar nu i sina högra punkter, moturs, som ritade cirklar gör: fräsningen kan börja på ett annat ställe på dem.
}
pipeline-explode-dropped = { $count ->
    [one] Form { $shapes } hade bara segment kortare än { $tolerance } och är borta.
   *[other] Formerna { $shapes } hade bara segment kortare än { $tolerance } och är borta.
}
pipeline-explode-twins = { $count ->
    [one] Form { $shapes } var ritad två gånger, ovanpå en annan på sitt lager, och är borta.
   *[other] Formerna { $shapes } var ritade två gånger, ovanpå andra på sina lager, och är borta.
}
# $label is an operation's label.
pipeline-explode-selects = { $label } markerar nu formerna { $shapes }.
pipeline-explode-no-dxf = projektet har ingen DXF att bryta upp
pipeline-explode-which-dxf = projektet har { $count } DXF:er ({ $dxfs }): ange vilken som ska brytas upp
pipeline-image-exploded = Bröt upp bild { $id } "{ $name }" i { $count } ritade { $count ->
    [one] form
   *[other] former
}. Bilden finns inte längre i projektet: den kan inte spåras om.
pipeline-text-exploded = Bröt upp text { $id } { $name } i { $count } ritade { $count ->
    [one] form
   *[other] former
}. Dess ord kan inte redigeras längre.
pipeline-explode-no-image = projektet har ingen bild att bryta upp
pipeline-explode-background = bild { $id } är en bakgrund, inte spårad: den har inga former att lösa upp
pipeline-explode-which-image = projektet har { $count } bilder ({ $images }): ange vilken som ska brytas upp
pipeline-explode-no-text = projektet har ingen text att bryta upp
pipeline-explode-which-text = projektet har { $count } texter ({ $texts }): ange vilken som ska brytas upp
pipeline-join-gap-range = Glappet måste vara { $least } till { $most }, fick { $got }.
pipeline-join-imported = Form S{ $id } kommer från en DXF: bryt upp DXF:en först.
pipeline-join-none = Inga ändar fogades ihop (glapp { $gap }).
pipeline-joined = Fogade ihop { $pieces } former till { $count }, varav { $closed } slutna; största glappet som slöts var { $widest }.
pipeline-joined-touching = Fogade ihop { $pieces } former till { $count }, varav { $closed } slutna; deras ändar möttes.
pipeline-join-open = { $count } { $count ->
    [one] ände förblir öppen
   *[other] ändar förblir öppna
}.
# $at a point, $nearest a length.
pipeline-join-open-end = Änden vid { $at }: närmaste andra ände ligger { $nearest } bort.
pipeline-join-open-alone = Änden vid { $at }: ingen annan ände på dess lager.
pipeline-join-branch = Tre eller fler ändar möts vid { $at }: inte ihopfogade där.
pipeline-join-converted = { $count ->
    [one] Splinen { $ids } kom med som de linjer och bågar den skärs med.
   *[other] Splinerna { $ids } kom med som de linjer och bågar de skärs med.
}
pipeline-join-curve-moved = Kurvan flyttade sig upp till { $moved } nära skarvarna: en spline genom samma punkter är jämn där de möttes. Ctrl+Z ångrar det.
pipeline-edit-imported = S{ $id } kommer från en DXF, en bild eller en text: lös upp DXF:en, eller rita formen, för att ändra den
pipeline-offset-distance = förskjutningen måste vara större än 0, fick { $got }
pipeline-offset-vanishes = ingenting av S{ $id } finns kvar { $distance } innanför
pipeline-offset-side = S{ $id } är { $closed ->
    [closed] sluten: förskjut den utåt eller inåt
   *[open] öppen: förskjut den åt vänster eller höger
}
pipeline-offset-failed = S{ $id } kunde inte förskjutas: { $why }
pipeline-new-shapes-cut = { $count ->
    [one] Den nya formen ligger
   *[other] De { $count } nya formerna ligger
} på lagret { $layer }, som { $ops ->
    [one] operation { $operations } skär
   *[other] operationerna { $operations } skär
}.
pipeline-corner-none = S{ $id } har inga hörn att runda eller fasa
pipeline-corner-not = hörn { $corner } på S{ $id } ligger inte mellan två raka sidor
pipeline-corner-straight = S{ $id } går rakt fram vid { $corner }: där finns inget hörn
pipeline-corner-too-large = det är för stort för sidorna på S{ $id }: högst { $most }
pipeline-cove-too-large = hålkälen är för stor för sidorna på S{ $id }: högst { $most } djup
pipeline-cove-beside-arc = hörn { $corner } på S{ $id } ligger intill en båge: en hålkäl behöver två raka sidor
pipeline-corner-size = radien eller avståndet måste vara större än 0
pipeline-between-same = välj två olika former att foga ihop
pipeline-between-kind = S{ $id } är ingen öppen ritad polylinje, linje eller båge: bara sådana fogas till en annan form med en rundning eller fas
pipeline-between-cove = en hålkäl (en negativ radie) görs i ett hörn av en form: mellan två former, ange en radie på 0 eller mer
pipeline-between-none = ingen rundning på { $radius } får plats mellan S{ $a } och S{ $b } på delarna som behålls
pipeline-between-too-large = ingen rundning på { $radius } får plats mellan S{ $a } och S{ $b } på delarna som behålls: högst { $most }
pipeline-between-chamfer-large = en fas på { $distance } behöver mer av S{ $a } eller S{ $b } än delarna som behålls har
pipeline-between-parallel = S{ $a } och S{ $b } är parallella där de valdes: det finns inget hörn mellan dem
pipeline-between-middle = rundningen skulle behöva en mittre sida av S{ $id } längre; bara en ändsida förlängs
pipeline-between-turn = bågen på S{ $id } skulle behöva växa ett helt varv
pipeline-between-chamfer-arc = en fas mellan former fogar ihop två linjer, och den valda sidan på S{ $id } är en båge
pipeline-between-keep = ange --keep två gånger: en punkt nära den del av varje form som ska behållas
pipeline-trim-nothing-crosses = inget korsar S{ $id } där (en sluten form behöver två korsningar): ta bort den i stället
pipeline-trim-everything = att klippa S{ $id } där skulle inte lämna något kvar: ta bort den i stället
pipeline-extend-not-straight = bara en rak ände av S{ $id } kan förlängas
pipeline-extend-nothing-ahead = ingenting ligger framför den änden av S{ $id }
pipeline-extend-closed = S{ $id } är sluten: den har ingen ände att förlänga
pipeline-break-at-end = det är en ände av S{ $id }: det finns inget att bryta
pipeline-segment-not-polyline = S{ $id } är ingen polylinje: gör om den först (högerklicka, Gör om till polylinje)
pipeline-segment-none = S{ $id } har { $count } segment, inte segment { $segment }
pipeline-segment-only = S{ $id } har bara ett segment: ta bort formen i stället
pipeline-segment-new-piece = S{ $new } är den nya biten av S{ $id }: lägg till den i operationerna som nämner S{ $id }, så att den också fräses
pipeline-combine-two = det behövs två former eller fler för att kombinera
pipeline-combine-open = S{ $id } är öppen: bara slutna former kan kombineras
pipeline-combine-empty = { $op ->
    [subtract] ingenting av S{ $id } blir kvar: de andra formerna täcker hela den
   *[other] formerna har ingen del gemensam: ingenting blir kvar
}
pipeline-combine-failed = formerna kunde inte kombineras: { $why }
pipeline-array-count = en matris har 2 till { $most } former inklusive originalet, fick { $got }
pipeline-array-spacing = kopiorna skulle hamna på varandra: ange ett avstånd skilt från 0 där det finns mer än en kolumn eller rad
pipeline-array-angle = vinkeln måste vara större än 0 och högst 360 grader, fick { $got }
pipeline-align-two = det behövs två former eller fler för att justera, eller ämnet att justera mot
pipeline-distribute-three = det behövs tre former eller fler för att fördela
pipeline-shape-gone = S{ $id } finns inte längre: { $ops ->
    [one] operation { $operations } använde den; välj dess geometri igen
   *[other] operationerna { $operations } använde den; välj deras geometri igen
}.

## DXF export (docs/specs/dxf-export.md)

pipeline-export-nothing = det finns inget att exportera: inga former visas där
pipeline-export-no-layer = ritningen har inget lager { $layer }
pipeline-export-unverified = DXF-filen skrevs inte: S{ $id } lästes inte tillbaka likadan ({ $why })
pipeline-export-summary = { $count ->
    [one] 1 objekt
   *[other] { $count } objekt
} på { $layers ->
    [one] 1 lager
   *[other] { $layers } lager
}, i { $units ->
    [inch] tum
   *[mm] mm
}.
pipeline-export-renamed = Lagret { $from } heter { $to } i DXF-filen: ett DXF-lagernamn kan inte innehålla vissa av dess tecken.

# Frames (docs/specs/shape-library.md §3)
pipeline-frame-borders = en ram har högst { $most } kantlinjer, fick { $got }
pipeline-frame-gap = avståndet mellan kantlinjerna måste vara större än 0, fick { $got }
pipeline-frame-margin = marginalen måste vara 0 eller mer, fick { $got }
pipeline-frame-nothing = det finns inget att rama in: ingen av de formerna finns i ritningen
pipeline-frame-size = en rams bredd och höjd måste vara större än 0
pipeline-frame-r = hörnstorleken för den här ramen är högst { $largest }
pipeline-frame-no-fit = ingen ram av det här slaget får plats runt de formerna
pipeline-frame-borders-fit = { $count ->
    [one] en kantlinje { $gap } innanför får inte plats i den här ramen
   *[other] { $count } kantlinjer { $gap } isär får inte plats i den här ramen
}
pipeline-frame-border-width = en kants spårbredd måste vara 0 eller mer, fick { $got }
pipeline-frame-double-width = en dubbel kant behöver sin spårbredd: dess två linjer ligger dubbelt så långt isär
pipeline-frame-border-corners = bara en rektangulär rams kanter kan ha egna hörn
pipeline-frame-edited = Ramen S{ $id } ändrades för hand och följer inte längre det den går runt.
pipeline-frame-lost = Ramen S{ $id } förlorade sin form S{ $shape } och följer inte längre det den går runt.
pipeline-frame-follows-nothing = Det ramen S{ $id } gick runt finns inte längre; den stannar där den är och följer ingenting.
pipeline-frame-follows-not = Ramen S{ $id } kan inte ritas om runt det den går runt ({ $why }); den stannar som den var och följer ingenting.
pipeline-frame-not-live = form { $id } hör inte till en ram som följer det den går runt
pipeline-frame-size-follows = ramen S{ $id } får sin storlek av det den går runt: ändra dess marginal i stället
pipeline-library-converted = Ditt bibliotek uppdaterades: materialens värden finns nu i verktygens skärdata (de gamla filerna sparas som .bak).

# Names of new operations, numbered per kind; the user can rename them. A profile cuts
# along a contour, a pocket clears the area inside it, a V-carve cuts with a V-shaped bit,
# a follow path runs the tool along the line itself, holes are drilled or bored, a
# surface faces the whole stock flat (crates/chipload-pipeline/src/new_ops.rs).
pipeline-name-profile = Konturfräsning { $number }
pipeline-name-pocket = Ficka { $number }
pipeline-name-vcarve = V-gravyr { $number }
pipeline-name-path = Följ bana { $number }
pipeline-name-chamfer = Fas { $number }
pipeline-name-flute = Räffla { $number }
pipeline-name-pattern = Mönster { $number }
pipeline-name-prism = Prisma { $number }
pipeline-name-moulding = Profil { $number }
pipeline-name-holes = Hål { $number }
pipeline-name-surface = Planfräsning { $number }
pipeline-name-relief = Relief { $number }
pipeline-name-inlay-pocket = Inläggningsficka
pipeline-name-inlay-plug = Inläggningsplugg
pipeline-name-sign-letters = Bokstäver
pipeline-name-sign-carving = Snideri
pipeline-name-sign-background = Bakgrund
pipeline-name-sign-borders = Kanter
pipeline-name-sign-edge = Kantfas
pipeline-name-sign-cut-out = Utskärning
pipeline-name-sign = Skylt
pipeline-sign-raised-imported = en upphöjd skylt runt en bilds eller en DXF:s former går inte att göra än: dess bakgrundsficka behöver dem i skyltens grupp, som bara tar ritade former och texter
pipeline-sign-round-oval = runda ord hör till den runda ramen, med nya ord: välj den ovala ramen
pipeline-sign-size = en skylts storlek måste vara större än 0 åt båda hållen, fick { $width } × { $height }
pipeline-sign-size-small = orden får inte plats på en skylt på { $width } × { $height }, inte ens 1 mm höga: gör den större, eller ta bort ramar eller marginal
pipeline-sign-round-size = runda ord behöver en rund ram: ange samma bredd och höjd
pipeline-sign-single-line-style = ett enkellinjetypsnitt graveras längs sina streck: välj stilen graverad, eller ett konturtypsnitt för en upphöjd eller inlagd skylt
pipeline-sign-engrave-depth = gravyrdjupet måste vara större än 0, fick { $got }
pipeline-sign-list-empty = listan har inga skyltar: en skylt per rad
pipeline-sign-list-long = listan har { $count } skyltar; högst { $most } åt gången
pipeline-sign-list-gap = avståndet mellan skyltarna måste vara 0 eller mer, fick { $got }
pipeline-sign-list-inlay = en lista med skyltar graveras eller görs upphöjda; inlagda skyltar görs en i taget, varje plugg i en egen skiva
pipeline-sign-list-board = { $count } skyltar behöver en skiva på { $width } × { $height }: anpassa skivan runt skyltarna eller gör den större
pipeline-sign-list-layer-letters = { $name } bokstäver
pipeline-sign-list-layer-borders = { $name } ramar
pipeline-sign-list-layer-outline = { $name } kontur
pipeline-sign-words = en skylt behöver några ord
pipeline-sign-vbit = verktyg { $tool } är ingen V-fräs med sin vinkel: en skylts bokstäver och spår skärs med en
pipeline-sign-end-mill = verktyg { $tool } är ingen pinnfräs: en skylt skärs ut med en
pipeline-sign-border-width = en skylts kanter behöver sin spårbredd, mer än 0, fick { $got }
pipeline-sign-raised-border = en upphöjd skylt behöver en kant: bakgrunden fräses ur innanför den innersta
pipeline-sign-relief = bakgrundens djup måste vara mer än 0, fick { $got }
pipeline-sign-edge = kantfasens bredd måste vara mer än 0, fick { $got }
pipeline-sign-board = brädans tjocklek måste vara mer än 0 och dess marginal 0 eller mer
pipeline-sign-groove-wide = ett spår { $width } brett är bredare än V-fräs { $tool } kan skära
pipeline-sign-edge-wide = en fas { $width } bred är mer än V-fräs { $tool } kan skära: högst { $widest }
pipeline-setup-inlay-plug = Skiva för inläggningspluggen
pipeline-inlay-vbit = en inläggning V-graveras: verktyg { $tool } måste vara en V-fräs med vinkel
# A selection of outlines with their holes gets two profiles: the holes cut inside, then
# the outlines outside. $name is the numbered name above.
pipeline-name-holes-of = { $name } (hål)
pipeline-name-outline-of = { $name } (ytterkontur)
# The two profiles name their shapes rather than following a layer or a whole drawing.
pipeline-new-by-shapes = { $holes } och { $outline } väljer sina former en och en: former som läggs till ritningen senare fräses inte av dem
# A style names a library tool the library no longer has (an import from another computer).
pipeline-style-tool-missing = stilen ”{ $style }” fräser med ”{ $tool }”, som inte finns i ditt bibliotek: välj ett annat verktyg för stilen
pipeline-style-tool-unknown = stilen nämner verktyg { $tool }, som varken finns i ditt bibliotek eller bland dess egna verktyg

pipeline-no-model = ingen modell { $id } i projektet
pipeline-model-unreadable = modellen går inte att läsa
pipeline-model-unreadable-data = filen för modell { $id } går inte att läsa ur projektet: { $error }
pipeline-model-no-width = modell { $id } har ingen bredd med den här axeln uppåt: välj en annan axel
pipeline-model-nothing-kept = inget av modell { $id } finns kvar ovanför dess snittnivå: behåll mer av den
pipeline-model-no-outline = modellens kontur går inte att rita
pipeline-model-read-binary = Modell { $id }: { $count } trianglar (binär STL), { $x } × { $y } × { $z } läst i { $units }
pipeline-model-read-picture = Modell { $id }: en bild på { $width } × { $height } pixlar, läst som djupkarta (vitt högst)
pipeline-model-read-inflated = Modell { $id }: en bild på { $width } × { $height } pixlar, dess former uppblåsta
pipeline-model-not-picture = djupkartans inställningar gäller en bild, och den här filen är en STL
pipeline-model-read-text = Modell { $id }: { $count } trianglar (text-STL), { $x } × { $y } × { $z } läst i { $units }
pipeline-model-dropped = { $count } trianglar utan yta utelämnades
pipeline-model-open = ytan har { $count } öppna kanter: verktyget faller genom varje glipa till reliefens botten
pipeline-model-large = modellen är { $bytes } byte och sparas i projektet: projektet blir lika mycket större
pipeline-model-placed = Modell { $id } på skivan: { $x } × { $y }, { $z } djup; kontur i { $outlines } former

# Relief… (docs/specs/relief-wizard.md §6)
pipeline-relief-ball = verktyg { $tool } är varken en kulfräs eller en pinnfräs med hörnradie: en relief finfräses med en sådan
pipeline-relief-needs-end-mill = en bakgrund eller utsågning behöver en pinnfräs: ange en, eller en för grovfräsning
pipeline-relief-end-mill = verktyg { $tool } är ingen pinnfräs: bakgrunden eller utsågningen fräses med en
pipeline-relief-margin = bakgrundens marginal måste vara större än 0 och hörnradien inte under 0, fick { $margin }
pipeline-relief-sink = reliefens startdjup under skivans yta måste vara 0 eller mer, fick { $got }
pipeline-relief-nothing = inget att göra reliefen av
# Layer rules (docs/specs/fewer-clicks.md §4).
pipeline-rule-added = stilen ”{ $style }” på lager { $layer }: { $operations }
pipeline-rule-skipped = lager { $layer } hoppades över för stilen ”{ $style }”: en operation skär det redan
pipeline-rule-failed = stilen ”{ $style }” användes inte på lager { $layer }: { $reason }
pipeline-rule-unmatched = ingen lagerregel matchar lagren { $layers }
pipeline-rule-none = ingen stil har en lagerregel: ge först en stil ett lagermönster
pipeline-pieces-zero-off = bit { $piece }: nollpunkten ligger utanför dess skiva, så dess nollpunkt är skivans nedre vänstra hörn
pipeline-pieces-empty = bit { $piece } har inget att fräsa
pipeline-pieces-no-such = det finns ingen bit { $piece }
pipeline-pieces-split = { $label } delas vid en skarv i bit { $piece }: fräsen sänks ner i spåret där
pipeline-pieces-board-larger = bit { $piece } behöver en skiva på { $x } × { $y }, större än skivorna på { $board_x } × { $board_y }
pipeline-pieces-none = uppspänningen fräses inte i bitar

# Nesting (docs/specs/nesting.md)
pipeline-nest-pieces = En uppspänning som fräses i bitar kan inte nästlas: dess bitar tar inga instanser
pipeline-nest-two-sided = En dubbelsidig uppspänning kan inte nästlas än: baksidans detaljer ligger efter framsidans och skulle bli kvar
pipeline-nest-no-parts = Uppspänningen har ingen påslagen detalj att nästla
pipeline-nest-needs-board = Skivan följer ritningen; nästling behöver en skiva med fast storlek: ange storleken (--board 1220x610)
pipeline-nest-no-room = Det finns ingen plats kvar på skivan att nästla på: en kant på { $margin } lämnar ingenting
pipeline-nest-count = { $part } fräses minst en gång: stäng av detaljen i stället
pipeline-nest-not-verified = Nästlingen klarade inte kontrollerna, ett fel i nästlingen, och ingenting ändrades: { $reason }
pipeline-nest-surface-travel = Skivans planfräsning når { $reach } längs { $axis }, förbi maskinens slaglängd på { $travel }: gör skivan mindre eller stäng av planfräsningen
pipeline-nest-board-fails = Skivan klarar inte kontrollerna redan innan någon del placerats, så inget nästlades: { $reason }
pipeline-nest-done = { $placed } av { $count } placerade, på { $width } × { $height } av skivans { $board_width } × { $board_height } ({ $share } %)
pipeline-nest-no-better = Ingen bättre nästling hittades; skivan är som den var.
pipeline-nest-unplaced = { $part }, instans { $instance } är större än en tom skiva: avstängd
pipeline-nest-all-summary = Alla uppspänningar nestade igen: { $placed } placerade, skivor som används: { $boards }
pipeline-nest-all-unchanged = Alla uppspänningar nestade igen: ingen bättre nestning hittades; skivorna är som de var.
pipeline-nest-all-board = { $board }: { $count } placerade
pipeline-nest-all-board-made = { $board }, en ny skiva: { $count } placerade
pipeline-nest-all-empty = { $board } är tom nu: inget på den fräses
pipeline-nest-all-none = ingen uppspänning kan nestas: var och en är en baksida, har en, fräses i delar eller följer ritningen
pipeline-nest-overflow = { $count } till på { $board }
pipeline-nest-overflow-made = { $count } till på { $board }, ett nytt ämne som det första
pipeline-nest-board-fixed = Skivan följde ritningen; den är nu { $width } × { $height }, med hörnet i ritningens origo
pipeline-nest-travel = Skivan är { $board } längs { $axis }, maskinen rör sig { $travel }: bara så mycket av den används

# A part's stock picks its board (docs/specs/parts-and-setups.md §4).
pipeline-stock-thickness = { $thickness }
pipeline-stock-material = { $material }
pipeline-stock-both = { $thickness } { $material }
pipeline-stock-any = vilket ämne som helst
pipeline-part-stock-moved = { $part } skärs ur { $stock }: { $board }
pipeline-part-stock-made = Skapade { $board } ({ $stock }) för { $part }
pipeline-part-stock-nowhere = Detalj { $id } har ingen uppspänning av sitt ämne att flytta till: den kräver inget eller ligger redan på en
pipeline-part-wrong-stock = { $part } ska skäras ur { $wants }, men det här ämnet är { $board }
pipeline-mirror-line = speglingslinjen behöver två olika punkter
pipeline-mirror-joined = { $count ->
    [one] 1 halva fogades
   *[other] { $count } halvor fogades
} ihop med sin spegelbild till en sluten form
pipeline-layer-empty = ett lager behöver ett namn
pipeline-points-already = S{ $id } har redan punkter att redigera: markera den och dra dem, eller använd dess formulär

# Splines' end directions (docs/specs/spline-polyline-join-tangents.md §4)
pipeline-along-not-open-spline = S{ $id } är ingen öppen spline: bara en öppen spline har ändar att ge en riktning
pipeline-along-nothing = Inget slutar i S{ $id }s { $end ->
    [start] första
   *[end] sista
} punkt att följa: en linje, båge, polylinje eller spline måste sluta precis där
pipeline-along-several = { $count } former slutar i S{ $id }s { $end ->
    [start] första
   *[end] sista
} punkt: vilken den ska följa vore en gissning; skriv vinkeln i stället
