# The property forms: an operation, the job settings, tools, DXFs, pictures, texts, parts (crates/chipload-gui/src/app/forms/).

# Depths, shared by the operations. "Through": a button that sets the end depth through the stock.
forms-start-depth = Startdjup
forms-start-depth-hover = Där fräsningen börjar, nedåt från ämnets ovansida
forms-end-depth = Slutdjup
forms-end-depth-hover = Där fräsningen slutar, nedåt från ämnets ovansida
forms-groove-width = Spårbredd
forms-groove-width-hover = Med en V-fräs: hur brett spåret är vid ytan. Att ändra den sätter slutdjupet.
forms-through = Igenom
forms-through-hover = Fräs igenom ämnet: slutdjupet är dess tjocklek plus djupet under det, och följer tjockleken när den ändras
forms-through-below = Under ämnet
forms-through-below-hover = Hur långt under ämnets undersida fräsningen går, ner i offerskivan. Uppspänningens ämne anger det största tillåtna ({ $depth })
forms-oversize = Spel
forms-oversize-disabled = En konturfräsning på linjen har ingen sida att fräsa mer på
forms-step-down = Skärdjup
# Indented under "Passes": the depth of each pass.

# Cutting direction (milling).
forms-direction = Riktning
forms-climb = medfräsning
forms-conventional = motfräsning

# Tabs' sloped sides.
forms-flank-angle = flankvinkel
forms-flank-angle-hover = Hur brant bryggans sidor sluttar ned från dess plana topp. 90° är en rak brygga: verktyget går rakt upp och ned. Under det följer verktyget lutningen, så det matas aldrig rakt ned efter en brygga. Att gå ned längs en flank är en ramp: med ett verktyg som inte är centrumskärande, inte brantare än rampvinkeln.
forms-flank-straight = rak
forms-flank-feet = fötter { $length } per sida

# How the tool goes down into the material.
forms-entry = Nedgång
forms-entry-hover = Hur verktyget går ned i materialet. En ramp går ned längs banan (en konturfräsning går i spiral ned runt sin slinga, Följ bana går ned medan den går fram och tillbaka, en ficka rampar ut och tillbaka), en helix (fickor) runt en liten cirkel, så verktyget behöver inte vara centrumskärande; båda använder skärmatningen.
forms-entry-plunge = rak nedmatning
forms-entry-ramp = ramp
forms-entry-helix = helix
forms-entry-ramp-summary = ramp { $angle }
forms-entry-helix-summary = helix r { $radius }, { $angle }
forms-entry-with-lead = { $entry }, inkörning { $radius }
forms-helix-radius = helixradie
forms-helix-radius-hover = För cirkeln som verktygets centrum följer: mindre än verktygsradien, så ingen kärna blir stående
forms-ramp-angle-sub = rampvinkel
forms-ramp-angle = Rampvinkel
forms-ramp-angle-hover = Verktyget går i spiral ned längs konturen, aldrig brantare än detta och aldrig mer än ett skärdjup: ingen rak nedmatning i detaljen. Varje djupsteg går ned med denna vinkel och fortsätter sedan plant; en brantare vinkel ger en kortare ramp.

# The operation kinds, in the form's title.
forms-kind-profile = Konturfräsning
forms-kind-pocket = Ficka
forms-kind-vcarve = V-gravyr
forms-kind-path = Följ bana
forms-kind-chamfer = Fas
forms-kind-holes = Hål
forms-kind-surface = Planfräsning
forms-kind-relief = Relief
forms-operation-number = Operation { $number }

forms-name = Namn
forms-geometry = Geometri
forms-whole-stock = Hela ämnet
forms-whole-stock-hover = En planfräsning planar hela ämnet, en gång, oavsett instanser
forms-use-selection = Använd markering
forms-use-selection-count = Använd markering ({ $count })
forms-use-selection-hover = Ersätt med konturerna som är markerade på ritytan.
forms-use-selection-disabled = Markera konturer på ritytan först

# A profile's side of the line.
forms-side = Sida
forms-side-inside = insida
forms-side-outside = utsida
forms-side-on = på linjen
forms-side-choose = — välj —

# Section titles and their folded summaries. "Cut": how the operation cuts (noun).
forms-section-cut = Fräsning
forms-profile-cut-summary = { $start }–{ $end } { $unit }, steg om { $step } { $unit }, { $direction }, spiralramp { $ramp }°
forms-pocket-cut-summary = { $start }–{ $end } { $unit }, steg om { $step } { $unit }, { $direction }
forms-path-cut-summary = { $start }–{ $end } { $unit }, steg om { $step } { $unit }, på linjen
forms-chamfer-side-hover = Var spillet är: utanför formen (en dels kontur) eller innanför (kanten på ett hål eller en ficka)
forms-chamfer-cut-summary = { $width } bred, { $depth } djup, { $direction }
forms-chamfer-width = Bredd
forms-chamfer-width-hover = Fasens bredd i ytan, från linjen in i delen. V-fräsens flank går på linjen och spetsen stannar i spillet
forms-chamfer-depth = Djup
forms-chamfer-depth-value = { $depth } med { $angle }°-fräsen
forms-chamfer-needs-vbit = kräver en V-fräs med vinkel
forms-chamfer-start-hover = Var kanten är, nedåt från materialets ovansida: 0 för ovansidan, mer för kanten på ett steg som fräst tidigare
forms-chamfer-passes = I pass
forms-chamfer-passes-hover = Av: hela fasen i ett pass. På: lika pass, inte djupare än detta
forms-surface-cut-summary = { $start }–{ $end } { $unit }, steg om { $step } { $unit }, sidosteg { $stepover } × D
forms-relief-cut-summary = { $start }–{ $end } { $unit }, banor i { $angle }°, sidosteg { $stepover } × D
forms-relief-angle = Banor i
forms-relief-zigzag = Fram och tillbaka
forms-vcarve-cut-one-pass = från { $start }, högst { $end } djupt, ett skär
forms-vcarve-cut-passes = från { $start }, högst { $end } djupt, { $count } skär

# A pocket's clearing, in rings.
forms-section-clearing = Urfräsning
forms-clearing-summary = slingor, sidosteg { $stepover } × D
forms-clearing-summary-rest = slingor, sidosteg { $stepover } × D, rest efter T{ $tool }
forms-stepover = Sidosteg
forms-stepover-hover = Hur långt varje slinga flyttas, som andel av verktygsdiametern
forms-surface-stepover-hover = Hur långt varje skär flyttas i sidled, som andel av verktygsdiametern
forms-surface-end-depth-hover = Hur mycket som tas bort från toppen, nedåt från ämnets ovansida
forms-surface-margin = Marginal
forms-surface-margin-hover = Hur långt den planfrästa ytan når utanför de valda formerna: verktygets radie når deras hörn
forms-section-entry-lead = Nedgång och inkörning
forms-section-entry = Nedgång

