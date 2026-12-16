# Drawing shapes with the mouse: the status bar while drawing, and snapping
# (crates/chipload-gui/src/draw.rs). Esc, Enter and Backspace are keyboard keys; the
# grid is the step clicks are rounded to, e.g. "1 mm".

draw-status-circle-start = Ritar en cirkel: klicka på centrum (rutnät { $grid }, Esc avbryter)
draw-status-circle = Ritar en cirkel med radie { $radius }: klicka på en punkt på cirkeln (rutnät { $grid }, Esc avbryter)
draw-status-rectangle-start = Ritar en rektangel: klicka på ett hörn (rutnät { $grid }, Esc avbryter)
draw-status-ellipse-start = Ritar en ellips: klicka på ett hörn av dess ram (rutnät { $grid }, Esc avbryter)
# The rectangle's size so far: along X, then along Y.
draw-status-rectangle = Ritar en rektangel { $length } x { $width }: klicka på motstående hörn (rutnät { $grid }, Esc avbryter)
draw-status-ellipse = Ritar en ellips { $length } x { $width }: klicka på motstående hörn av dess ram (rutnät { $grid }, Esc avbryter)
draw-status-polyline-start = Ritar en polylinje { $count ->
        [one] { $count } punkt
       *[other] { $count } punkter
    }: klicka på första punkten (rutnät { $grid }, Esc avbryter)
draw-status-polyline = Ritar en polylinje { $count ->
        [one] { $count } punkt
       *[other] { $count } punkter
    }: klicka på nästa punkt; Enter eller dubbelklick avslutar den öppen, första punkten sluter den, Backspace tar bort senaste punkten (rutnät { $grid }, Esc avbryter)

# Why a click did nothing.
draw-no-size-circle = cirkeln skulle sakna storlek
draw-no-size-rectangle = rektangeln skulle sakna storlek
draw-no-size-ellipse = ellipsen skulle sakna storlek
draw-polyline-too-short = en polylinje behöver minst 2 punkter
draw-arc-behind = ingen tangerande båge når en punkt rakt bakom: klicka åt sidan, eller byt till linjer (L)

# The point the cursor snapped to, on contour #4.
draw-snap-end = ände av #{ $contour }
draw-snap-centre = centrum av #{ $contour }
draw-snap-middle = mitten av #{ $contour }
draw-snap-intersection = skärning mellan #{ $contour } och #{ $other }
draw-snap-intersection-self = skärning på #{ $contour }
draw-snap-quadrant = kvadrantpunkt på #{ $contour }
draw-snap-perpendicular = vinkelrätt mot #{ $contour }
draw-snap-tangent = tangent till #{ $contour }
draw-snap-nearest = på #{ $contour }

