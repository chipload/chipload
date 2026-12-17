# Glossary for translators

The words the app uses for machining, fixed before the texts are translated
(docs/specs/translations.md decision 7), so a term reads the same in every window. Taken
from the trade's own use in each language: tooling makers' catalogues, controller manuals
and machining textbooks. Never from another CAM program's translation.

**Status: draft (2026-10-24), not yet reviewed by native speakers who machine.** A
correction here is a correction everywhere: change the term, then every text using it.

## Style

| | Address | Buttons and menu items | Notes |
|---|---|---|---|
| de | *Sie* | infinitive: *Speichern*, *Werkzeugweg berechnen* | nouns capitalised, as always |
| fr | *vous* | infinitive: *Enregistrer* | space before `: ; ! ?` (non-breaking where possible) |
| es | *tú* | infinitive: *Guardar* | |
| it | *tu* | imperative: *Salva*, *Apri* | |
| sv | *du* | imperative: *Spara*, *Beräkna verktygsbana* | |

- Keep it short: labels sit left of fields in a narrow panel. Prefer the shorter of two
  correct words.
- Units, G-code words (G0, G2, M3), file extensions and the names GRBL, LinuxCNC, Mach3 and
  Chipload are never translated.
- Numbers keep the decimal point (decision 6).

## Terms