# V-carving.
forms-vcarve-start-depth-hover = Ytan som graveras, nedåt från ämnets ovansida (0: ovansidan; mer för att gravera i ett fickgolv)
forms-vcarve-end-depth-hover = Det djupaste spetsen går, från ämnets ovansida (end_depth i filen). Bredare streck graveras till detta djup och rapporteras
forms-vcarve-passes-hover = Hur många skär till slutdjupet. Varje skär tar bort lika mycket som de andra, så de blir grundare på vägen ner
forms-vcarve-pass-depths = till { $depths }
forms-passes = Djupsteg
forms-passes-hover = Hur många djupsteg skärdjupet ger ner till slutdjupet, alla lika djupa. Ändras det sätts skärdjupet
forms-depth-passes = Djupindelning
forms-depth-passes-hover = Hur djupet delas i steg: lika last (varje skär tar bort lika mycket som de andra, så de blir grundare på vägen ner) eller ett vanligt skärdjup (lika steg, som i en ficka; varje skär tar bort mer än det förra)
forms-depth-passes-equal-load = Lika last
forms-vcarve-step-down-hover = Hur djupt varje skär går som mest. Stegen är lika, det sista på slutdjupet
forms-ignore-kinks = Ignorera knyckar
forms-ignore-kinks-hover = Hörn där konturen viker av mindre än så får ingen gren av mittlinjen, så att V-fräsen inte går upp i varje knyck i en kurva. Vid 20° blir högst några hundradels millimeter kvar i en knyck; 0° graverar varje hörn
forms-section-plug = Plugg
forms-plug-summary = kontur { $start } ned, limspalt { $gap }
forms-plug-start = Pluggens startdjup
forms-plug-start-hover = Hur djupt pluggens kontur ligger i sin skiva: så djupt ligger dess framsida i fickan. Mer än startdjupet, mindre än slutdjupet
forms-plug-gap = Limspalt
forms-plug-gap-hover = Hur mycket djupare än konturen skivan fräses: slutdjupet minus pluggens startdjup. Så högt står pluggens baksida över grundskivan

# The operation's tool. "T3" is tool number 3.
forms-tool = Verktyg
forms-tool-not-in-project = T{ $tool } (inte i projektet)
forms-from-library = Från ditt bibliotek:
forms-use-cutting-values = Använd verktygets skärdata
forms-use-cutting-values-hover = Från biblioteket: matning { $feed } / nedmatning { $plunge } { $feed_unit }, skärdjup { $step_down }, sidosteg { $stepover }

forms-section-feeds = Matningar
forms-feed = Matning
forms-chip-load = Matning per tand
forms-chip-load-no-flutes = antal skär inte angivet
forms-chip-load-no-rpm = spindelvarvtal inte angivet
forms-chip-load-missing-hover = Ange dem i verktygets egenskaper: Verktyg i bläddraren, sedan verktyget.
forms-flutes = Skär
forms-flutes-hover = Verktygets skär, för matningen per tand. Ej markerad: okänt.
forms-plunge-feed = Nedmatning

# Rest machining: clear only what a larger tool left.
forms-rest-after = Rest efter
forms-rest-after-hover = Ta bara bort det som ett större verktyg lämnar i dessa former: hörnen det lämnar runda och spåren det inte får plats i. Fräs fickan med det verktyget först
forms-rest-none = ingen
forms-rest-endmill = { $diameter } pinnfräs

# Square inside corners.
forms-corners = Hörn
forms-corners-hover = Innerhörn som ett runt verktyg lämnar runda: en dogbone går in i hörnet längs dess mitt, en T-bone längs den längre väggen (urtaget hamnar i den kortare), så att en fyrkantig detalj passar ända in
forms-corners-round = runda
forms-corners-dogbones = dogbones
forms-corners-tbones = T-bones
forms-corners-disabled = En konturfräsning på linjen har inga innerhörn
forms-corners-up-to = upp till
forms-corners-up-to-hover = Bara hörn som är så här spetsiga eller spetsigare (90°-hörn som ritats lite snett räknas ändå)
forms-corners-chosen = { $count ->
    [one] { $count } hörn valt för sig
   *[other] { $count } hörn valda ett och ett
}
forms-corners-chosen-hover = Hörn som klickats på i ritytan och fått ett eget val, vad raden ovan än säger
forms-corners-reset = Återställ
forms-corners-reset-hover = Alla hörn får igen det raden ovan säger

# Holes: drilled, or bored with an endmill round a helix.
forms-holes-drilled-pecks = borrade, stegvis { $peck }
forms-holes-drilled-once = borrade i ett svep
forms-holes-bore = helixborrning, { $step } per varv, { $direction }
forms-holes-cut-summary = { $start }–{ $end } { $unit }, { $method }
forms-holes-drill-end-depth-hover = Där borrspetsen slutar, nedåt från ämnets ovansida: full diameter slutar ungefär 0.3 × borrdiametern högre upp
forms-pecks = Stegborrning
forms-pecks-hover = Borra så här djupt åt gången och gå upp ur hålet emellan för att få bort spånorna
forms-in-pecks = stegvis
forms-peck = steg
forms-step-per-turn = Steg per varv
forms-step-per-turn-hover = Det mesta helixen går ned på ett varv
forms-bore-ramp-angle-hover = Helixen är aldrig brantare än detta
forms-drill-feeds-summary = { $feed } { $unit } nedåt
forms-drill-feed = Borrmatning

# How a profile holds its part.
forms-holding-none = ingen
forms-holding-tabs = bryggor
forms-holding-skin = tunt skikt
forms-holding-skin-tabs = tunt skikt och bryggor
forms-holding-summary-tabs = { $holding }: { $count } × { $width } { $unit }, { $height } { $unit } höga
forms-holding-summary-skin = { $summary }, skikt { $thickness }
forms-section-holding = Fasthållning
forms-hold-the-part = Håll detaljen
forms-hold-the-part-hover =
    Hur en urfräst detalj stannar på plats.
    Bryggor: lämnas kvar i botten av spåret; detaljen sitter fast tills du skär loss den.
    Tunt skikt: ett tunt skikt lämnas runt om under grovbearbetningen, sedan fräser ett sista varv efter operationens alla slingor igenom det. Detaljen är lös under det varvet: lägg till bryggor om detaljerna inte får röra sig då.