# A value typed while drawing that can't be used.
draw-entry-unreadable = kan inte läsas: skriv x,y  @dx,dy  en längd, eller längd<vinkel
draw-entry-needs-point = första punkten: skriv x,y
draw-entry-no-direction = flytta markören från den senaste punkten för att ange riktningen
draw-status-arc-start = Ritar en båge: klicka där den börjar (rutnät { $grid }, Esc avbryter)
draw-status-arc-end = Ritar en båge, korda { $length }: klicka där den slutar (rutnät { $grid }, Esc avbryter)
draw-status-arc = Ritar en båge med radie { $radius }: klicka en punkt den går genom, eller skriv radien (rutnät { $grid }, Esc avbryter)
draw-status-slot-start = Ritar ett spår: klicka mitten av ena änden (rutnät { $grid }, Esc avbryter)
draw-status-slot-end = Ritar ett spår, { $length } mellan ändarna: klicka mitten av andra änden (rutnät { $grid }, Esc avbryter)
draw-status-slot = Ritar ett spår med bredd { $width }: klicka för att ange bredden, eller skriv den (rutnät { $grid }, Esc avbryter)
draw-arc-on-a-line = de tre punkterna ligger på en linje: använd polylinjeverktyget
draw-no-size-slot = spåret skulle sakna längd eller bredd
draw-entry-radius-too-small = radien måste vara minst halva avståndet mellan ändarna
draw-entry-no-side = flytta markören åt det håll bågen ska bukta
draw-status-polygon-start = Ritar en polygon: klicka centrum (rutnät { $grid }, Esc avbryter)
draw-status-polygon = Ritar en polygon med radie { $radius }: klicka ett hörn (rutnät { $grid }, Esc avbryter)
modify-offset-pick = Förskjut: markera formerna (klicka på en; Ctrl lägger till), Esc avslutar
modify-offset-status = Förskjutning { $distance } { $side }: klicka, eller skriv avståndet (Alt: utanför rutnätet, Esc avslutar)
modify-offset-done = { $count ->
    [one] La till en förskjutning
   *[other] La till { $count } förskjutningar
} på { $distance }.
modify-side-outside = utåt
modify-side-inside = inåt
modify-side-left = åt vänster
modify-side-right = åt höger
modify-corners-round = Runda hörn
modify-corners-sharp = Skarpa hörn
modify-corners-hover = Runda: den exakta förskjutningen, bågar runt hörnen. Skarpa: sidorna förlängda tills de möts, som en ram.
modify-offset-count = Antal
modify-fillet-status = Avrunda: klicka ett hörn (Skift+klick: alla hörn på formen), eller klicka en form och sedan en till för att runda mellan dem; en negativ radie gör hålkälar; Esc avslutar
modify-chamfer-status = Fasa: klicka ett hörn (Skift+klick: alla hörn på formen), eller klicka en linje och sedan en till för att fasa mellan dem; Esc avslutar
modify-between-second = Klicka nu den andra formen, på delen som ska behållas; Esc glömmer den första
modify-fillet-radius = Radie
modify-fillet-radius-hover = 0 gör ett hörn skarpt igen. Negativ: en hålkäl, hörnet bortskuret av en båge av den storleken med centrum i hörnet (mellan raka sidor)
modify-chamfer-distance = Avstånd
modify-trim-status = Trimma: klicka den bit av en ritad form som ska bort; den visas innan du klickar (Esc avslutar)
modify-extend-status = Förläng: klicka nära änden av en öppen ritad form för att förlänga den till nästa form (Esc avslutar)
modify-break-status = Bryt: klicka en ritad form där den ska delas (Esc avslutar)
modify-extend-closed = en sluten form har ingen ände att förlänga
modify-combine-pick = Välj först två eller fler slutna ritade former
modify-subtract-status = Subtrahera: klicka på formen som de valda ska skäras ut ur (Esc avslutar)
modify-construction-on = Nästa ritade former är hjälpgeometri (K stänger av).
modify-construction-off = Nästa ritade former är vanliga former.
modify-array-pick = Välj först de ritade former som ska kopieras
modify-array-status = Matris: ställ in kopiorna under Markering, sedan Skapa (Esc avslutar)
modify-polar-status = Polär matris: klicka på mittpunkten, ställ in kopiorna under Markering, sedan Skapa (Esc avslutar)
array-columns = Kolumner
array-rows = Rader
array-dx = Kolumnavstånd
array-dy = Radavstånd
array-count = Antal
array-center = Mittpunkt
array-angle = Vinkel
array-angle-hover = 360° fördelar kopiorna jämnt runt om; mindre lägger den första och sista vid dess ändar; negativt går medurs
array-step = Steg
array-step-hover = Från en kopia till nästa, i X och Y
array-rotate = Vrid kopiorna
array-create = Skapa
arrange-align = Justera
arrange-left = Vänsterkanter i linje
arrange-centre = Mittpunkter i linje, i sidled
arrange-right = Högerkanter i linje
arrange-top = Överkanter i linje
arrange-middle = Mittpunkter i linje, i höjdled
arrange-bottom = Underkanter i linje
arrange-stock = Mot ämnet
arrange-stock-hover = Justera formerna mot ämnets kanter eller mitt i stället för mot varandra
arrange-first-hover = Den form som valdes först står kvar, de andra riktas in efter den
arrange-all-hover = Inriktade efter rutan runt dem alla: ingen form valdes först
arrange-distribute = Fördela
arrange-across = Lika mellanrum i sidled; den längst till vänster och längst till höger står kvar
arrange-up = Lika mellanrum i höjdled; den lägsta och den högsta står kvar

