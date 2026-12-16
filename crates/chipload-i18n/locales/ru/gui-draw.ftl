draw-status-circle-start = Окружность: укажите центр (сетка { $grid }, Esc — отмена)
draw-status-circle = Окружность радиусом { $radius }: укажите точку на окружности (сетка { $grid }, Esc — отмена)
draw-status-rectangle-start = Прямоугольник: укажите угол (сетка { $grid }, Esc — отмена)
draw-status-ellipse-start = Эллипс: укажите угол его рамки (сетка { $grid }, Esc — отмена)
draw-status-rectangle = Прямоугольник { $length } x { $width }: укажите противоположный угол (сетка { $grid }, Esc — отмена)
draw-status-ellipse = Эллипс { $length } x { $width }: укажите противоположный угол его рамки (сетка { $grid }, Esc — отмена)
draw-status-polyline-start = Полилиния, { $count ->
    [one] { $count } точка
    [few] { $count } точки
   *[other] { $count } точек
}: укажите первую точку (сетка { $grid }, Esc — отмена)
draw-status-polyline = Полилиния, { $count ->
    [one] { $count } точка
    [few] { $count } точки
   *[other] { $count } точек
}: укажите следующую точку; Enter или двойной щелчок — завершить без замыкания, первая точка — замкнуть, Backspace — удалить последнюю точку (сетка { $grid }, Esc — отмена)
draw-no-size-circle = окружность нулевого размера
draw-no-size-rectangle = прямоугольник нулевого размера
draw-no-size-ellipse = эллипс нулевого размера
draw-polyline-too-short = для полилинии нужны хотя бы 2 точки
draw-arc-behind = касательная дуга не дойдёт до точки прямо позади: щёлкните сбоку или переключитесь на линии (L)
draw-snap-end = конец №{ $contour }
draw-snap-centre = центр №{ $contour }
draw-snap-middle = середина №{ $contour }
draw-snap-intersection = пересечение №{ $contour } и №{ $other }
draw-snap-intersection-self = пересечение на №{ $contour }
draw-snap-quadrant = квадрант №{ $contour }
draw-snap-perpendicular = перпендикуляр к №{ $contour }
draw-snap-tangent = касательная к №{ $contour }
draw-snap-nearest = на №{ $contour }
draw-entry-unreadable = не удалось распознать: введите x,y  @dx,dy  длину или длина<угол
draw-entry-needs-point = первая точка: введите x,y
draw-entry-no-direction = отведите курсор от последней точки, чтобы задать направление
draw-status-arc-start = Дуга: укажите начало (сетка { $grid }, Esc — отмена)
draw-status-arc-end = Дуга, хорда { $length }: укажите конец (сетка { $grid }, Esc — отмена)
draw-status-arc = Дуга радиусом { $radius }: укажите точку на дуге или введите радиус (сетка { $grid }, Esc — отмена)
draw-status-slot-start = Паз: укажите центр одного конца (сетка { $grid }, Esc — отмена)
draw-status-slot-end = Паз, между концами { $length }: укажите центр другого конца (сетка { $grid }, Esc — отмена)
draw-status-slot = Паз шириной { $width }: укажите или введите ширину (сетка { $grid }, Esc — отмена)
draw-arc-on-a-line = три точки лежат на одной прямой: используйте полилинию
draw-no-size-slot = паз нулевой длины или ширины
draw-entry-radius-too-small = радиус должен быть не меньше половины расстояния между концами
draw-entry-no-side = переместите курсор в сторону выпуклости дуги
draw-status-polygon-start = Многоугольник: укажите центр (сетка { $grid }, Esc — отмена)
draw-status-polygon = Многоугольник радиусом { $radius }: укажите вершину (сетка { $grid }, Esc — отмена)
modify-offset-pick = Смещение: выделите объекты (щелчок; Ctrl — добавить), Esc — завершить
modify-offset-status = Смещение { $distance } { $side }: щёлкните или введите расстояние (Alt — без сетки, Esc — завершить)
modify-offset-done = { $count ->
    [one] Добавлено смещение
    [few] Добавлено { $count } смещения
   *[other] Добавлено { $count } смещений
} на { $distance }.
modify-side-outside = наружу
modify-side-inside = внутрь
modify-side-left = влево
modify-side-right = вправо
modify-corners-round = Скруглённые углы
modify-corners-sharp = Острые углы
modify-corners-hover = Скруглённые: точное смещение, с дугами вокруг углов. Острые: стороны продлеваются до пересечения, как у рамки.
modify-offset-count = Количество
modify-fillet-status = Скругление: нажмите на угол (Shift+щелчок — все углы фигуры) или на фигуру, затем на другую, чтобы скруглить между ними; отрицательный радиус делает выкружки; Esc — завершить
modify-chamfer-status = Фаска: нажмите на угол (Shift+щелчок — все углы фигуры) или на линию, затем на другую, чтобы срезать между ними; Esc — завершить
modify-between-second = Теперь нажмите на вторую фигуру, на сохраняемой части; Esc — забыть первую
modify-fillet-radius = Радиус
modify-fillet-radius-hover = 0 снова делает угол острым. Отрицательный: выкружка, угол вырезан дугой такого радиуса с центром в нём (между прямыми сторонами)
modify-chamfer-distance = Расстояние
modify-trim-status = Обрезка: нажмите на удаляемый участок начерченного объекта; предпросмотр до щелчка (Esc — завершить)
modify-extend-status = Продление: нажмите рядом с концом разомкнутого объекта, чтобы продлить его до следующего объекта (Esc — завершить)
modify-break-status = Разрыв: нажмите на начерченный объект в месте разрыва (Esc — завершить)
modify-extend-closed = у замкнутого объекта нет конца для продления
modify-combine-pick = Сначала выделите хотя бы два замкнутых начерченных объекта
modify-subtract-status = Вычитание: нажмите на объект, из которого нужно вычесть выделенные (Esc — завершить)
modify-construction-on = Следующие объекты — вспомогательная геометрия (K — выключить).
modify-construction-off = Следующие объекты — обычная геометрия.
modify-array-pick = Сначала выделите начерченные объекты для копирования
modify-array-status = Массив: задайте копии в разделе «Выделение», затем нажмите «Создать» (Esc — завершить)
modify-polar-status = Круговой массив: укажите центр, задайте копии в разделе «Выделение», затем нажмите «Создать» (Esc — завершить)
array-columns = Столбцы
array-rows = Строки
array-dx = Шаг столбцов
array-dy = Шаг строк
array-count = Количество
array-center = Центр
array-angle = Угол
array-angle-hover = 360° — равномерно по окружности; меньше — первая и последняя копии на концах дуги; отрицательный — по часовой стрелке
array-step = Шаг
array-step-hover = От одной копии до следующей, по X и Y
array-rotate = Поворачивать копии
array-create = Создать
arrange-align = Выровнять
arrange-left = По левым краям
arrange-centre = По центрам по горизонтали
arrange-right = По правым краям
arrange-top = По верхним краям
arrange-middle = По центрам по вертикали
arrange-bottom = По нижним краям
arrange-stock = По заготовке
arrange-stock-hover = Выровнять по краям или центру заготовки, а не друг по другу
arrange-first-hover = Первая выбранная фигура остаётся на месте, остальные выравниваются по ней
arrange-all-hover = Выравнивание по рамке вокруг всех: ни одна фигура не выбрана первой
arrange-distribute = Распределить
arrange-across = Равные зазоры по горизонтали; крайние объекты неподвижны
arrange-up = Равные зазоры по вертикали; нижний и верхний объекты неподвижны
modify-frame-status = Рамка вокруг выделения: настройте в разделе «Выделение», затем нажмите «Добавить» (Esc — завершить)
modify-frame-size-status = Рамка по размеру: настройте в разделе «Выделение» или выделите объекты для обрамления (Esc — завершить)
frame-title = Рамка
frame-around = Вокруг выделения, по его центру.
frame-to-size = По размеру, по центру заготовки.
frame-margin = Поле
frame-margin-hover = От рамки выделения до самой внутренней линии
frame-width = Ширина
frame-height = Высота
frame-corner = Угол
frame-corner-hover = Размер угла: радиус скругления, выемка, ступенька или фаска, подъём верха или низа, выпуклость таблички, глубина V у ленты
frame-corner-auto = авто ({ $size })
frame-corner-auto-hover = Задать вручную; выключено — десятая часть короткой стороны
frame-borders = Окантовки
frame-gap = Зазор
frame-gap-hover = От внешнего контура до первой линии окантовки и между линиями
frame-layer = Слой
frame-border-layer = Слой окантовки
frame-size = { $width } × { $height }
frame-add = Добавить
frame-kind-rectangle = Прямоугольник
frame-kind-rounded = Со скруглением
frame-kind-notched = С выемками: четверти окружностей в углах
frame-kind-chamfered = С фасками
frame-kind-oval = Овал
frame-kind-arched = С арочным верхом
frame-kind-plaque = Табличка: выпуклые короткие стороны
frame-kind-stepped = Ступенчатая: углы вырезаны квадратами
frame-kind-double-arch = Арка сверху и снизу
frame-kind-gable = Фронтон: острый верх
frame-kind-shield = Щит
frame-kind-banner = Лента: раздвоенные концы
frame-kind-octagon = Восьмиугольник
frame-corners = Углы
frame-corners-sharp = Острые
frame-corners-round = Скруглённые
frame-corners-notch = Выемка
frame-corners-chamfer = Фаска
frame-corners-step = Ступенька
frame-border-corners = Углы бордюров
frame-border-corners-same = Как у контура
frame-border-corners-hover = Собственные углы линий бордюра на том же зазоре; как у контура: они повторяют его форму
frame-double = Двойные линии
frame-double-hover = Каждый бордюр из двух канавок с гребнем шириной в канавку между ними
frame-border-width = Ширина канавки
frame-border-width-hover = Ширина канавки бордюра на поверхности (ширина V-фрезы на глубине резания). Отступ отсчитывается до её внутреннего края; 0: до линии.
frame-live-title = Рамка
frame-live-follows = { $texts ->
    [0] Следует за { $others ->
        [one] одним объектом
       *[other] объектами ({ $others })
    }: перерисовывается, когда они меняются.
    [one] Следует за своим текстом: перерисовывается, когда меняются слова, шрифт или высота.
   *[other] Следует за текстами ({ $texts }): перерисовывается, когда они меняются.
}
frame-live-fixed = Нарисована по размеру.
frame-detach = Отвязать
frame-detach-hover = Превращает рамку в обычные объекты, которые ни за чем не следуют. Изменение одного из её объектов вручную делает то же самое.
draw-status-rectangle-centre-start = Прямоугольник от центра: укажите центр (сетка { $grid }, Esc — отмена)
draw-status-ellipse-centre-start = Эллипс от центра: укажите центр (сетка { $grid }, Esc — отмена)
draw-status-rectangle-centre = Прямоугольник { $length } x { $width }: укажите угол (сетка { $grid }, Esc — отмена)
draw-status-rectangle-aligned-start = Повёрнутый прямоугольник: укажите конец стороны (сетка { $grid }, Esc — отмена)
draw-status-rectangle-aligned-edge = Повёрнутый прямоугольник, сторона { $length }: укажите другой конец стороны (сетка { $grid }, Esc — отмена)
draw-status-rectangle-aligned = Повёрнутый прямоугольник { $length } x { $width }: укажите или введите ширину (сетка { $grid }, Esc — отмена)
draw-variant-rectangle-corners = По двум углам
draw-variant-ellipse-corners = По двум углам
draw-variant-rectangle-centre = От центра
draw-variant-ellipse-centre = От центра
draw-variant-rectangle-aligned = Повёрнутый (три точки)
draw-circle-on-a-line = три точки лежат на одной прямой: окружность через них не проходит
draw-status-circle-two-start = Окружность по двум точкам: укажите конец диаметра (сетка { $grid }, Esc — отмена)
draw-status-circle-two = Окружность диаметром { $diameter }: укажите другой конец диаметра (сетка { $grid }, Esc — отмена)
draw-status-circle-three-start = Окружность по трём точкам: укажите первую точку на ней (сетка { $grid }, Esc — отмена)
draw-status-circle-three-second = Окружность по трём точкам: укажите вторую точку на ней (сетка { $grid }, Esc — отмена)
draw-status-circle-three = Окружность радиусом { $radius }: укажите третью точку на ней (сетка { $grid }, Esc — отмена)
draw-variant-circle-centre = Центр и радиус
draw-variant-circle-two = По двум точкам (диаметр)
draw-variant-circle-three = По трём точкам
draw-no-size-arc = дуга нулевого размера: поверните от начала
draw-status-arc-centre-start = Дуга от центра: укажите центр (сетка { $grid }, Esc — отмена)
draw-status-arc-centre-radius = Дуга радиусом { $radius }: укажите начало (сетка { $grid }, Esc — отмена)
draw-status-arc-centre = Дуга радиусом { $radius }, { $angle }°: укажите конец или введите <угол; поверните в другую сторону для другой стороны (сетка { $grid }, Esc — отмена)
draw-status-polygon-side-start = Многоугольник по стороне: укажите центр (сетка { $grid }, Esc — отмена)
draw-status-polygon-side = Многоугольник, размер под ключ { $flats }: укажите середину стороны (сетка { $grid }, Esc — отмена)
draw-status-polygon-edge-start = Многоугольник на ребре: укажите конец стороны (сетка { $grid }, Esc — отмена)
draw-status-polygon-edge = Многоугольник, сторона { $length }: укажите другой конец стороны; многоугольник лежит слева от неё (сетка { $grid }, Esc — отмена)
draw-variant-arc-three = По трём точкам
draw-variant-arc-centre = Центр, начало, конец
draw-variant-polygon-corner = Центр и вершина
draw-variant-polygon-side = Центр и сторона
draw-variant-polygon-edge = На ребре
draw-status-spline-start = Сплайн, { $count ->
        [one] { $count } точка
        [few] { $count } точки
       *[other] { $count } точек
    }: укажите первую точку (сетка { $grid }, Esc — отмена)