forms-tab-count = antal bryggor
# Where a profile's tabs go (docs/specs/tabs-along-grain.md): X and Y name the edges.
forms-tab-placement = placering
forms-tab-placement-hover = Var varje kontur får sina bryggor, om du inte har placerat dem för hand
forms-tab-around = runt om
forms-tab-around-hover = Jämnt runt konturen, flyttade från hörn
forms-tab-along-x = längs X
forms-tab-along-x-hover = På konturens nedre och övre kant, som går i X, hälften på varje. Med fibrerna längs kanten lossnar bryggorna lätt; på tvären håller de bättre
forms-tab-along-y = längs Y
forms-tab-along-y-hover = På konturens vänstra och högra kant, som går i Y, hälften på varje. Med fibrerna längs kanten lossnar bryggorna lätt; på tvären håller de bättre
forms-tab-width = bredd
forms-tab-height = höjd
forms-tabs-placed = { $count ->
    [one] { $count } brygga placerad för hand
   *[other] { $count } bryggor placerade för hand
}
forms-tabs-placed-hover = Bryggor som dragits, lagts till eller tagits bort i ritytan; konturer utan några får antalet ovan, jämnt spridda
forms-tabs-reset = Återställ
forms-tabs-reset-hover = Alla konturers bryggor placeras igen enligt placeringen
forms-skin-thickness = skikttjocklek
forms-skin-thickness-hover = Lämnas ovanför slutdjupet till sista varvet: högst ett skärdjup, och tunnare än bryggorna

# A profile's finishing pass.
forms-finish-none = inget
forms-finish-summary = { $stock } kvar, sedan ett varv
forms-finishing-pass = Finskär
forms-finishing-pass-hover = Grovbearbeta med så här mycket kvar på väggen och fräs sedan bort det i ett lätt varv på fullt djup: en renare vägg utan stegmärken. Varvet går ned i grovbearbetningens spår, aldrig på den färdiga väggen.
forms-finishing-lap = finskärsvarv
forms-finishing-disabled = En konturfräsning på linjen har ingen vägg att finbearbeta
# The material left on the wall for the finishing lap.
forms-finish-stock = kvar
forms-pocket-finish-summary = väggar { $wall }, botten { $floor }
forms-pocket-finish-hover = Grovbearbeta med lite kvar på väggarna och botten och ta sedan bort det: ett plant pass över botten och ett varv runt varje vägg på full djup. Renare väggar utan trappsteg och ett exakt mått för en passning.
forms-pocket-finish-tick = grovbearbeta, sedan finbearbeta
forms-pocket-finish-rest = En restficka är redan en lätt efterbearbetning
forms-pocket-finish-wall = Väggens tilläggsmån
forms-pocket-finish-wall-hover = Lämnas på varje vägg, öar också, för varvet på full djup
forms-pocket-finish-floor = Bottnens tilläggsmån
forms-pocket-finish-floor-hover = Lämnas ovanför slutdjupet, för ett plant pass över botten; högst skärdjupet. En genomgående ficka har ingen botten: 0

# A pocket's lead-in and lead-out.
forms-lead = Inkörning
forms-lead-hover = En båge in mot väggen från den urfrästa fickan och ut igen, så att verktyget aldrig stannar mot väggen. En inkörning utan utrymme krymps eller utelämnas (rapporten säger det).
forms-lead-in-out = inkörning och utkörning
forms-lead-radius = radie

# The G-code's X0 Y0.
forms-work-zero = Arbetsnollpunkt X Y
forms-work-zero-hover = Punkten som blir X0 Y0 i G-koden. Geometrin flyttas inte.
forms-zero-drawing-origin = ritningens origo
forms-zero-stock-centre = ämnets centrum
forms-zero-stock-bottom-left = ämnets nedre vänstra hörn
forms-zero-stock-bottom-right = ämnets nedre högra hörn
forms-zero-stock-top-left = ämnets övre vänstra hörn
forms-zero-stock-top-right = ämnets övre högra hörn
forms-zero-point = punkt
forms-zero-on-stock = På ämnet
forms-zero-on-stock-hover = Klicka på ett hörn eller mitten: nollpunkten stannar där när ämnets storlek ändras
forms-zero-drawing-origin-button = Ritningens origo
forms-zero-drawing-origin-hover = X0 Y0 där ritningen har sin egen 0,0
forms-zero-at = Position
forms-zero-at-hover = Var nollpunkten ligger, i ritningens koordinater. Ett inskrivet värde gör den till en egen punkt.
forms-zero-note = G-kodens X0 Y0 Z0. Att flytta den flyttar ingen fräsning, bara siffrorna i programmet. Markera den i vyn och dra den: den fäster vid ämnets hörn och mitt och vid ritningens origo.

# An imported DXF.
forms-file = Fil
forms-units = Enheter
forms-dxf-inch = tum (omräknat till mm)
forms-shapes = Former
forms-section-placement = Läge, rotation och skala
forms-update-dxf = Uppdatera från en DXF eller SVG…
forms-update-dxf-hover = En ny version av ritningen: operationerna behåller sina lager
# A button (verb).
forms-remove = Ta bort
forms-remove-dxf-hover = Ta bort denna ritningsfil och dess former

# A picture traced into shapes.
forms-picture = Bild
forms-picture-pixels = { $width } × { $height } pixlar
forms-traced-as = Spårad som
forms-traced-outlines = konturer
forms-traced-centre-lines = mittlinjer
forms-traced-none = ingen, en bakgrund att rita på
forms-position = Läge
forms-picture-reset-position = Ramens hörn i X0 Y0
forms-rotation = Rotation
forms-instance-number = Instans { $number }
forms-instance-cut-hover = En instans som inte fräses finns kvar i projektet, ritad streckad.
forms-instance-cut-check = denna instans
forms-instance-mirror-hover = Spegelvänd kring mitten av detaljens ram, innan den vrids. Medfräsning förblir medfräsning.
forms-instance-angle-hover = Vriden kring mitten av detaljens ram, grader moturs. I vyn vrider det runda handtaget den; kvartsvarv snäpper inom 3°, Alt vrider fritt.
forms-instance-move-x = flyttad X
forms-instance-move-y = flyttad Y
forms-instance-move-hover = Hur långt från detaljen som ritad den ligger, efter spegling och vridning. Dra dess skugga i vyn för att flytta den.
forms-instance-note = Länkad till sin detalj: detaljens former och operationer fräses även här.
forms-picture-rotation-hover = Grader moturs, valfri vinkel, kring bildens centrum. Bilden spåras som den är, sedan vrids dess former.
forms-turn-ccw-hover = 90° moturs
forms-turn-cw-hover = 90° medurs
forms-picture-reset-rotation = Som bilden är (0°)
forms-width = Bredd
forms-picture-width-hover = Bildens bredd innan den vrids; höjden följer med
forms-picture-height = höjd { $height }
forms-layer = Lager
forms-picture-layer-hover = Lagret som dess former ligger på, för operationer som markerar det
forms-trace-settings = Spårningsinställningar…
forms-trace-settings-hover = Tröskel, utjämning, konturer eller mittlinjer, med förhandsvisning
forms-remove-picture-hover = Ta bort bilden och dess former