# Rita > Ram… (docs/specs/shape-library.md §5)
modify-frame-status = Ram runt markeringen: ställ in den under Markering, sedan Lägg till (Esc avslutar)
modify-frame-size-status = Ram i en storlek: ställ in den under Markering, eller markera det den ska gå runt (Esc avslutar)
frame-title = Ram
frame-around = Runt markeringen, centrerad på den.
frame-to-size = I en storlek, centrerad på ämnet.
frame-margin = Marginal
frame-margin-hover = Från markeringens rektangel till den innersta linjen
frame-width = Bredd
frame-height = Höjd
frame-corner = Hörn
frame-corner-hover = Hörnstorleken: rundningen, urtaget, trappsteget eller fasen, hur högt toppen eller botten reser sig, plakettens utbuktning, banderollens V
frame-corner-auto = auto ({ $size })
frame-corner-auto-hover = Ställ in den själv; av: en tiondel av den kortare sidan
frame-borders = Kantlinjer
frame-gap = Avstånd
frame-gap-hover = Från ytterlinjen till den första kantlinjen, och mellan kantlinjerna
frame-layer = Lager
frame-border-layer = Kantlinjernas lager
frame-size = { $width } × { $height }
frame-add = Lägg till
frame-kind-rectangle = Rektangel
frame-kind-rounded = Rundad
frame-kind-notched = Urtagen: hörnen inskurna med kvartscirklar
frame-kind-chamfered = Fasad
frame-kind-oval = Oval
frame-kind-arched = Bågformad topp
frame-kind-plaque = Plakett: kortsidorna buktar utåt
frame-kind-stepped = Trappad: hörnen inskurna med kvadrater
frame-kind-double-arch = Båge upptill och nedtill
frame-kind-gable = Gavel: spetsig topp
frame-kind-shield = Sköld
frame-kind-banner = Banderoll: kluvna ändar
frame-kind-octagon = Åttahörning
frame-corners = Hörn
frame-corners-sharp = Skarpa
frame-corners-round = Runda
frame-corners-notch = Urtag
frame-corners-chamfer = Fas
frame-corners-step = Trappsteg
frame-border-corners = Kanternas hörn
frame-border-corners-same = Som ytterlinjen
frame-border-corners-hover = Kantlinjernas egna hörn, på samma avstånd; som ytterlinjen: de följer dess form
frame-double = Dubbla linjer
frame-double-hover = Varje kant två spår, med en list lika bred som ett spår emellan
frame-border-width = Spårbredd
frame-border-width-hover = Hur brett en kants spår är vid ytan (V-fräsens bredd på det djup den skär). Marginalen mäts till dess innerkant; 0: till linjen.
frame-live-title = Ram
frame-live-follows = { $texts ->
    [0] Följer { $others ->
        [one] en form
       *[other] { $others } former
    }: ritas om när de ändras.
    [one] Följer sin text: ritas om när orden, typsnittet eller storleken ändras.
   *[other] Följer { $texts } texter: ritas om när de ändras.
}
frame-live-fixed = Ritad till en storlek.
frame-detach = Koppla loss
frame-detach-hover = Gör ramen till vanliga former som inte följer något. Att ändra en av dess former för hand gör detsamma.
draw-status-rectangle-centre-start = Ritar en rektangel från mitten: klicka på mitten (rutnät { $grid }, Esc avbryter)
draw-status-ellipse-centre-start = Ritar en ellips från mitten: klicka på mitten (rutnät { $grid }, Esc avbryter)
draw-status-rectangle-centre = Ritar en rektangel { $length } x { $width }: klicka på ett hörn (rutnät { $grid }, Esc avbryter)
draw-status-rectangle-aligned-start = Ritar en riktad rektangel: klicka på ena änden av en kant (rutnät { $grid }, Esc avbryter)
draw-status-rectangle-aligned-edge = Ritar en riktad rektangel, kant { $length }: klicka på kantens andra ände (rutnät { $grid }, Esc avbryter)
draw-status-rectangle-aligned = Ritar en riktad rektangel { $length } x { $width }: klicka för att ange bredden, eller skriv den (rutnät { $grid }, Esc avbryter)
draw-variant-rectangle-corners = Två hörn
draw-variant-ellipse-corners = Två hörn
draw-variant-rectangle-centre = Mitt och hörn
draw-variant-ellipse-centre = Mitt och hörn
draw-variant-rectangle-aligned = Riktad (tre punkter)
draw-circle-on-a-line = de tre punkterna ligger på en linje: ingen cirkel går genom dem
draw-status-circle-two-start = Ritar en cirkel genom två punkter: klicka på ena änden av en diameter (rutnät { $grid }, Esc avbryter)
draw-status-circle-two = Ritar en cirkel med diameter { $diameter }: klicka på diameterns andra ände (rutnät { $grid }, Esc avbryter)
draw-status-circle-three-start = Ritar en cirkel genom tre punkter: klicka på en första punkt på den (rutnät { $grid }, Esc avbryter)
draw-status-circle-three-second = Ritar en cirkel genom tre punkter: klicka på en andra punkt på den (rutnät { $grid }, Esc avbryter)
draw-status-circle-three = Ritar en cirkel med radie { $radius }: klicka på en tredje punkt på den (rutnät { $grid }, Esc avbryter)
draw-variant-circle-centre = Centrum och radie
draw-variant-circle-two = Två punkter (en diameter)
draw-variant-circle-three = Tre punkter
draw-no-size-arc = bågen skulle sakna storlek: gå runt från starten
draw-status-arc-centre-start = Ritar en båge från centrum: klicka på centrum (rutnät { $grid }, Esc avbryter)
draw-status-arc-centre-radius = Ritar en båge med radie { $radius }: klicka där den börjar (rutnät { $grid }, Esc avbryter)
draw-status-arc-centre = Ritar en båge med radie { $radius }, { $angle }°: klicka där den slutar, eller skriv <vinkel; gå runt åt andra hållet för andra sidan (rutnät { $grid }, Esc avbryter)
draw-status-polygon-side-start = Ritar en månghörning från en sida: klicka på centrum (rutnät { $grid }, Esc avbryter)
draw-status-polygon-side = Ritar en månghörning, nyckelvidd { $flats }: klicka på mitten av en sida (rutnät { $grid }, Esc avbryter)
draw-status-polygon-edge-start = Ritar en månghörning på en kant: klicka på ena änden av en sida (rutnät { $grid }, Esc avbryter)
draw-status-polygon-edge = Ritar en månghörning, sida { $length }: klicka på sidans andra ände; månghörningen ligger till vänster om den (rutnät { $grid }, Esc avbryter)
draw-variant-arc-three = Tre punkter
draw-variant-arc-centre = Centrum, start, slut
draw-variant-polygon-corner = Centrum och hörn
draw-variant-polygon-side = Centrum och sida
draw-variant-polygon-edge = På en kant
draw-status-spline-start = Ritar en spline med { $count ->
        [one] { $count } punkt
       *[other] { $count } punkter
    }: klicka på första punkten (rutnät { $grid }, Esc avbryter)