draw-status-spline = Сплайн, { $count ->
        [one] { $count } точка
        [few] { $count } точки
       *[other] { $count } точек
    }: укажите следующую точку; кривая проходит через каждую. Enter или двойной щелчок — завершить без замыкания, первая точка — замкнуть, Backspace — удалить последнюю точку (сетка { $grid }, Esc — отмена)
draw-spline-too-short = сплайну нужно хотя бы 2 точки
modify-mirror-pick = Зеркало: выберите начерченные объекты для отражения (Ctrl — добавить), затем ось (Esc — завершить)
modify-mirror-first = Зеркало: укажите первую точку оси или прямую линию в качестве оси (Esc — завершить)
modify-mirror-second = Зеркало: укажите вторую точку оси; Shift — шаг 15° (Esc — завершить)
modify-mirror-keep = Сохранить оригинал
modify-mirror-keep-hover = Включено: добавляет зеркальные копии и соединяет половину, концы которой лежат на оси, с её отражением в один объект. Выключено: отражает объекты на месте
modify-scale-pick = Масштаб: щёлкните то, что нужно масштабировать (Ctrl добавляет), затем две точки (Esc завершает)
modify-scale-first = Масштаб: щёлкните первую точку длины; она остаётся на месте (Esc завершает)
modify-scale-second = Масштаб: щёлкните вторую точку длины; Shift держит шаг 15° (Esc — шаг назад)
modify-scale-third = Масштаб: введите новую длину и нажмите Enter или щёлкните точку на этом расстоянии от первой (Esc — шаг назад)
modify-scale-done = Масштабировано ×{ $factor }.
draw-no-size-slot-arc = дуговой паз нулевой ширины, шире, чем позволяет радиус, или его концы сойдутся
draw-status-slot-arc-start = Дуговой паз: укажите центр дуги (сетка { $grid }, Esc — отмена)
draw-status-slot-arc-radius = Дуговой паз радиусом { $radius }: укажите начало средней линии (сетка { $grid }, Esc — отмена)
draw-status-slot-arc-end = Дуговой паз радиусом { $radius }, { $angle }°: укажите конец или введите <угол; поверните в другую сторону для другой стороны (сетка { $grid }, Esc — отмена)
draw-status-slot-arc = Дуговой паз шириной { $width }: укажите или введите ширину (сетка { $grid }, Esc — отмена)
draw-variant-slot-straight = Прямой (два конца)
draw-variant-slot-arc = Дуговой (центр, концы, ширина)

# Drawing a polyline's tangent arcs (docs/specs/polyline-tangent-arcs.md).
draw-status-polyline-arc = Рисование полилинии, { $count ->
        [one] { $count } точка
        [few] { $count } точки
       *[other] { $count } точек
    }, дуга радиусом { $radius } в продолжение последней стороны: щёлкните, где она кончается; L — линии, Enter или двойной щелчок завершает открытой, первая точка замыкает, Backspace удаляет последнюю точку (сетка { $grid }, Esc — отмена)
draw-status-polyline-arc-first = Рисование полилинии, { $count ->
        [one] { $count } точка
        [few] { $count } точки
       *[other] { $count } точек
    }: дуге нужна сторона, которую она продолжит, поэтому первая сторона — линия (начните на конце фигуры, чтобы продолжить её); щёлкните следующую точку (сетка { $grid }, Esc — отмена)