# A text written in a built-in font.
forms-text = Text
forms-text-hover = Vad den säger; Enter börjar en ny rad
forms-font = Typsnitt
forms-text-font-missing = Typsnittet ”{ $font }” finns inte på den här datorn. Texten behåller sina bokstäver och fräses som de är; för att ändra ord eller storlek, välj ett annat typsnitt. Att flytta och vrida den fungerar fortfarande.
forms-fonts-looking = Letar efter typsnitt…
forms-font-recent = Senast använda
forms-font-builtin = Inbyggda
forms-font-computer = På den här datorn
forms-font-computer-none = Inga andra typsnitt hittades. Installera ett, eller lägg det i mappen fonts i din inställningsmapp.
forms-font-search = Sök
forms-font-hover = Ett inbyggt typsnitt: vanligt, skrivstil eller dekorativt (Användarhandbok: Text)
forms-height = Höjd
forms-text-height-hover = Höjden på en versal
forms-anchor = Ankare
forms-anchor-hover = Vad Läge avser: nedre vänstra hörnet av textens ram, eller dess centrum. En centrerad text förblir centrerad när orden, typsnittet eller storleken ändras
forms-anchor-corner = nedre vänstra hörnet
forms-anchor-centre = centrum
forms-text-reset-position = I X0 Y0
forms-text-arc = På en båge
forms-text-arc-hover = Skriv texten längs en cirkel runt dess position, som på en rund skylt
forms-text-arc-radius = Radie
forms-text-arc-radius-hover = Radien på cirkeln genom bokstävernas mitt (en halv versalhöjd över baslinjen); en text upptill och en nedtill med samma radie delar en ring
forms-text-arc-side = Sida
forms-text-arc-side-hover = Upptill: bokstäverna står på utsidan och läses medurs. Nedtill: upprätta längst ner, läses moturs
forms-text-arc-top = Upptill
forms-text-arc-bottom = Nedtill
forms-text-arc-angle = Vinkel
forms-text-arc-angle-hover = Hur långt texten är vriden längs sin cirkel från rakt upp (upptill) eller rakt ner (nedtill), moturs; den sitter där med sin mitt, början eller slut enligt justeringen
forms-text-arc-angle-reset = Tillbaka till rakt upp eller ner
forms-text-arc-centre-hover = Mitten på textens cirkel på ämnet, i { $unit }
forms-text-line = Linje
forms-text-line-hover = Vad texten skrivs längs: en rak linje, en cirkel runt dess position eller en ritad form
forms-text-straight = Rak
forms-text-along = Längs en form
forms-text-along-hover = Skriv texten längs en ritad form (en ellips, en spline, en polylinje …); bokstäverna följer med när formen ändras
forms-text-along-none = Rita först en form att skriva längs
forms-text-along-shape = Form
forms-text-along-shape-hover = Den ritade form som bokstävernas mitt följer; kryssa i Konstruktion för att den inte ska fräsas
forms-text-along-reversed = Omvänd
forms-text-along-reversed-hover = Läs mot formens egen riktning. Bokstäverna står upprätt till vänster om läsaren i båda fallen: på en ritad ellips eller cirkel går omvänd längs ovansidan
forms-text-along-offset = Avstånd
forms-text-along-offset-hover = Hur långt linjen går till vänster om bokstäverna från formen (utanför, längs ovansidan av en oval); negativt: till höger om dem
forms-text-along-position-hover = Texten hamnar vid den punkt på formen som ligger närmast denna, i { $unit }: med sin mitt, början eller slut enligt justeringen
forms-text-rotation-hover = Grader moturs, valfri vinkel, kring textens centrum
forms-text-reset-rotation = Vågrät (0°)
forms-align = Justering
forms-align-hover = Hur raderna ställs upp mot varandra
forms-align-left = vänster
forms-align-centre = centrerad
forms-align-right = höger
forms-letter-spacing = Teckenavstånd
forms-letter-spacing-hover = Extra utrymme mellan bokstäverna; 0: typsnittets eget
forms-line-spacing = Radavstånd
forms-line-spacing-hover = Från en rads baslinje till nästa, i versalhöjder
# After the number: "1.2 × height".
forms-line-spacing-suffix = × höjd
forms-text-layer-hover = Lagret som dess bokstäver ligger på, för operationer som markerar det
forms-size = Storlek
forms-remove-text-hover = Ta bort texten och dess bokstäver

# The job settings. "Stock": the material the parts are cut from.
forms-job-settings = Maskin
forms-section-stock = Ämne
forms-stock-size = Storlek
forms-thickness = Tjocklek
forms-material = Material
forms-material-hover = Dina egna matningar per verktyg, från Bibliotek > Material. Att välja ett ger varje operation, även de du lägger till senare, det här materialet och dess värden. Ämnet förblir som det är
forms-material-none = Inget
forms-material-not-in-library = { $name } (finns inte i ditt bibliotek)
forms-material-from = Från { $name }
forms-material-from-hover = Matningarna, skärdjupet och sidosteget är materialets värden för det här verktyget
forms-material-changed = Ändrat från { $name }
forms-material-use = Använd { $name }s
forms-material-use-hover = Fräs med materialets värden för det här verktyget
forms-material-save = Spara i { $name }
forms-material-save-hover = Behåll de här matningarna, skärdjupet och sidosteget som materialets värden för det här verktyget, till nästa jobb
forms-material-not-in = { $name } har inga värden för det här verktyget
forms-material-no-values = { $name } (inga värden för det här verktyget)
forms-op-material-hover = Dina egna matningar per verktyg, från Bibliotek > Material: operationen får det här materialets värden för sitt verktyg, och följer dem när du byter verktyg
forms-max-overcut = Max djup under ämnet
forms-max-overcut-hover = Hur långt en fräsning får gå under ämnet (ned i offerskivan). Fräsningar inom gränsen ger en varning; djupare vägras.
forms-stock-position = Ämnets läge
forms-stock-corner-at-origin = hörn i ritningens origo
forms-stock-corner-at-origin-hover = Ämnets nedre vänstra hörn i ritningens 0,0: du ritar i ämnets koordinater, alla positiva
forms-stock-centred-on-origin = centrerat på ritningens origo
forms-stock-centred-on-drawing = centrerat på ritningen
forms-stock-margin = marginal
forms-stock-fits-hover = Ritningens kontur plus marginalen på varje sida, centrerat på ritningen; följer ritningen
forms-stock-fit = Kontur + marginal
forms-stock-fit-hover = Centrera ämnet på ritningens kontur och gör det lika stort som konturen plus en marginal, och låt det följa den
forms-stock-fixed-size = Fast storlek
forms-stock-fixed-size-hover = En storlek du skriver in, för en skiva du vill använda: centrerad på ritningens kontur, eller med hörnet i ritningens origo (nedan)
forms-drawing-size-note = Ritning { $size }
forms-zero-summary = X0 Y0 { $xy } · Z0 { $z }
forms-material-each-op = Varje operation kan välja sitt eget, under sitt verktyg.
forms-drawing-size-hover = Storleken på ritningens kontur (det som fräses; utan hjälpgeometri). Skärets kontur, med verktyget, står i rapporten efter Beräkna
forms-z-zero = Z-noll
forms-z-zero-top = ämnets ovansida
forms-z-zero-bottom = ämnets undersida
forms-machine-summary = { $post }, säker Z { $safe_z }, { $spindle }
forms-section-machine = Maskin
forms-from-profile = Från profilen
forms-edit-here = Redigera här
forms-edit-here-hover = Ändra maskinens värden bara för detta projekt; den förblir länkad och visar vad som skiljer
forms-safe-z-job = Säker Z (detta jobb)
forms-safe-z-hover = Höjden för snabbförflyttningar i sidled, ovanför ämnet och dess fästen