| English | Deutsch | Français | Español | Italiano | Svenska |
|---|---|---|---|---|---|
| project | Projekt | projet | proyecto | progetto | projekt |
| part (a group of operations) | Teil | pièce | pieza | pezzo | detalj |
| instance (a part placed again: moved, turned or mirrored) | Instanz | instance | instancia | istanza | instans |
| nest (place every instance on a board, close together) | verschachteln | imbriquer | anidar | annidare | nästla |
| setup (one board clamped once, a program of its own) | Aufspannung | montage | sujeción | piazzamento | uppspänning |
| back side (a setup that is a board turned over) | Rückseite | verso | reverso | retro | baksida |
| turn over (a board) | wenden | retourner | dar la vuelta | capovolgere | vända |
| dowel pin / dowel hole | Passstift / Passstiftbohrung | goupille / trou de goupille | pasador / agujero de pasador | spina / foro per spina | styrpinne / styrhål |
| piece (of a setup cut as a puzzle) / seam / joint / knob / finger | Stück / Naht / Verbindung / Nase / Zinke | morceau / joint / assemblage / tenon / doigt | trozo / junta / unión / lengüeta / dedo | tassello / giunta / incastro / dente / dito | bit / skarv / fog / knopp / tapp |
| floor pass (V-carve) | Bodendurchgang | passe de fond | pasada de fondo | passata di fondo | bottenpass |
| operation | Bearbeitung | opération | operación | lavorazione | operation |
| drawing | Zeichnung | dessin | dibujo | disegno | ritning |
| layer | Layer | calque | capa | layer | lager |
| shape | Form | forme | forma | forma | form |
| explode (a DXF into shapes) | auflösen | décomposer | descomponer | esplodi / esplodere | bryt upp |
| join (ends) | verbinden | joindre | unir | unisci / unire | foga ihop |
| gap (between ends) | Abstand | écart | separación | distanza | glapp |
| contour | Kontur | contour | contorno | contorno | kontur |
| profile (operation) | Konturfräsen | Contour | contorneado | contornatura | konturfräsning |
| pocket | Tasche | poche | cajera | tasca | ficka |
| island (in a pocket) | Insel | îlot | isla | isola | ö |
| slot (a full-width cut: profile, a pocket's first ring) | Nut | rainure | ranura | cava | spår |
| clearing (a cut at a stepover: a pocket's rings) | Räumen | évidement | vaciado | svuotamento | urfräsning |
| cutting data (a tool's values per material) | Schnittdaten | données de coupe | datos de corte | dati di taglio | skärdata |
| any material (the row used without one) | jedes Material | tout matériau | cualquier material | qualsiasi materiale | alla material |
| V-carve | V-Gravur | gravure en V | tallado en V | incisione a V | V-gravyr |
| follow path | Pfad folgen | suivi de tracé | seguir trayectoria | segui percorso | följ bana |
| holes | Bohrungen | perçages | taladros | fori | hål |
| drill (cycle) | bohren | percer | taladrar | forare | borra |
| bore (helical) | Helixbohren | alésage hélicoïdal | taladrado helicoidal | foratura elicoidale | helixborrning |
| surfacing | Planfräsen | surfaçage | planeado | spianatura | planfräsning |
| spoilboard | Opferplatte | martyr | tablero de sacrificio | piano di sacrificio | offerskiva |
| stock | Rohteil | brut | material en bruto | grezzo | ämne |
| material (library: your feeds per tool) | Material | matériau | material | materiale | material |
| work zero | Werkstücknullpunkt | origine pièce | cero pieza | zero pezzo | arbetsnollpunkt |
| safe height | Sicherheitshöhe | hauteur de sécurité | altura de seguridad | quota di sicurezza | säker höjd |
| tool | Werkzeug | outil | herramienta | utensile | verktyg |
| end mill | Schaftfräser | fraise | fresa | fresa | pinnfräs |
| V-bit | V-Fräser | fraise à graver en V | fresa en V | fresa a V | V-fräs |
| bull nose / corner radius (an end mill with round corners) | Torusfräser / Eckenradius | fraise torique / rayon de coin | fresa tórica / radio de esquina | fresa torica / raggio di spigolo | torusfräs / hörnradie |
| tool library | Werkzeugbibliothek | bibliothèque d'outils | biblioteca de herramientas | libreria utensili | verktygsbibliotek |
| machine | Maschine | machine | máquina | macchina | maskin |
| spindle | Spindel | broche | husillo | mandrino | spindel |
| spindle speed (rpm) | Drehzahl | vitesse de broche | velocidad del husillo | velocità mandrino | spindelvarvtal |
| feed | Vorschub | avance | avance | avanzamento | matning |
| plunge (feed) | Eintauchen | plongée | penetración | affondamento | nedmatning |
| chip load | Zahnvorschub | avance par dent | avance por diente | avanzamento per dente | matning per tand |
| flutes | Schneiden | dents | filos | taglienti | skär |
| depth per pass (step down) | Zustellung | profondeur de passe | profundidad de pasada | profondità di passata | skärdjup |
| step over | seitliche Zustellung | pas latéral | paso lateral | passo laterale | sidosteg |
| climb milling | Gleichlauf | en avalant | en concordancia | concorde | medfräsning |
| conventional milling | Gegenlauf | en opposition | en oposición | discorde | motfräsning |
| inside / outside / on the line | innen / außen / auf der Linie | intérieur / extérieur / sur la ligne | interior / exterior / sobre la línea | interno / esterno / sulla linea | insida / utsida / på linjen (the user, 2026-11-03) |
| tabs | Haltestege | attaches | puentes | ponticelli | bryggor |
| ramp | Rampe | rampe | rampa | rampa | ramp |
| helix (entry) | Helix | hélice | hélice | elica | helix |
| finishing pass | Schlichtgang | passe de finition | pasada de acabado | passata di finitura | finskär |
| onion skin | Restschicht | peau d'oignon | piel de cebolla | strato sottile | tunt skikt |
| dogbone | Dogbone | dogbone | dogbone | dogbone | dogbone |
| T-bone | T-Bone | T-bone | T-bone | T-bone | T-bone |
| rest machining | Restbearbeitung | reprise des restes | mecanizado de restos | ripresa dei residui | restbearbetning |
| toolpath | Werkzeugweg | parcours d'outil | trayectoria | percorso utensile | verktygsbana |
| rapid (move) | Eilgang | déplacement rapide | movimiento rápido | rapido | snabbförflyttning |
| generate (the toolpath) | berechnen | calculer | calcular | calcolare | beräkna |
| G-code | G-Code | G-code | código G | G-code | G-kod |
| post-processor | Postprozessor | post-processeur | postprocesador | post-processore | postprocessor |
| setup sheet | Einrichteblatt | fiche de réglage | hoja de preparación | scheda di attrezzaggio | uppsättningsblad |
| air cut | Luftschnitt | usinage à vide | corte en vacío | taglio in aria | luftkörning |
| simulation | Simulation | simulation | simulación | simulazione | simulering |
| material left | Restmaterial | matière restante | material restante | materiale residuo | kvarvarande material |
| cycle time | Bearbeitungszeit | temps de cycle | tiempo de ciclo | tempo ciclo | cykeltid |
| problem (in the project) | Problem | problème | problema | problema | problem |
| Browser (the tree panel) | Browser | navigateur | navegador | browser | bläddrare |
| copies (grid) | Kopien | copies | copias | copie | kopior |
| traced picture | nachgezeichnetes Bild | image vectorisée | imagen vectorizada | immagine vettorizzata | spårad bild |
| centre line | Mittellinie | ligne médiane | línea central | linea mediana | mittlinje |
| job settings | Jobeinstellungen | paramètres d'usinage | ajustes del trabajo | impostazioni lavoro | jobbinställningar |
| ribbon groups (FILE, DRAW, OPERATION, LIBRARY, VIEW) | Datei, Zeichnen, Bearbeitung, Bibliothek, Ansicht | Fichier, Dessiner, Opération, Bibliothèque, Vue | Archivo, Dibujar, Operación, Biblioteca, Vista | File, Disegna, Lavorazione, Libreria, Vista | Arkiv, Rita, Operation, Bibliotek, Visa |
| oversize (cuts more, past the line) | Übermaß | surcote | holgura | maggiorazione | spel (the user, 2026-11-03; *förskjutning* is the drawing's offset) |
| rest pass | Restdurchgang | passe de reprise | pasada de restos | passata di ripresa | restbearbetning |
| lead (in/out) | Anfahrt | approche | aproximación | raccordo | inkörning |
| pecks (drilling) | Entspanen | débourrages | picoteo | a passi | stegborrning |

**Oversize is not stock to leave.** The usual words for stock to leave (*Aufmaß*,
*surépaisseur*, *sobrematerial*, *sovrametallo*, *övermått*) mean the opposite sign, so
they are never used for it.

## Russian (ru)

Draft, pending review by a Russian-speaking machinist. Use neutral, concise wording;
buttons use infinitives. Keep controller commands, identifiers, file names and user
names unchanged. Numbers display a decimal point; input also accepts a decimal comma.

| English | Русский |
|---|---|
| project / part / setup / operation | проект / деталь / установ / операция |
| instance (a part placed again) | экземпляр |
| nest (place every instance on a board) / nesting | раскроить / раскрой |
| piece (of a setup cut as a puzzle) / seam / joint / knob / finger | фрагмент / шов / соединение / замок / шип |
| drawing / layer / shape / contour | чертёж / слой / объект / контур |
| profile / pocket / island | обработка контура / выборка кармана / остров |
| slot / clearing | паз / выборка |
| cutting data / any material | режимы резания / любой материал |
| V-carve / follow path / surfacing | V-гравировка / вдоль линии / торцевание |
| drill / helical bore | сверление / винтовое фрезерование отверстия |
| stock / spoilboard / work zero | заготовка / жертвенный стол / ноль детали |
| back side / turn over / dowel pin | обратная сторона / перевернуть / установочный штифт |
| tool / end mill / V-bit | инструмент / концевая фреза / V-образная фреза |
| bull nose / corner radius | торовая фреза / радиус угла |
| spindle speed / feed / plunge feed | обороты шпинделя / подача / подача врезания |
| chip load / flutes | подача на зуб / число зубьев |
| step down / step over | глубина за проход / боковой шаг |
| climb / conventional milling | попутное / встречное фрезерование |
| inside / outside / on the line | внутри / снаружи / по линии |
| tabs / onion skin | перемычки / остаточный слой |
| ramp / helix entry | наклонное / винтовое врезание |
| finishing pass / stock to leave | чистовой проход / припуск |
| oversize (clearance) | перерез |
| dogbone / T-bone | разгрузка dogbone / T-bone |
| rest machining / floor pass | доработка остатка / обработка дна |
| toolpath / rapid move / safe height | траектория / быстрый ход / безопасная высота |
| setup sheet / air cut | карта наладки / пробный прогон над заготовкой без резания |
| Browser / construction geometry | дерево проекта / вспомогательная геометрия |

Positive **перерез** removes more material (a larger pocket or smaller part), not a
positive finishing allowance. **Припуск** is reserved for material left for a later cut.

## Suggestions for reviewers (other languages)

Raised by the translators, not yet applied; a native speaker who machines decides.

- **de:** onion skin *Restschicht* sits close to *Restmaterial*, *Restbearbeitung*,
  *Restdurchgang*: *Haut*? Step over could be shortened to *Seitl. Zustellung* in labels.
- **fr:** *navigateur* reads as a web browser: *arborescence*? Rest machining simply
  *reprise*; V-bit shorter as *fraise en V*; spoilboard *plateau martyr*.
- **es:** follow path *seguir trayectoria* reads as "follow the toolpath": *seguir línea*?
  Pocket *cajera* is Spain's word; *vaciado* or *cavidad* in Latin America. Stock: allow
  *material* alone in labels.
- **it:** onion skin *pelle* or *strato di fondo*; plunge *tuffo*; spoilboard also *martire*.
- **sv:** flutes *antal skär* (not to mix with *finskär*); Browser *projektträd*; setup sheet
  *riggningsblad*; traced picture *vektoriserad bild*.

## Chinese, Simplified (zh)

Translated by a CNC machinist (ex-ArtCAM user, Baoyuan/LNC controller), tested on real
machines by Chinese users. Use concise wording; buttons use short verbs/nouns. Keep
controller commands, identifiers, file names and user names unchanged. Numbers display
a decimal point; a decimal comma is not accepted in Chinese input.

| English | 简体中文 |
|---|---|
| project / part / setup / operation | 项目 / 部件 / 装夹 / 工序 |
| instance (a part placed again) / copies | 实例 / 副本 |
| nest (place every instance on a board) / nesting | 排样 / 排样 |
| piece (of a setup cut as a puzzle) / seam / joint / knob / finger | 拼块 / 接缝 / 拼接 / 拼图扣 / 榫指 |
| drawing / layer / shape / contour | 图纸 / 图层 / 图形 / 轮廓 |
| profile / pocket / island | 轮廓加工 / 挖槽 / 岛屿 |
| slot / clearing | 槽 / 清料 |
| cutting data / any material | 切削参数 / 任意材料 |
| V-carve / follow path / surfacing | V 型雕刻 / 沿路径 / 表面铣 |
| drill / helical bore | 钻孔 / 螺旋镗孔 |
| stock / spoilboard / work zero | 毛坯 / 垫板 / 工件零点 |
| back side / turn over / dowel pin | 背面 / 翻面 / 定位销 |
| tool / end mill / V-bit | 刀具 / 立铣刀 / V 型刀 |
| bull nose / corner radius | 圆鼻刀 / 圆角半径 |
| spindle speed / feed / plunge feed | 主轴转速 / 进给 / 下刀进给 |
| chip load / flutes | 每齿进给 / 刃数 |
| step down / step over | 每层切深 / 步距 |
| climb / conventional milling | 顺铣 / 逆铣 |
| inside / outside / on the line | 内侧 / 外侧 / 沿线 |
| tabs / onion skin | 连接桥 / 洋葱皮 |
| ramp / helix entry | 斜坡 / 螺旋 |
| finishing pass / oversize (clearance) | 精修 / 超切量 |
| dogbone / T-bone | 狗骨让位 / T 形让位 |
| rest machining / floor pass | 残料精修 / 槽底精修 |
| toolpath / rapid move / safe height | 刀路 / 快移 / 安全高度 Z |
| setup sheet / air cut | 工艺单 / 空切 |
| Browser / construction geometry | 浏览器 / 构造线 |
| relief / inlay | 浮雕 / 镶嵌 |
| cove (negative fillet radius) | 内弧 |

Notes:
- **连接桥** (tabs): the bridges holding a part in the sheet. Also heard as 留桥;
  连接桥 was chosen for clarity.
- **超切量** (oversize/clearance) removes *more* material (a larger pocket or smaller
  part) — the opposite sign of a "stock to leave" 预留量, which is never used.
- **内弧** (cove) is a negative fillet radius cutting the corner inward; a positive
  radius is 圆角.
- Browser is kept as 浏览器 (the tree panel), not 资源管理器.
