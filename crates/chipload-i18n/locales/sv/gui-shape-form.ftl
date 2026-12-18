# The form for a drawn shape's values, and the lines about an imported shape
# (crates/chipload-gui/src/shape_form.rs).

# The form's heading: the kind of shape and its id (S3).
shape-form-title-path = bana S{ $id }
shape-form-title-circle = Cirkel S{ $id }
shape-form-title-rectangle = Rektangel S{ $id }
shape-form-title-polyline = Polylinje S{ $id }

# The drawing layer the shape is on.
shape-form-layer = Lager
shape-form-radius = Radie
shape-form-length = Längd (X)
shape-form-width = Bredd (Y)
shape-form-angle = Vinkel
# Whether the polyline is a closed loop; the checkbox's text follows.
shape-form-closed = Sluten
shape-form-closed-checkbox = tillbaka till första punkten
shape-form-start-direction = Startriktning
shape-form-end-direction = Slutriktning
shape-form-direction-automatic = automatisk
shape-form-direction-set = Ange
shape-form-direction-set-hover = Ge änden en egen riktning, med den den har nu som start (grader, 0 = +X, moturs)
shape-form-direction-auto = Auto
shape-form-direction-auto-hover = Tillbaka till riktningen som dess ändstycke ger
shape-form-direction-along = Längs det som möter
shape-form-direction-along-hover = Fortsätt linjen, bågen, polylinjen eller splinen som slutar i punkten, utan knyck
shape-form-directions-dropped = Sluten har splinen inga ändar: dess ändriktningar är borta
# Del is the keyboard key.
shape-form-delete = Radera form  (Del)
shape-form-delete-hover = Operationer som använder den flaggas tills deras geometri har valts igen

# How to edit a selected polyline on the canvas. A bulge bends a segment into an arc;
# Alt and Shift are keyboard keys.
shape-form-polyline-help = På ritytan: dra en fyrkant för att flytta en punkt (Shift: 15°-steg) · Ctrl+klicka på fyrkanter för att välja flera, dra en för att flytta dem tillsammans · dra en linje (eller dess runda mitthandtag) för att flytta det segmentet · Ctrl+dra för att infoga en ny punkt där · Shift+dra för att böja segmentet till en båge (bukt) · den streckade rutan flyttar, vrider och skalar den · Alt: ingen fästning

shape-form-corner-radius = Hörnradie
shape-form-corner-radius-hover = Rundar alla fyra hörnen; högst halva den kortare sidan. Negativ: hålkälar, varje hörn bortskuret av en båge med centrum i hörnet
# A button that sets the corner radius back to 0.
shape-form-reset = Återställ
shape-form-sharp-corners = Skarpa hörn
# The centre point of a circle or rectangle.
shape-form-centre = Centrum

# The column of the points table: how much the segment to the next point is bent.
shape-form-bulge = Bukt
shape-form-bulge-hover = Böjningen av segmentet till nästa punkt: 0 rakt, 1 en halvcirkel (moturs), -1 åt andra hållet
shape-form-insert-point = Infoga en punkt efter denna
shape-form-delete-point = Radera denna punkt

# An imported shape (from a DXF) can't be edited.
shape-form-imported = Form S{ $id } (importerad, skrivskyddad)
# The DXF entity the shape comes from: its type (LINE, ARC, …) and handle.
shape-form-imported-from = Lager { $layer }, { $entity } { $handle }
# Shown when the DXF entity's type is not known.
shape-form-entity = objekt
shape-form-position = Position
shape-form-position-hover = Den valda punkten på ramen runt den (först det nedre vänstra hörnet); ett inskrivet värde flyttar den dit
shape-form-relative = Relativt
shape-form-relative-hover = Markerad: de inskrivna talen flyttar markeringen så mycket. Omarkerad: de placerar den valda punkten på dess ram
shape-form-anchor-hover = Klicka på en punkt på ramen runt markeringen: ett hörn, mitten av en sida eller mitten. X och Y gäller den punkten
shape-form-size = Storlek
shape-form-size-hover = Bredden och höjden på rutan runt den; ett inskrivet värde skalar kring rutans mitt
shape-form-keep-proportions = Behåll proportioner
shape-form-keep-proportions-hover = Ikryssad: en ny bredd eller höjd skalar jämnt. Ej ikryssad: den sträcks bara åt ett håll; cirklar blir då ellipser, bågar polylinjer som följer den sträckta kurvan, och hörnradier står kvar
shape-form-keep-sides-hover = Markerad: en ny längd ändrar bredden i samma proportion, och en ny bredd längden
shape-form-turn = Vrid
shape-form-turn-ccw-hover = Vrid ett kvarts varv moturs kring mitten av rutan
shape-form-turn-cw-hover = Vrid ett kvarts varv medurs kring mitten av rutan
shape-form-turn-by = med{" "}
shape-form-turn-by-hover = Skriv en vinkel och tryck Enter för att vrida den så mycket (moturs; negativt vrider medurs)
shape-form-name = Namn
shape-form-name-hover = Dess namn i bläddraren; tomt: visas med sitt nummer
shape-form-title-slot = Spår S{ $id }
shape-form-title-polygon = Polygon S{ $id }
shape-form-sides = Sidor
shape-form-polygon-radius = Radie
shape-form-polygon-radius-hover = Från centrum till ett hörn
shape-form-across-flats = Nyckelvidd
shape-form-across-flats-hover = Från en sida till den motsatta (två gånger avståndet från centrum till en sidas mitt); ändrar radien
shape-form-title-star = Stjärna S{ $id }
shape-form-star = Stjärna
shape-form-star-checkbox = Innerhörn mellan uddarna
shape-form-star-hover = En stjärna: ett innerhörn mellan varje två uddar. Avmarkerad en regelbunden polygon med samma uddar
shape-form-points = Uddar
shape-form-inner = Innerradie
shape-form-inner-hover = Hur långt från centrum hörnen mellan uddarna ligger; mindre än radien
shape-form-ratio = Förhållande
shape-form-ratio-hover = Innerradien som andel av radien: 0,382 den klassiska femuddiga stjärnan. Behålls när radien ändras
shape-form-polygon-angle = Vinkel
shape-form-polygon-angle-hover = Dit första hörnet pekar, moturs från +X
shape-form-title-spline = Spline S{ $id }
shape-form-title-ellipse = Ellips S{ $id }
shape-form-corner-radius-column = Radie
shape-form-corner-radius-column-hover = En radie i ett hörn rundar det med en båge som tangerar båda sidorna; punkten ligger kvar i det skarpa hörnet. 0: skarpt. Negativ: en hålkäl, hörnet bortskuret av en båge av den storleken med centrum i hörnet (mellan raka sidor)
shape-form-corner-radius-none = Inget hörn att runda här: sidorna möts mjukt, eller fortsätter rakt fram eller rakt tillbaka
shape-form-corners = Hörn
shape-form-each-corner = Varje hörn
shape-form-each-corner-hover = Ikryssad: en radie per hörn, numrerade moturs från det första (för en rektangel: från det nedre vänstra vid 0°). Ej ikryssad: en radie för alla hörn