# The project's tools.
forms-tools = Verktyg
forms-add-from-library = Lägg till från bibliotek…
forms-new-tool = Nytt verktyg
forms-tool-not-used = används inte
# $operations: a list of operation numbers, "1, 3".
forms-tool-used-by = operationer { $operations }
forms-tool-not-used-long = Används inte av någon operation
forms-tool-cuts = Fräser operationer { $operations }
forms-tool-number = Nummer
forms-tool-number-hover = Verktygets nummer: dess T i G-koden. Operationerna som använder det följer med.
forms-tool-number-taken = T{ $number } har ett annat verktyg
forms-remove-tool = Ta bort verktyg
forms-remove-tool-disabled = Används av operationer { $operations }; ge dem ett annat verktyg först
# An icon button that puts a value back.
forms-reset = Återställ

# A DXF's position, rotation and scale.
forms-dxf-reset-position = Tillbaka dit filen har den (vridning och skala kvarstår)
forms-bottom-left = Nere till vänster
forms-bottom-left-hover = Ritningens hörn { $margin } in från ämnets nedre vänstra hörn
# A button: centre the drawing on the stock.
forms-centre = Centrera
forms-centre-hover = Ritningens centrum på ämnets centrum
forms-dxf-rotation-hover = Grader moturs från filen som den ritats, valfri vinkel, kring ritningens centrum
forms-dxf-reset-rotation = Tillbaka till filens egen vinkel (0°)
forms-scale = Skala
forms-scale-hover = Från filen som den ritats, kring ritningens centrum. Verktygsstorlekar, djup och bryggor skalas inte.
forms-dxf-reset-scale = Tillbaka till filens egen storlek (× 1)

# A part: a group of operations cut one after the other.
forms-part-number = Detalj { $number }
# Label of the on/off checkbox (verb): whether the part is cut.
forms-part-cut = Fräs
forms-part-cut-hover = Av: detaljen och dess operationer finns kvar i projektet men fräses inte
forms-part-cut-check = denna detalj och dess operationer
forms-part-mirror = Spegla
forms-instance-setup = Uppspänning
forms-part-boards = Var den skärs
forms-part-boards-none = Inte placerad
forms-part-boards-count = { $count } uppspänningar
forms-part-stock = Ämne
forms-part-stock-hover = Vad detaljen fräses ur. Inget flyttas: på en skiva av ett annat ämne får detaljen en notis och en knapp som flyttar den
forms-part-stock-any = Vilket ämne som helst
forms-part-stock-any-material = Vilket som helst
forms-part-stock-thickness-hover = Ikryssat: detaljen skärs ur ett ämne med den här tjockleken
forms-part-stock-elsewhere = Den här detaljens skiva är inte av dess ämne
forms-part-stock-move-to = Flytta till { $setup } ({ $stock })
forms-part-stock-move-new = Flytta till en ny uppspänning av { $stock }
forms-part-stock-move-hover = Alla detaljens instanser flyttas; dess genomgående skär följer den skivan
forms-part-mirror-hover = Fräs detaljen spegelvänd kring mittlinjen av dess former; ritningen förblir som den är ritad. Insida förblir insida, medfräsning förblir medfräsning
forms-part-mirror-none = Inte spegelvänd
forms-active = Aktiv
forms-active-hover = Nya operationer hamnar i den aktiva detaljen. Högerklicka på en detalj för att aktivera den
forms-active-yes = ja: nya operationer hamnar här
forms-activate = Aktivera
forms-operations = Operationer
forms-operations-none = inga än
forms-copies-one = en
forms-copies = Instanser
forms-parts-note = Detaljerna fräses en i taget, var och en med sina instanser.
forms-setup = Uppspänning
forms-setup-cut = Fräs den
forms-setup-cut-hover = Av: behålls, men ingen av dess detaljer fräses
forms-setup-cut-check = denna uppspänning och dess detaljer
forms-setup-parts = Detaljer
forms-setup-board = Skiva
forms-setup-board-hover = Baksidan av en annan uppspänning är samma skiva vänd: den delar dess ämne och nollpunkt, och dess skär speglas
forms-setup-board-own = Egen skiva
forms-setup-board-back = Baksidan av { $setup }
forms-setup-turn = Vänd
forms-setup-turn-hover = Hur skivan vänds: kring dess lodräta mittlinje (vänster till höger) eller dess vågräta (nerifrån och upp)
forms-setup-turn-left-right = Vänster till höger
forms-setup-turn-top-bottom = Nerifrån och upp
forms-setup-register = Läggs tillbaka med
forms-setup-register-hover = Styrpinnar i hål på vändaxeln lägger tillbaka skivan exakt; ett anslagshörn kräver att skivans mått är exakt
forms-setup-register-pins = Styrpinnar
forms-setup-register-corner = Ett anslagshörn
forms-setup-dowels = Styrhål
forms-setup-dowels-there = Operation { $number }
forms-setup-add-dowels = Lägg till styrhål
forms-setup-add-dowels-hover = Två hål på vändaxeln, i marginalen, frästa först med { $front }: genom skivan och 8 mm ner i offerskivan, för styrpinnar på 8 mm
forms-setup-back-side = Baksida
forms-setup-back-side-hover = Uppspänningen som är den här skivan vänd, för skär på andra sidan
forms-setup-back-none = Ingen
forms-setup-add-back = Lägg till baksidan
forms-setup-add-back-hover = En ny uppspänning: den här skivan vänd, med en egen detalj. Rita baksidan sedd framifrån, genom skivan: dess skär speglas
forms-setup-dowels-open-hover = Öppna operationen som skär styrhålen
forms-setup-remove-dowels-hover = Ta bort styrhålen: deras operation och deras två cirklar
forms-setup-place-dowels = Placera igen
forms-setup-place-dowels-hover = Flytta styrhålen dit de hör nu, fria från båda sidornas skär som de är nu; en nollpunkt vid första pinnen följer med. Bara innan framsidan fräses: sedan är dess hål borrade
forms-setup-dowels-none = Inga än
forms-setup-dowels-none-hover = Baksidan läggs tillbaka med styrpinnar, och { $front } har inga hål för dem än
forms-shared-with-front = { $back } är skivan från { $front } vänd: den delar dess ämne och nollpunkt. Ändra dem där.
forms-open-front = Öppna { $front }
forms-thinner-after-surfacing = Skivan är { $thickness } tjock efter planfräsningen i { $front }.
forms-setup-make-active = Gör den till aktiv uppspänning, för att ändra skiva och arbetsnollpunkt
forms-remove-setup = Ta bort uppspänning
forms-copies-hover = Detaljen placerad igen: varje instans fräser samma former och operationer, flyttad, vriden eller spegelvänd. Lägg till en från detaljens högerklicksmeny, eller skapa ett rutnät nedan. Klicka på en instans i vyn för att flytta eller vrida den.
forms-instances-none = Ta bort alla
forms-instances-grid = Skapa rutnätet
forms-grid-columns = kolumner
forms-grid-rows = rader
# Instance to instance distance, in X and in Y.
forms-pitch-x = delning X
forms-pitch-y = delning Y
forms-gap = mellanrum
forms-gap-hover = Skapar rutnätet med den delning som lämnar så här mycket mellan grannarnas spår.
forms-order = ordning