draw-status-spline = Ritar en spline med { $count ->
        [one] { $count } punkt
       *[other] { $count } punkter
    }: klicka på nästa punkt; kurvan går genom varje. Enter eller dubbelklick avslutar den öppen, första punkten sluter den, Backspace tar bort senaste punkten (rutnät { $grid }, Esc avbryter)
draw-spline-too-short = en spline behöver minst 2 punkter
modify-mirror-pick = Spegla: klicka de ritade former som ska speglas (Ctrl lägger till), sedan linjen (Esc avslutar)
modify-mirror-first = Spegla: klicka speglingslinjens första punkt, eller klicka en rak linje att spegla kring (Esc avslutar)
modify-mirror-second = Spegla: klicka speglingslinjens andra punkt; Skift håller den i steg om 15° (Esc avslutar)
modify-mirror-keep = Behåll originalet
modify-mirror-keep-hover = Ikryssad: lägger till speglade kopior, och fogar ihop en halva vars ändar ligger på linjen med sin spegelbild till en form. Ej ikryssad: vänder formerna på plats
modify-scale-pick = Skala: klicka på det som ska skalas (Ctrl lägger till), sedan två punkter (Esc avslutar)
modify-scale-first = Skala: klicka den första punkten av en längd; den står kvar där den är (Esc avslutar)
modify-scale-second = Skala: klicka den andra punkten av längden; Skift håller den i steg om 15° (Esc går tillbaka)
modify-scale-third = Skala: skriv den nya längden och tryck Enter, eller klicka en punkt på det avståndet från den första (Esc går tillbaka)
modify-scale-done = Skalade ×{ $factor }.
draw-no-size-slot-arc = bågspåret skulle sakna bredd, vara bredare än radien tillåter, eller dess ändar skulle mötas
draw-status-slot-arc-start = Ritar ett bågspår: klicka på bågens centrum (rutnät { $grid }, Esc avbryter)
draw-status-slot-arc-radius = Ritar ett bågspår med radie { $radius }: klicka där mittlinjen börjar (rutnät { $grid }, Esc avbryter)
draw-status-slot-arc-end = Ritar ett bågspår med radie { $radius }, { $angle }°: klicka där det slutar, eller skriv <vinkel; gå runt åt andra hållet för andra sidan (rutnät { $grid }, Esc avbryter)
draw-status-slot-arc = Ritar ett bågspår med bredd { $width }: klicka för att ange bredden, eller skriv den (rutnät { $grid }, Esc avbryter)
draw-variant-slot-straight = Rakt (två ändar)
draw-variant-slot-arc = Båge (centrum, ändar, bredd)

# Drawing a polyline's tangent arcs (docs/specs/polyline-tangent-arcs.md).
draw-status-polyline-arc = Ritar en polylinje { $count ->
        [one] { $count } punkt
       *[other] { $count } punkter
    }, en båge med radie { $radius } vidare från senaste sidan: klicka där den slutar; L ritar linjer, Enter eller dubbelklick avslutar den öppen, första punkten sluter den, Backspace tar bort senaste punkten (rutnät { $grid }, Esc avbryter)
draw-status-polyline-arc-first = Ritar en polylinje { $count ->
        [one] { $count } punkt
       *[other] { $count } punkter
    }: en båge behöver en sida att fortsätta från, så första sidan blir en linje (börja i änden på en form för att fortsätta från den); klicka på nästa punkt (rutnät { $grid }, Esc avbryter)