# The machine. "Post": the post-processor that writes the G-code.
forms-post = Post
forms-post-yours = { $name } (din)
forms-post-folder-hover = Dina egna postprocessorer läggs i { $folder }
forms-post-builtin-hover = De inbyggda postprocessorerna
forms-gcode-units = G-kodsenheter
forms-gcode-units-hover = Enheterna G-koden skrivs i: mm (G21) eller tum (G20), som din styrning är inställd. Allt annat i projektet förblir i mm
forms-gcode-mm = mm (G21)
forms-gcode-inch = tum (G20)
forms-spindle = Spindel
forms-spindle-cw = medurs (M3)
forms-spindle-ccw = moturs (M4)
forms-max-feed = Max matning
forms-tool-changes = Verktygsbyten
forms-tool-changes-hover = Med flera verktyg: en G-kodfil per verktyg (byt verktyg och nollställ Z mellan filerna), eller en fil med M6-verktygsbyten som ditt sändarprogram hanterar (GRBL själv vägrar M6)
forms-tool-change-files = en fil per verktyg
forms-tool-change-program = en fil med M6 (ditt sändarprogram hanterar bytet)
forms-travel = Slaglängd X Y Z
forms-max-feed-not-set = inte angiven
forms-path-blend = Banutjämning
forms-path-blend-hover = Hur mycket LinuxCNC får runda hörn för att hålla farten (G64 P): 0 stannar i varje hörn; högst 0,05 mm. Utan bock postprocessorns värde.
forms-path-blend-default = { $value } (postprocessorns värde)
forms-travel-not-checked = kontrolleras inte
forms-revert-hover = "{ $name }" har { $value }: klicka för att ta det
forms-post-yours-copied = Din, kopierad till projektet
forms-post-changed = Din postprocessorfil har ändrats
forms-post-update = Uppdatera
forms-post-update-hover = Kopiera postprocessorn som den är nu till projektet
forms-post-file-missing = Din; projektet behåller sin kopia (filen finns inte)

# A tool's values.
forms-tool-type = Typ
forms-diameter = Diameter
forms-diameter-hover = Skärdiametern, inte skaftets: för en V-fräs den bredaste delen av skäret
forms-spindle-speed = Spindelvarvtal
forms-centre-cutting = Centrumskärande
forms-yes = ja
forms-no = nej
forms-unknown = okänt
forms-angle = Vinkel
forms-angle-hover = V:ets toppvinkel; V-gravyr behöver den
forms-tip = Spets
forms-tip-hover = Diametern på den plana spetsen; ej angiven räknas som spetsig
forms-pointed = spetsig
forms-corner-radius = Hörnradie
forms-corner-radius-hover = Radien på de rundade hörnen (torusfräs): reliefer fräses med dess verkliga form, fickor får en hålkäl vid väggarna. Ej angiven: skarpa hörn
forms-square = skarpa

# A rest pass of a pocket: a smaller tool clears what the one before left.
forms-rest-pass-of = operation { $number }
forms-rest-pass-of-named = operation { $number } ({ $name })
forms-rest-pass-facts = { $start }–{ $end } { $unit }, spel { $clearance } { $unit }, { $direction }
forms-rest-pass = Restbearbetning
forms-rest-of = Rest av
forms-rest-of-hover = Den fräser fickans former och djup, och tar bara bort det som verktyget före lämnar
# A button: show the pocket.
forms-open = Öppna
forms-from-pocket = Från fickan
forms-after-tool = Efter verktyg
forms-after-tool-hover = Den tar bort det som detta verktyg lämnar: fickans, eller föregående restbearbetnings
forms-cut-it = Fräs den
forms-cut-it-hover = Av: behålls men fräses inte
forms-rest-pass-note = Fräses efter fickorna intill sin ficka som använder samma verktyg, alla deras restbearbetningar tillsammans: det lilla verktyget sätts i en gång.
forms-remove-rest-pass = Ta bort restbearbetning
forms-floor-pass = Bottenpass
forms-floor-of = Botten av
forms-floor-of-hover = Den fräser V-gravyrens former till dess slutdjup, på avstånd från de sneda väggarna
forms-from-vcarve = Från V-gravyren
forms-floor-pass-facts = { $start }–{ $end } { $unit }, { $inset } { $unit } innanför konturen
forms-floor-pass-note = Fräses före V-gravyrerna intill som använder samma V-fräs, alla deras bottenpass tillsammans. Där pinnfräsen inte når rensar V-fräsen efter längs mittlinjen.
forms-remove-floor-pass = Ta bort bottenpass
forms-floor-hint = Lämnar en del av botten: en på högst { $largest } skulle rensa hela.
forms-floor-hint-library = I ditt bibliotek: { $tools }

# Font styles, headings in the font list.
forms-font-plain = Vanliga
forms-font-script = Skrivstil
forms-font-display = Dekorativa
forms-font-single-line = Enkellinje
forms-font-arabic = Arabiska
forms-explode-dxf = Bryt upp…
forms-explode-dxf-hover = Gör om denna DXF:s former till ritade former som du kan ändra; kopplingen till DXF-filen försvinner

## The Statistics section of an operation (docs/specs/operation-statistics.md)
forms-section-statistics = Statistik
forms-statistics-time = Tid
forms-statistics-length-time = { $length }, { $time }
forms-statistics-cutting = Fräsning
forms-statistics-cutting-hover = Matningsrörelser åt sidan: linjer, bågar, ramper och helixar, mätta i 3D
forms-statistics-plunging = Nedgång
forms-statistics-plunging-hover = Matningsrörelser rakt ner eller upp: nedgångar och borrning
forms-statistics-rapids = Snabbförflyttningar
forms-statistics-rapids-hover = Snabbförflyttningar (G0), uppåt och nedåt medräknade
forms-statistics-lifts = Lyft
forms-statistics-lifts-hover = Hur många gånger verktyget går upp med snabbförflyttning: mellan banorna och vid varje steg av en stegborrning
forms-statistics-copies = För { $copies } instanser, detaljen inräknad.
forms-statistics-generate = Generera (F5) för att se statistiken.
forms-statistics-generating = Genererar…
forms-statistics-failed = Inte genererad: se rapporten.
forms-statistics-off = Av: fräses inte.
forms-statistics-out-of-date = inaktuell
forms-statistics-not-generated = inte genererad
forms-statistics-off-summary = av
forms-statistics-operations-hover = Operationerna och deras restbearbetningar och bottenpass som räknas här: de som fräses
forms-statistics-empty = Inga operationer.
forms-statistics-empty-summary = inga operationer
forms-slot-feed = Matning spår
forms-slot-feed-hover = Matningen för ringarna med hela bredden: den första ringen på varje djup och den första i varje gren. Tom: matningen
forms-slot-step-down = Skärdjup spår
forms-slot-step-down-hover = Ringarna med hela bredden går ner till varje djup i steg som inte är djupare än detta, innan de andra ringarna fräser hela skärdjupet på en gång
forms-pocket-step-down-hover = Det djupaste varje djuppass går; ringarna med sidosteg fräser det på en gång
forms-material-speed-differs = Värdena för { $name } gäller { $rpm } rpm; verktyget går på { $runs }

# Reliefs and their roughing pass (docs/specs/stl-relief.md §9, §14).
forms-relief-depth = Djup
forms-relief-depth-hover = Hur djupt reliefen går: modellens djup. Ändras det här ändras modellen, och varje relief av den
forms-relief-stepover-hover = Avståndet mellan banorna som andel av verktygets diameter: mindre blir slätare och långsammare
forms-relief-ridge = Åsar
forms-relief-ridge-hover = Höjden på åsarna som kulfräsen lämnar mellan sina linjer på plan mark. Under 0,02 mm syns de inte i trä; ett finare sidosteg tar då bara längre tid
forms-relief-deep = { $depth } djupt med bara detta verktyg: lägg till en grovbearbetning (högerklicka på reliefen) så att kulfräsen inte tar allt
forms-section-rim = Kant
forms-rim-none = ingen
forms-rim-summary = { $width } runt { $shape }, ramp { $angle }°
forms-rim-hover = En plan yta på reliefens botten runt om, sedan en ramp upp till skivans yta: modellen står inte i ett dike och varje linje börjar vid ytan
forms-rim-shape = Runt
forms-rim-outline = konturen
forms-rim-box = en rektangel
forms-rim-width = Plan bredd
forms-rim-width-hover = Hur långt den plana ytan på botten når från konturen eller från modellens rektangel
forms-rim-corner = Hörnradie
forms-rim-ramp = Ramp
forms-rim-ramp-hover = Lutningen från den plana kanten upp till skivans yta, räknat från horisontalen: vid 45° når den lika långt ut som reliefen är djup; 90° är en rak vägg
forms-relief-angle-hover = Banornas riktning från X. Banor snett mot modellens långa kanter lämnar färre spår
forms-relief-zigzag-hover = Fram och tillbaka längs banorna, eller varje bana åt samma håll med lyft emellan
forms-roughing-pass = Grovpass
forms-roughing-of = Grovbearbetning av
forms-roughing-of-hover = Reliefen som det här passet grovbearbetar före finbearbetningen
forms-from-relief = Från reliefen
forms-roughing-facts = { $start }–{ $end } { $unit }, banor i { $angle }°
forms-roughing-step-down-hover = Avståndet mellan nivåerna: materialet tas ner en nivå i taget
forms-roughing-allowance = Tillägg
forms-roughing-allowance-hover = Det som lämnas på modellen till finbearbetningen, runt om: även på branta sidor
forms-roughing-note = Fräses precis före reliefen. Det skär aldrig bredare än finbearbetningen når, och programmet kontrolleras så att tillägget lämnas på modellen.
forms-remove-roughing = Ta bort grovpass
forms-smoothing-pass = Utjämningspass
forms-smoothing-of = Utjämning av
forms-smoothing-of-hover = Reliefen som den här passen jämnar ut efter grovpassen
forms-smoothing-facts = { $start }–{ $end } { $unit }
forms-smoothing-angle = Banor i
forms-smoothing-angle-hover = Banornas riktning från X. Tvärs över grovpassens banor tar den bort stegen de lämnar
forms-smoothing-allowance-hover = Det som lämnas på modellen för finbearbetningen, runt om: oftast grovpassens
forms-smoothing-note = Fräses efter grovpassen och före reliefen och följer ytan en gång. Programmet kontrolleras så att tillägget blir kvar på modellen.
forms-remove-smoothing = Ta bort utjämningspassen
forms-add-smoothing = Lägg till utjämningspass
forms-add-smoothing-hover = Grovverktyget följer ytan en gång till, med banorna tvärs över dessa, och tar bort stegen de lämnar i sluttningar
forms-rim-hull = Fylligare
forms-rim-hull-hover = Hur mycket kantens kontur fylls ut: 0 % följer modellens kontur med alla inbuktningar; mer fyller först smala inbuktningar, sedan bredare; 100 % går runt modellen som ett gummiband (dess konvexa hölje). Rampen behåller sin vinkel.
forms-picture-white-high = Vitt är högst
forms-picture-white-high-hover = Bildens vita delar är reliefens topp och det svarta botten; bocka ur för en djupkarta åt andra hållet
forms-picture-smoothing = Utjämning
forms-picture-smoothing-hover = En oskärpa över höjderna, dess radie på skivan: tar bort pixelbrus och ett fotos korn; 0 låter bilden vara som den är
forms-picture-background = Bakgrund
forms-picture-background-hover = De mörkaste gråtonerna upp till den här andelen är bakgrund, inte modellen: konturen går runt resten, och kanten runt den. 0 % tar hela bilden
forms-picture-gamma = Gamma
forms-picture-gamma-hover = Höjderna böjda: över 1 flackare botten och brantare toppar, under 1 tvärtom; 1 som bilden
forms-picture-kind = Typ
forms-picture-kind-hover = Djupkarta: bildens ljusstyrka är höjd. Uppblåst: dess svartvita former, var och en stigande från sin kant, för logotyper och text
forms-picture-kind-depth = Djupkarta
forms-picture-kind-inflate = Uppblåst
forms-picture-threshold = Tröskel
forms-picture-threshold-hover = Gråtoner mörkare än den här är svarta: formerna. Automatisk väljer den ur bilden
forms-picture-automatic = Automatisk
forms-picture-invert = Invertera
forms-picture-invert-hover = Vitt är formen, inte svart
forms-picture-profile = Profil
forms-picture-profile-hover = Hur en form stiger från sin kant: rund, en kudde; rak, en ås längs varje streck, som mejslad
forms-picture-profile-round = Rund
forms-picture-profile-straight = Rak
forms-picture-reach = Räckvidd
forms-picture-reach-hover = Hur långt in från kanten en form fortsätter att stiga: allt bredare planar ut på fullt djup. Automatisk: den bredaste formens halva bredd, så att inget planar ut. För text ungefär ett halvt streck
forms-kind-flute = Räffla
forms-flute-cut-summary = { $depth } djup, ramper { $start } / { $end }, { $shape }
forms-flute-start-hover = Var räfflans ändar ligger, räknat från ämnets ovansida: 0 för ovansidan, mer för en räffla i en fickas botten
forms-flute-depth = Djup
forms-flute-depth-hover = Hur djup räfflan är på mitten, räknat från ämnets ovansida
forms-flute-width-value = { $width } bred upptill
forms-flute-passes-hover = Av: hela räfflan i ett pass. På: lika pass, inte djupare än detta, alla med samma ramper
forms-flute-ramp-start = Startramp
forms-flute-ramp-start-hover = Hur långt längs formen från dess första ände (som den ritades) räfflan når sitt djup. 0: en rak ände
forms-flute-ramp-end = Slutramp
forms-flute-ramp-end-hover = Hur långt före formens sista ände räfflan börjar stiga. 0: en rak ände
forms-flute-ramp = Ramp
forms-flute-ramp-hover = Rak: en jämn lutning. Böjd: brantast vid ytan och mjukt ned i botten, så ingen linje syns där rampen slutar
forms-ramp-straight = raka
forms-ramp-curved = böjda
forms-kind-pattern = Mönster
forms-section-pattern = Mönster
forms-pattern = Mönster
forms-pattern-summary = { $kind }, { $spacing } isär
forms-pattern-lines = linjer
forms-pattern-cross = korsrutor
forms-pattern-rings = ringar
forms-pattern-waves = vågor
forms-pattern-spacing = Avstånd
forms-pattern-spacing-hover = Från ett spårs mitt till nästa
forms-pattern-angle = Vinkel
forms-pattern-angle-hover = Linjernas riktning från X-axeln, moturs
forms-pattern-between = Vinkel emellan
forms-pattern-between-hover = Vinkeln mellan de två linjeskarorna: 90° ger rutor, 60° romber
forms-pattern-wavelength = Våglängd
forms-pattern-height = Höjd
forms-pattern-height-hover = Vågens höjd, från topp till botten
forms-pattern-inside = Innanför kanten
forms-pattern-inside-hover = På: spåren slutar en halv spårbredd innanför linjen och undviker hålen. Av: de går ända fram till linjen
forms-pattern-cut-summary = { $depth } djupa
forms-pattern-width-value = varje spår { $width } brett upptill
forms-pattern-ends = Ändar
forms-pattern-ends-hover = 0: raka ändar. Mer: varje spår rampar in och ut över den här längden och slutar i en spets med en V-fräs
forms-kind-prism = Prisma
forms-prism-cut-summary = kanter som djupast { $depth }, { $direction }
forms-prism-start-hover = Var ytan ligger, räknat från ämnets ovansida: 0 för ovansidan, mer för ett prisma i en fickas botten
forms-prism-max-depth = Största djup
forms-prism-max-depth-hover = Av: kanterna går så djupt som formerna och fräsens kon kräver, åsen vid ytan. På: inte djupare än detta, toppen plan: fasade former
forms-prism-flat-top = Plan topp
forms-prism-deepest-value = kanter som djupast { $depth } med { $angle }°-fräsen
forms-pattern-dashes = streck
forms-pattern-herringbone = fiskben
forms-pattern-scales = fjäll
forms-pattern-sunburst = solfjäder
forms-pattern-length = Strecklängd
forms-pattern-gap = Mellanrum
forms-pattern-radius = Radie
forms-pattern-pitch = Delning
forms-pattern-pitch-hover = Avståndet mellan strecken runt varje ring
forms-pattern-whole = Bara hela streck
forms-pattern-whole-hover = På: ett streck som kanten eller ett hål skulle skära bort utelämnas, så varje streck behåller båda spetsiga ändarna. Av: strecken klipps vid kanten
forms-kind-moulding = Profilering
forms-moulding-cove = hålkäl
forms-moulding-roundover = rundning
forms-moulding-ogee = karnis
forms-moulding-bead = rundstav
forms-moulding-flute = räffla
forms-moulding-shape = ritad form
forms-moulding-left = till vänster om banan
forms-moulding-right = till höger om banan
forms-moulding-summary = { $profile }, { $side }
forms-section-profile = Profil
forms-moulding-profile = Profil
forms-moulding-width = Bredd
forms-moulding-shape-id = Form
forms-moulding-shape-hover = Den ritade öppna formen läst som tvärsnitt: åt höger tvärs över, uppåt; rita den som konstruktionsgeometri
forms-moulding-side-hover = Var profilen ligger: utanför eller innanför en sluten bana, till vänster eller höger om en öppen som den ritades
forms-moulding-square = raka
forms-moulding-round = runda
forms-moulding-taper = avklingande
forms-moulding-ends = Ändar
forms-moulding-ends-hover = Hur profileringen slutar på en öppen bana: rakt till änden, vriden runt ändpunkten som en stoppad fräs lämnar den, eller avklingande in i brädan
forms-moulding-taper-length = Avklingningslängd
forms-moulding-cut-summary = stegning { $stepover }, { $direction }
forms-moulding-stepover = Stegning
forms-moulding-stepover-hover = Avståndet mellan banorna tvärs profilen: mindre ger slätare
forms-moulding-preview-hover = Profilen i genomskärning, skalenlig: brädan med profilen fräst i sig, banan vid markeringen
forms-section-pieces = Bitar
forms-pieces-on = Fräs i bitar
forms-pieces-on-hover = En form större än dina skivor, fräst som ett pussel: skarvar delar den i bitar som var och en får plats på en skiva, sammanfogade med knoppar eller tappar. Varje bit är ett eget program.
forms-pieces-off = en skiva
forms-pieces-board = Skivor
forms-pieces-board-hover = Skivorna du har: varje bit, med sina fogar och marginalen, får plats på en.
forms-pieces-grid = Rutnät
forms-pieces-grid-auto = Så få som får plats
forms-pieces-joint = Fog
forms-pieces-knobs = Pusselknoppar
forms-pieces-fingers = Tappar
forms-pieces-size = Fogstorlek
forms-pieces-size-hover = En knopps huvud tvärs över, eller en tapps längd. Den snävaste kurvan måste passa utskärningsverktyget: för knoppar får verktygsradien plus spelet vara högst en femtedel av storleken.
forms-pieces-spacing = Avstånd
forms-pieces-spacing-hover = Från knopp till knopp, eller en tapp och ett mellanrum, längs en skarv: minst två fogstorlekar.
forms-pieces-clearance = Spel
forms-pieces-clearance-hover = Utrymmet mellan två bitar vid en skarv, för limmet. Varje bit ger hälften.
forms-pieces-shift-x = Skarv { $seam } längs X
forms-pieces-shift-y = Skarv { $seam } längs Y
forms-pieces-shift-hover = Flytta skarven från dess jämna plats, för att hålla den borta från en bokstav eller ett smalt ställe.
