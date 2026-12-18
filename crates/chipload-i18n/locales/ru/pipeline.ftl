pipeline-post-units = постпроцессор { $post } записывает G-code только в мм (в конфигурации нет «{ $units }» в units)
pipeline-drawing-outside-stock = Чертёж выходит за пределы заготовки
pipeline-copies-beyond-stock = Экземпляры ({ $count }) обрабатывают X{ $x0 } … { $x1 }, Y{ $y0 } … { $y1 }, за пределами заготовки ({ $stock_x } × { $stock_y }); проверьте заготовку или экземпляры детали.
pipeline-part-copies-beyond-stock = Деталь { $part }: экземпляры ({ $count }) обрабатывают X{ $x0 } … { $x1 }, Y{ $y0 } … { $y1 }, за пределами заготовки ({ $stock_x } × { $stock_y }); проверьте заготовку или экземпляры детали.
pipeline-layer-clash = { $label }: слой «{ $layer }» есть в { $sources }; обрабатываются все эти источники. Ограничьте одним (выберите слой под нужным DXF в дереве проекта)
pipeline-and = { $list } и { $last }
pipeline-source-named = { $name }
pipeline-source-dxf = DXF { $id }
pipeline-source-image = изображение { $id }
pipeline-source-drawn = начерченная геометрия
pipeline-duration-seconds = { $seconds } с
pipeline-duration-minutes = { $minutes } мин { $seconds } с
pipeline-duration-hours = { $hours } ч { $minutes } мин
pipeline-estimate = Расчётное время: { $total } (резание { $cutting }, быстрые ходы { $rapids }, шпиндель { $spindle }){ $changes ->
    [0] {""}
    [one] , плюс { $changes } смена инструмента
    [few] , плюс { $changes } смены инструмента
   *[other] , плюс { $changes } смен инструмента
}
pipeline-estimate-part = {"  "}Деталь { $number } ({ $name }): { $time }
pipeline-estimate-part-counted = {"  "}Деталь { $number } ({ $name }): { $time }; { $counts }
pipeline-estimate-operation = {"  "}{ $label }: { $time }
pipeline-estimate-part-operation = {"    "}{ $label }: { $time }
pipeline-estimate-file = {"  "}Файл { $number }: { $time }
pipeline-counts = резание { $cutting }, врезание { $plunging }, быстрые ходы { $rapids }, { $lifts ->
    [one] { $lifts } подъём
    [few] { $lifts } подъёма
   *[other] { $lifts } подъёмов
}
pipeline-estimate-counts = {"  "}Всего: { $counts }.
pipeline-estimate-operation-counted = {"  "}{ $label }: { $time }; { $counts }
pipeline-estimate-part-operation-counted = {"    "}{ $label }: { $time }; { $counts }
pipeline-estimate-rapids-assumed = {"  "}При заданных подачах (быстрые ходы приняты за { $rate }; задайте максимальную подачу станка для точности); разгон и углы увеличивают реальное время.
pipeline-estimate-rapids = {"  "}При заданных подачах (быстрые ходы на максимальной подаче станка, { $rate }); разгон и углы увеличивают реальное время.
pipeline-chip-load-title = Подача на зуб (при рабочей подаче):
pipeline-chip-load-line = {"  "}{ $label }: { $load }
pipeline-chip-load = { $load }
pipeline-chip-load-no-flutes = задайте число зубьев инструмента для расчёта подачи на зуб
pipeline-chip-load-no-rpm = задайте обороты шпинделя инструмента для расчёта подачи на зуб
pipeline-chip-load-no-tool = нет инструмента
pipeline-chip-load-hint = Подача на зуб: толщина стружки, снимаемой каждой режущей кромкой, подача / (обороты шпинделя × число зубьев). При слишком малой инструмент трёт и греется, при слишком большой может сломаться. Зависит от материала, инструмента и станка; грубый ориентир для дерева и пластика с инструментом { $small_tool }–{ $large_tool }: { $wood_low }–{ $wood_high }, для алюминия: { $aluminium_low }–{ $aluminium_high }. Сверяйтесь с данными производителя инструмента.
pipeline-report-units = Единицы: { $units } (источник: { $from ->
    [dxf] dxf
    [svg] svg
   *[user] пользователь
})
pipeline-report-extents = Габариты: X { $x0 } .. { $x1 }, Y { $y0 } .. { $y1 } ({ $width } x { $height })
pipeline-report-imported = Импортировано: { $items }
pipeline-report-flattened = Приведено к плоскости: { $items }
pipeline-report-ignored = Пропущено: { $items }
pipeline-report-no-issues = Замечаний нет
pipeline-report-issues = Замечания ({ $count }):
pipeline-report-issue = {"  "}[{ $severity ->
    [warning] предупреждение
   *[error] ошибка
}] { $issue }
pipeline-report-issue-on = { $issue } (контур { $contour })
pipeline-report-contours = Контуры ({ $count }):
pipeline-report-contour = {"  "}№{ $id } { $state } слой { $layers } X { $x0 } .. { $x1 }  Y { $y0 } .. { $y1 }
pipeline-report-contour-state = { $state ->
    [open] разомкн.
    [invalid] ОШИБКА
    [hole] отверстие
   *[outer] внешний
}
pipeline-check-line = строка { $line }: { $message }
pipeline-check-file = файл { $file }: { $message }
pipeline-check-file-line = файл { $file }, строка { $line }: { $message }
pipeline-error-check-failed = Проверка G-code не пройдена:
pipeline-error-check-finding =
    { $list }
    {"  "}{ $finding }
pipeline-text = { $text }
pipeline-stock-fit = Чертёж (X{ $x0 } … { $x1 }, Y{ $y0 } … { $y1 }) выходит за пределы заготовки ({ $width } × { $length }); проверьте заготовку установа.
pipeline-place-which-dxf = в проекте { $count } DXF ({ $dxfs }): укажите, какой разместить
pipeline-no-dxf = нет DXF { $id }
pipeline-place-nothing-imported = в проекте нет импортированного чертежа для перемещения
pipeline-place-the-drawing = импортированный чертёж
pipeline-place-cannot-move = невозможно переместить чертёж на ({ $dx }, { $dy })
pipeline-place-already-there = Чертёж уже находится здесь; ничего не перемещено.
pipeline-place-turned = Поворот: { $what }, { $degrees }° { $direction ->
    [ccw] против часовой стрелки
   *[cw] по часовой стрелке
}
pipeline-place-reset = Восстановлено исходное положение DXF: { $what }
pipeline-place-scaled = Масштабирование: { $what }, ×{ $factor }
pipeline-place-scaled-size = { $scaled } (теперь { $width } × { $height })
pipeline-place-moved = Перемещение: { $what }, на X{ $dx } Y{ $dy }
pipeline-place-done = { $done }; теперь { $placement }.
pipeline-place-moved-starts = Вместе перемещено начальных точек: { $count }.
pipeline-place-moved-corners = Вместе перемещено настроек углов: { $count }.
pipeline-place-moved-tabs = Вместе перемещено вручную установленных перемычек: { $count }.
pipeline-place-drawn-stay = Начерченная в Chipload геометрия остаётся на месте.
pipeline-place-other-dxfs-stay = Остальные DXF остаются на месте.
pipeline-place-work-zero-stays = Ноль детали остаётся в точке X{ $x }, Y{ $y }; проверьте, что это нужное положение.
pipeline-place-margin = поле должно быть не меньше 0, получено { $got }
pipeline-place-stock-follows = заготовка расположена по центру чертежа и следует за ним, поэтому выравнивание ничего не меняет: сначала выберите положение заготовки у начала координат чертежа
pipeline-cut-outline = Габариты реза: { $width } × { $length } (X { $x0 } … { $x1 }, Y { $y0 } … { $y1 }, с учётом инструмента): минимальная заготовка для задания.
pipeline-place-rotation = угол поворота должен быть числом в градусах, получено { $got }
pipeline-place-scale = масштаб должен быть числом больше 0, получено { $got }
pipeline-place-scale-range = это даст масштаб чертежа ×{ $factor } относительно DXF; допустимо от ×{ $min } до ×{ $max }
pipeline-place-size = { $what ->
    [height] Высота
   *[width] Ширина
} должна быть больше 0, получено { $got }
pipeline-place-no-size = У импортированного чертежа нет { $what ->
    [height] высоты
   *[width] ширины
} для масштабирования
pipeline-placement-as-dxf = как в DXF
pipeline-placement-from-dxf = { $parts } относительно DXF
pipeline-placement-and = { $list }, { $last }
pipeline-placement-scaled = масштаб ×{ $factor }
pipeline-placement-turned = поворот { $degrees }°
pipeline-placement-moved = смещение X{ $dx } Y{ $dy }
pipeline-scale-curves = Объекты из сплайнов или эллипсов ({ $count }) были аппроксимированы с точностью { $within } в прежнем размере; после масштаба ×{ $factor } отклонение от кривых может достигать { $off }. Обновите из DXF для повторной аппроксимации в новом размере.
pipeline-scale-contours = Замкнутых контуров было { $was }, теперь { $now }: в новом размере зазоры соединяются в пределах { $within }. Проверьте отчёт импорта и выбранную геометрию операций.
pipeline-scale-units = Если единицы DXF неверны, задайте их при обновлении (--units), чтобы проект сохранил их.
pipeline-dxf-added = Добавлен { $file } как { $kind } { $id } «{ $name }»: { $count } { $count ->
    [one] объект
    [few] объекта
   *[other] объектов
}.
pipeline-dxf-pinned = { $count ->
    [one] Операция { $operations } продолжает обрабатывать только { $name }: в новом DXF тоже есть её слои.
   *[other] Операции { $operations } продолжают обрабатывать только { $name }: в новом DXF тоже есть их слои.
}
pipeline-dxf-removed = Удалён { $kind } { $id } «{ $name }» и { $count } { $count ->
    [one] его объект
    [few] его объекта
   *[other] его объектов
}.
pipeline-dxf-shapes-gone = { $label }: объектов { $shapes } больше нет; выберите геометрию заново
pipeline-dxf-gone = { $label }: исходный DXF удалён; выберите геометрию заново
pipeline-dxf-updated = Обновлено из { $file }: без изменений { $unchanged }, изменено { $changed }, добавлено { $added }, удалено { $removed }.
pipeline-dxf-placed-as-before = Размещено как прежде: { $placement }.
pipeline-dxf-geometry-changed = { $label }: геометрия изменилась (объекты { $shapes }); проверьте траекторию
pipeline-dxf-layer-updated = { $label }: слой { $layer } теперь использует обновлённый чертёж; проверьте траекторию
pipeline-left-out-found = Операция { $number }: повторно { $count ->
    [one] найден { $count } исключённый объект
    [few] найдены { $count } исключённых объекта
   *[other] найдены { $count } исключённых объектов
}.
pipeline-left-out-lost = Операция { $number }: { $count ->
    [one] { $count } исключённый объект не найден
    [few] { $count } исключённых объекта не найдены
   *[other] { $count } исключённых объектов не найдены
} повторно: заново выберите исключаемую геометрию.
pipeline-no-image = нет изображения { $id }
pipeline-image-png-failed = запись изображения: { $error }
pipeline-image-unreadable = drawing.images: не удалось прочитать изображение { $id }: { $error }
pipeline-image-traced = Векторизовано { $file } ({ $width } × { $height }, порог { $threshold }{ $picked ->
    [yes] , выбран автоматически
   *[no] {""}
}): { $count } { $lines ->
    [yes] { $count ->
        [one] средняя линия
        [few] средние линии
       *[other] средних линий
    }
   *[no] { $count ->
        [one] объект
        [few] объекта
       *[other] объектов
    }
} на слое { $layer }.
pipeline-image-background = { $file } ({ $width } × { $height }): без трассировки, фон для черчения поверх
pipeline-image-nothing-black = Нет чёрных областей: измените порог или включите инверсию, если изображение светлое на тёмном фоне.
pipeline-image-strokes = Ширина штрихов от { $narrow } до { $wide }: используйте обработку вдоль линии.
pipeline-image-closed-lines = { $count ->
    [one] { $count } замкнутая линия: можно обработать контуром или карманом, как любую границу.
    [few] { $count } замкнутые линии: можно обработать контуром или карманом, как любые границы.
   *[other] { $count } замкнутых линий: можно обработать контуром или карманом, как любые границы.
}
pipeline-image-dots = Пропущено { $count } { $count ->
    [one] точка
    [few] точки
   *[other] точек
}, слишком мелких для средней линии.
pipeline-image-specks = Удалено { $count } { $count ->
    [one] вкрапление
    [few] вкрапления
   *[other] вкраплений
} меньше { $area } mm².
pipeline-image-black-at-border = Чёрная область касается края изображения и замыкается по нему; если это фон, включите инверсию.
pipeline-image-without-arcs = { $count ->
    [one] { $count } объект оставлен отрезками: дуги слишком близко подходили к другой геометрии.
    [few] { $count } объекта оставлены отрезками: дуги слишком близко подходили к другой геометрии.
   *[other] { $count } объектов оставлены отрезками: дуги слишком близко подходили к другой геометрии.
}
pipeline-image-unsimplified = { $count } { $count ->
    [one] объект оставлен
    [few] объекта оставлены
   *[other] объектов оставлены
} без упрощения: сглаживание вызвало пересечения.
pipeline-no-text = нет текста { $id }
pipeline-no-group = нет группы { $id }
pipeline-group-imported = объект { $shape } принадлежит DXF или изображению, которые уже объединяют свою геометрию: группировать можно только начерченные объекты и тексты
pipeline-group-no-name = группе нужно имя
pipeline-ungroup-cut-texts = операция { $op } обрабатывает группу «{ $name }», содержащую тексты: заново выберите геометрию операции или сначала исключите тексты из группы
pipeline-text-join-failed = { $text }: не удалось объединить перекрывающиеся границы букв: { $error }
pipeline-text-arc-long = строка { $line } текста { $text } длиннее своей окружности ({ $round } по кругу): увеличьте радиус или уменьшите текст
pipeline-text-arc-centre = строка { $line } текста { $text } дошла бы до центра окружности: увеличьте радиус
pipeline-text-along-long = строка { $line } текста { $text } длиной { $length } длиннее фигуры, за которой она следует (там { $shape }): уменьшите текст или сдвиньте его вдоль фигуры
pipeline-text-along-offset = строка { $line } текста { $text } отстоит от фигуры на { $offset }, и там, где фигура изгибается круче, линии не остаётся: уменьшите отступ или межстрочный интервал
pipeline-text-along-tight = Строка { $line } текста { $text } проходит изгиб круче высоты букв (радиус { $radius }): буквы там сближаются и могут налезать друг на друга.
pipeline-text-along-stays = { $text } оставляет буквы на месте: следовать за фигурой нельзя: { $why }
pipeline-text-along-let-go = { $text } больше не следует за фигурой { $shape }, её нет: текст записан прямо на прежнем месте.
pipeline-shape-followed = вдоль фигуры { $id } идут тексты ({ $texts }): добавьте --straighten-texts, чтобы записать их прямо на месте, а затем удалить фигуру
pipeline-text-font-missing = Шрифта «{ $font }» нет на этом компьютере. Геометрия букв и обработка текста { $text } сохранены; для изменения содержимого или размера выберите другой шрифт.
pipeline-text-no-font = На этом компьютере нет шрифта «{ $font }». Встроенные: { $fonts }; `chipload text fonts` также показывает шрифты компьютера.
pipeline-text-moved = Перемещён { $text }: его { $count } { $count ->
    [one] буква без изменений
    [few] буквы без изменений
   *[other] букв без изменений
} (шрифт отсутствует на этом компьютере)
pipeline-text-wrote = Создан текст { $text }, шрифт { $font }, высота { $height } ({ $width } × { $tall }): { $count } { $count ->
    [one] объект
    [few] объекта
   *[other] объектов
} на слое { $layer }.
pipeline-text-missing = В { $font } нет символов «{ $missing }»: пропущены.
pipeline-text-missing-arabic = В { $font } нет арабских букв: «{ $missing }» пропущено. Выберите Noto Naskh Arabic или Noto Kufi Arabic.
pipeline-text-dropped = Пропущено { $count } { $count ->
    [one] контур
    [few] контура
   *[other] контуров
}, слишком мелких для обработки.
pipeline-no-tool-use = в проекте нет инструмента { $tool }; скопируйте из библиотеки командой `tool use`
pipeline-no-tool = в проекте нет инструмента { $tool }
pipeline-no-operation = нет операции { $number }; всего в проекте { $count }
pipeline-name-copy = { $name } (копия)
pipeline-op-move-same = операция { $number } уже там
pipeline-op-board-surface = фрезерование плоскости всей заготовки относится к установу и остаётся в нём первым
pipeline-tab-no-ring = у операции { $number } нет контура в пределах диаметра инструмента от { $at }; `chipload op tabs` выводит её перемычки
pipeline-tab-none-there = у операции { $number } нет перемычки в пределах диаметра инструмента от { $at }; `chipload op tabs` выводит её перемычки
pipeline-tab-no-tabs = у операции { $number } нет перемычек: разместить их можно только при обработке контура с перемычками
pipeline-corner-none-there = у операции { $number } нет угла в { $at }; `chipload op corners` выводит её углы
pipeline-corner-not-profile-or-pocket = у операции { $number } нет настраиваемых углов: разгрузки dogbone есть только у контуров и карманов
pipeline-no-setup = в проекте нет установа { $id }
pipeline-setup-name-empty = установу нужно имя
pipeline-last-setup = в проекте должен быть хотя бы один установ
pipeline-setup-not-a-back = установ { $id } не является обратной стороной другого: сначала укажите --back-of
pipeline-back-text = { $label } вырезает текст { $text } на обратной стороне: он читается правильно с лицевой стороны, где нарисован, поэтому на обратной стороне читается зеркально. Чтобы он читался там правильно, разбейте его (text explode) и отразите его объекты (shape mirror)
pipeline-mirrored-text = Деталь { $part } отражена: её текст { $text } читается на заготовке зеркально, а правильно — когда деталь перевёрнута лицевой стороной вниз
pipeline-surface-over-pins = { $label } фрезерует обратную сторону над штифтами на глубину { $depth }: утопите штифты не менее чем на { $depth } ниже обратной стороны, иначе фреза заденет их
pipeline-dowels-there = на лицевой стороне уже есть отверстия под штифты: операция { $number }
pipeline-dowels-none = на лицевой стороне нет отверстий под штифты, которые можно убрать
pipeline-dowels-not-two = операция отверстий под штифты режет окружностей: { $count }, а для переразмещения нужны её две: уберите их и добавьте снова
pipeline-dowels-missing = { $back } устанавливается по штифтам, а у { $front } нет отверстий под штифты: добавьте их или упирайте заготовку в угол упора
pipeline-dowels-no-shapes = на заготовке нет объектов, за которыми можно разместить отверстия под штифты
pipeline-dowels-tight = на оси переворота между резами и краем заготовки только { $room }, а отверстию под установочный штифт нужно { $needed }: отверстия всё равно делаются там; передвиньте их или увеличьте заготовку либо уменьшите штифты, если это не подходит
pipeline-dowels-broken = врезается в отверстие под штифт после того, как оно сделано, и штифт не будет сидеть плотно: сдвиньте отверстие по оси переворота, подальше от резов
pipeline-name-dowels = Отверстия под штифты
pipeline-setup-has-parts = в установе { $name } деталей: { $count }; сначала переместите их в другой установ или удалите вместе с ним
pipeline-no-setup-cut = нет включённых установов с геометрией для обработки
pipeline-not-a-pocket = операция { $number } не является карманом; доработка остатка есть только у карманов
pipeline-operation-refused = операция { $number }: { $reason }
pipeline-rest-dogbones = есть разгрузки dogbone, пока несовместимые с доработкой остатка; углы с dogbone не требуют доработки
pipeline-rest-not-endmill = инструмент { $tool } не является концевой фрезой
pipeline-not-a-vcarve = операция { $number } не является V-гравировкой; обработка дна есть только у V-гравировки
pipeline-not-a-relief = операция { $number } не является рельефом; черновой проход есть только у рельефа
pipeline-floor-not-endmill = инструмент { $tool } не является концевой фрезой, необходимой для обработки дна
pipeline-rest-before-not-endmill = предыдущий инструмент { $tool } не является концевой фрезой
pipeline-rest-not-smaller = инструмент { $tool } ({ $diameter }) не меньше предыдущего инструмента { $before } ({ $before_diameter })
pipeline-update-which-dxf = в проекте { $count } DXF ({ $dxfs }): укажите, какой обновить
pipeline-surface-no-endmill = в проекте нет концевой фрезы для торцевания (скопируйте командой `tool use`)
pipeline-setup-no-parts = В установе нет детали для фрезерования плоскости: сначала добавьте деталь
pipeline-surface-not-endmill = инструмент { $tool } — { $type }; для торцевания нужна концевая фреза
pipeline-shape-not-drawable = можно начертить только окружности, прямоугольники и полилинии
pipeline-shape-kind = объект { $id } имеет тип { $kind }; изменить тип нельзя
pipeline-no-shapes-given = геометрия не задана
pipeline-shape-twice = объект { $id } задан дважды
pipeline-no-shape = нет объекта { $id }
pipeline-shape-imported-copy = объект { $id } импортирован из DXF; копировать и отражать можно только начерченную геометрию
pipeline-shapes-no-extent = у геометрии нет габаритов
pipeline-shapes-no-item = в библиотеке геометрии нет «{ $name }»
pipeline-shapes-file-empty = «{ $name }» не содержит геометрии
pipeline-shapes-nothing-to-save = выделите геометрию или тексты для сохранения
pipeline-shapes-exists = в библиотеке геометрии уже есть «{ $name }»
pipeline-shapes-flat = у геометрии нет ширины или высоты для масштабирования
pipeline-shapes-group-exists = в библиотеке геометрии уже есть группа «{ $name }»
pipeline-shapes-no-group = в библиотеке геометрии нет группы «{ $name }»
pipeline-shapes-group-not-empty = группа «{ $name }» не пуста: сначала переместите или удалите её содержимое
pipeline-shapes-file-error = { $path }: { $error }
pipeline-shape-imported-transform = объект { $id } не является начерченным: перемещение, поворот и масштаб доступны только для начерченных объектов (сначала разбейте DXF)
pipeline-reference-points = две точки слишком близко друг к другу, чтобы измерить длину между ними
pipeline-reference-length = новая длина должна быть больше 0, получено { $got }
pipeline-stretch-size = размер должен быть больше 0, получено { $got }
pipeline-stretch-flat = у фигур нет протяжённости в этом направлении, чтобы растянуть
pipeline-construction-imported = объект { $id } не является начерченным: только начерченные объекты могут быть вспомогательными (сначала разбейте DXF)
pipeline-construction-used = { $label } выбирает вспомогательную геометрию, которая не обрабатывается: выберите другие объекты для выполнения.
pipeline-transform-not-numbers = смещение, угол поворота и центр должны быть числами
pipeline-shapes-copy-imported = копировать можно только начерченную геометрию, не импортированную
pipeline-shape-imported-change = объект { $id } импортирован из DXF и здесь не редактируется; измените чертёж и используйте «Обновить чертёж из DXF»
pipeline-no-part = В проекте нет детали { $id }
# $id is an instance's number in the part (2 on).
pipeline-no-instance = У детали «{ $part }» нет экземпляра { $id }
pipeline-part-name-empty = Имя детали не может быть пустым
pipeline-part-name-taken = Другая деталь уже называется «{ $name }»
pipeline-last-part = В проекте должна быть хотя бы одна деталь: это последняя
pipeline-part-has-operations = У детали { $name } { $count ->
    [one] { $count } операция
    [few] { $count } операции
   *[other] { $count } операций
}: сначала переместите их в другую деталь или удалите вместе с ней
pipeline-part-no-operation = В проекте нет операции { $number }
pipeline-part-cuts-nothing = Деталь ничего не обрабатывает
pipeline-copies-gap = Зазор должен быть не меньше 0, получено { $got }
pipeline-simulate-cell-size = размер ячейки должен быть от { $min } до { $max }, получено { $got }
pipeline-simulate-too-many-cells = при размере { $cell } для этой заготовки получается { $cells } ячеек, больше { $most }; увеличьте размер ячейки
pipeline-simulate-stock-too-large = заготовка слишком велика для симуляции с ячейками { $cell } (больше { $most } ячеек)
pipeline-simulate-png = PNG: { $error }
pipeline-post-no-settings = нет папки настроек, поэтому нет постпроцессора «{ $name }»
pipeline-post-no-folder = Нет постпроцессора «{ $name }»: он не встроенный, а папка posts отсутствует
pipeline-post-no-posts-folder = нет папки posts
pipeline-post-name = Имя: { $name }
pipeline-post-controllers = Для: { $controllers }
pipeline-post-builtin = Встроенный
pipeline-post-yours = Ваш
pipeline-post-settings = Настройки: { $path }
pipeline-post-template = Шаблон: { $path }
pipeline-post-extension = Расширение файла: { $extension }
pipeline-post-decimals = Знаков после точки: { $mm } (мм), { $inch } (дюймы)
pipeline-post-units-list = Единицы G-code: { $units }
pipeline-post-arcs = Дуги: { $arcs ->
    [arcs] G2/G3
   *[lines] короткими отрезками (G1)
}
pipeline-post-tool-changes = Несколько инструментов: { $modes }
pipeline-post-dwell = Выдержка шпинделя: { $seconds } с
pipeline-post-no-dwell = Выдержка шпинделя: нет
pipeline-library-defaults = { $error } (используются встроенные значения по умолчанию)
pipeline-library-no-profile = нет профиля станка с именем «{ $name }»
pipeline-library-machine = станок: { $name } ({ $how ->
    [default] профиль по умолчанию
   *[profile] профиль
})
pipeline-library-tool = инструмент { $tool }: { $name } (по умолчанию)
pipeline-library-material = материал: { $name } (по умолчанию)
pipeline-library-thickness = толщина заготовки: { $thickness } (по умолчанию)
pipeline-library-no-tool = в библиотеке инструментов нет инструмента «{ $name }»
# What a new project started with, as chosen in the new project dialog or on the command line.
pipeline-start-tool = инструмент { $tool }: { $name }
pipeline-start-no-tools = нет инструментов: добавьте инструмент в разделе «Инструменты» перед расчётом
pipeline-start-material = материал: { $name }
pipeline-start-thickness = толщина заготовки: { $thickness }
pipeline-start-board-fit = заготовка: по чертежу, отступ { $margin }
pipeline-start-board-size = заготовка: { $x } × { $y }, по центру чертежа
# $where is "top" or "bottom".
pipeline-start-z-zero = ноль Z: { $where ->
    [bottom] жертвенный стол (низ заготовки)
   *[top] верх заготовки
}
pipeline-library-post-unusable = постпроцессор «{ $name }»: { $error }
pipeline-library-unknown-post = Станок «{ $name }»: в этой версии Chipload нет постпроцессора «{ $post }»; проекты с ним не смогут создать G-code, пока он не появится
pipeline-material-chosen = Материал: { $name }
pipeline-material-none = Материал { $name } больше не выбран; подачи не изменены
pipeline-material-op-set = Операция { $op } ({ $name }): подачи из { $material }
pipeline-material-tool-speed = Инструмент { $tool } работает на { $rpm } об/мин, как указано для { $material }
pipeline-material-op-kept = Операция { $op } ({ $name }): для инструмента { $tool } нет режимов в { $material }; подачи не изменены
pipeline-material-tool-not-in-library = Инструмента { $tool } нет в библиотеке: сначала сохраните его туда (tool save), затем можно сохранить его режимы в материале
pipeline-recovery-io = Не удалось записать копию для восстановления { $path }: { $reason }
pipeline-recovery-locked = уже заблокировано
pipeline-box-turn-centre = маркер поворота находится в центре
pipeline-box-no-size = рамка нулевого размера
pipeline-box-too-small = размер не может быть меньше { $min }
pipeline-box-no-corner = у рамки нет угла { $corner }
pipeline-gcode-file = { $name } (инструмент { $tool }, операции { $operations })
pipeline-dxf-exploded = { $kind } { $id } «{ $name }» разбит на { $count } { $count ->
    [one] начерченный объект
    [few] начерченных объекта
   *[other] начерченных объектов
}. Связь проекта с файлом { $kind } удалена.
pipeline-explode-split = { $count ->
    [one] Объект { $shapes } состоял из несоединённых фрагментов: теперь каждый — отдельный объект.
   *[other] Объекты { $shapes } состояли из несоединённых фрагментов: теперь каждый — отдельный объект.
}
pipeline-explode-circle-start = { $count ->
    [one] Окружность { $shapes } теперь начинается в правой точке и идёт против часовой стрелки, как начерченные окружности: рез может начинаться в другом месте.
   *[other] Окружности { $shapes } теперь начинаются в правых точках и идут против часовой стрелки, как начерченные окружности: резы могут начинаться в других местах.
}
pipeline-explode-dropped = { $count ->
    [one] Объект { $shapes } содержал только сегменты короче { $tolerance } и удалён.
   *[other] Объекты { $shapes } содержали только сегменты короче { $tolerance } и удалены.
}
pipeline-explode-twins = { $count ->
    [one] Объект { $shapes } был нарисован дважды, поверх другого на своём слое, и удалён.
   *[other] Объекты { $shapes } были нарисованы дважды, поверх других на своих слоях, и удалены.
}
pipeline-explode-selects = { $label } теперь выбирает объекты { $shapes }.
pipeline-explode-no-dxf = в проекте нет DXF для разбиения
pipeline-image-exploded = Изображение { $id } «{ $name }» разбито на { $count } { $count ->
    [one] начерченный объект
    [few] начерченных объекта
   *[other] начерченных объектов
}. Изображение удалено из проекта: повторная векторизация невозможна.
pipeline-text-exploded = Текст { $id } { $name } разбит на { $count } { $count ->
    [one] начерченный объект
    [few] начерченных объекта
   *[other] начерченных объектов
}. Изменить содержимое текста больше не получится.
pipeline-explode-no-image = в проекте нет изображения для разбиения
pipeline-explode-background = изображение { $id } — фон без трассировки: в нём нет фигур для разбиения
pipeline-explode-which-image = в проекте изображений: { $count } ({ $images }); укажите, какое разбить
pipeline-explode-no-text = в проекте нет текста для разбиения
pipeline-explode-which-text = в проекте текстов: { $count } ({ $texts }); укажите, какой разбить
pipeline-explode-which-dxf = в проекте { $count } DXF ({ $dxfs }): укажите, какой разбить
pipeline-join-gap-range = Зазор должен быть от { $least } до { $most }, получено { $got }.
pipeline-join-imported = Объект S{ $id } из DXF: сначала разбейте DXF.
pipeline-join-none = Концы не соединены (зазор { $gap }).
pipeline-joined = Объединено объектов: { $pieces } в { $count }, из них замкнутых { $closed }; наибольший закрытый зазор { $widest }.
pipeline-joined-touching = Объединено объектов: { $pieces } в { $count }, из них замкнутых { $closed }; концы совпадали.
pipeline-join-open = { $count } { $count ->
    [one] конец остаётся разомкнутым
    [few] конца остаются разомкнутыми
   *[other] концов остаются разомкнутыми
}.
pipeline-join-open-end = Конец в { $at }: ближайший другой конец на расстоянии { $nearest }.
pipeline-join-open-alone = Конец в { $at }: других концов на этом слое нет.
pipeline-join-branch = В { $at } сходятся три или более концов: здесь не соединено.
pipeline-join-converted = { $count ->
    [one] Сплайн { $ids } вошёл как линии и дуги, которыми он режется.
    [few] Сплайны { $ids } вошли как линии и дуги, которыми они режутся.
    [many] Сплайны { $ids } вошли как линии и дуги, которыми они режутся.
   *[other] Сплайны { $ids } вошли как линии и дуги, которыми они режутся.
}
pipeline-join-curve-moved = Кривая сместилась до { $moved } около стыков: один сплайн через те же точки гладок там, где они встречались. Ctrl+Z отменяет.
pipeline-edit-imported = S{ $id } из DXF, изображения или текста: разбейте DXF или начертите объект для редактирования
pipeline-offset-distance = расстояние смещения должно быть больше 0, получено { $got }
pipeline-offset-vanishes = на { $distance } внутрь от S{ $id } ничего не остаётся
pipeline-offset-side = S{ $id } { $closed ->
    [closed] замкнут: смещайте наружу или внутрь
   *[open] разомкнут: смещайте влево или вправо
}
pipeline-offset-failed = Не удалось сместить S{ $id }: { $why }
pipeline-new-shapes-cut = { $count ->
    [one] Новый объект находится
    [few] { $count } новых объекта находятся
   *[other] { $count } новых объектов находятся
} на слое { $layer }, который { $ops ->
    [one] обрабатывает операция { $operations }
   *[other] обрабатывают операции { $operations }
}.
pipeline-corner-none = у S{ $id } нет углов для скругления или фаски
pipeline-corner-not = угол { $corner } объекта S{ $id } не образован двумя прямыми сторонами
pipeline-corner-straight = S{ $id } идёт прямо в { $corner }: угла нет
pipeline-corner-too-large = слишком велико для сторон S{ $id }: не больше { $most }
pipeline-cove-too-large = выкружка слишком велика для сторон S{ $id }: не глубже { $most }
pipeline-cove-beside-arc = угол { $corner } фигуры S{ $id } рядом с дугой: выкружке нужны две прямые стороны
pipeline-corner-size = радиус или расстояние должны быть больше 0
pipeline-between-same = выберите две разные фигуры для соединения
pipeline-between-kind = S{ $id } не открытая нарисованная полилиния, линия или дуга: только их скругление или фаска соединяет с другой фигурой
pipeline-between-cove = выкружка (отрицательный радиус) делается в углу одной фигуры: между двумя фигурами укажите радиус 0 или больше
pipeline-between-none = скругление { $radius } не помещается между S{ $a } и S{ $b } на сохраняемых частях
pipeline-between-too-large = скругление { $radius } не помещается между S{ $a } и S{ $b } на сохраняемых частях: не больше { $most }
pipeline-between-chamfer-large = фаске { $distance } нужно больше от S{ $a } или S{ $b }, чем есть у сохраняемых частей
pipeline-between-parallel = S{ $a } и S{ $b } параллельны в выбранном месте: угла между ними нет
pipeline-between-middle = для скругления пришлось бы удлинить среднюю сторону S{ $id }; удлиняется только крайняя сторона
pipeline-between-turn = дуге S{ $id } пришлось бы вырасти на целый оборот
pipeline-between-chamfer-arc = фаска между фигурами соединяет две линии, а выбранная сторона S{ $id } — дуга
pipeline-between-keep = укажите --keep дважды: точку рядом с сохраняемой частью каждой фигуры
pipeline-trim-nothing-crosses = ничто не пересекает S{ $id } здесь (замкнутому объекту нужны два пересечения): удалите его целиком
pipeline-trim-everything = обрезка S{ $id } здесь удалит его целиком: используйте удаление
pipeline-extend-not-straight = можно продлить только прямой конец S{ $id }
pipeline-extend-nothing-ahead = впереди этого конца S{ $id } ничего нет
pipeline-extend-closed = S{ $id } замкнут: нет конца для продления
pipeline-break-at-end = это конец S{ $id }: разрывать нечего
pipeline-segment-not-polyline = S{ $id } — не полилиния: сначала преобразуйте её (правый клик, Преобразовать в полилинию)
pipeline-segment-none = у S{ $id } { $count } сегм., сегмента { $segment } нет
pipeline-segment-only = у S{ $id } только один сегмент: удалите фигуру целиком
pipeline-segment-new-piece = S{ $new } — новый кусок S{ $id }: добавьте его в операции, которые называют S{ $id }, чтобы он тоже обрабатывался
pipeline-combine-two = для объединения нужны хотя бы два объекта
pipeline-combine-open = S{ $id } разомкнут: объединять можно только замкнутые объекты
pipeline-combine-empty = { $op ->
    [subtract] от S{ $id } ничего не осталось: другие объекты покрывают его целиком
   *[other] у объектов нет общей области: ничего не осталось
}
pipeline-combine-failed = не удалось объединить объекты: { $why }
pipeline-array-count = массив должен содержать от 2 до { $most } объектов с учётом исходного, получено { $got }
pipeline-array-spacing = копии совпадут: задайте ненулевой шаг, если столбцов или строк больше одного
pipeline-array-angle = угол должен быть больше 0 и не больше 360 градусов, получено { $got }
pipeline-align-two = для выравнивания нужны хотя бы два объекта или заготовка как ориентир
pipeline-distribute-three = для распределения нужны хотя бы три объекта
pipeline-shape-gone = S{ $id } удалён: { $ops ->
    [one] использовался в операции { $operations }; выберите её геометрию заново
   *[other] использовался в операциях { $operations }; выберите их геометрию заново
}.
pipeline-export-nothing = нечего экспортировать: в этой области нет видимой геометрии
pipeline-export-no-layer = на чертеже нет слоя { $layer }
pipeline-export-unverified = DXF не записан: при повторном чтении S{ $id } изменился ({ $why })
pipeline-export-summary = { $count ->
    [one] { $count } примитив
    [few] { $count } примитива
   *[other] { $count } примитивов
} на { $layers ->
    [one] { $layers } слое
   *[other] { $layers } слоях
}, в { $units ->
    [inch] дюймах
   *[mm] мм
}.
pipeline-export-renamed = Слой { $from } записан в DXF как { $to }: часть символов недопустима в имени слоя DXF.
pipeline-frame-borders = у рамки не больше { $most } окантовок, получено { $got }
pipeline-frame-gap = зазор между окантовками должен быть больше 0, получено { $got }
pipeline-frame-margin = поле должно быть не меньше 0, получено { $got }
pipeline-frame-nothing = нечего обрамлять: ни одного из этих объектов нет на чертеже
pipeline-frame-size = ширина и высота рамки должны быть больше 0
pipeline-frame-r = размер угла этой рамки не больше { $largest }
pipeline-frame-no-fit = рамка этого типа не помещается вокруг этой геометрии
pipeline-frame-borders-fit = { $count ->
    [one] окантовка с отступом { $gap } внутрь не помещается в рамке
   *[other] окантовки ({ $count }) с шагом { $gap } не помещаются в рамке
}
pipeline-frame-border-width = ширина канавки бордюра должна быть 0 или больше, получено { $got }
pipeline-frame-double-width = двойному бордюру нужна ширина канавки: его две линии стоят на двойном расстоянии
pipeline-frame-border-corners = собственные углы могут быть только у бордюров прямоугольной рамки
pipeline-frame-edited = Рамку S{ $id } изменили вручную, поэтому она больше не следует за тем, что обрамляет.
pipeline-frame-lost = Рамка S{ $id } потеряла свой объект S{ $shape }, поэтому больше не следует за тем, что обрамляет.
pipeline-frame-follows-nothing = То, что обрамляла рамка S{ $id }, удалено; она остаётся на месте и больше ни за чем не следует.
pipeline-frame-follows-not = Рамку S{ $id } нельзя перерисовать вокруг того, что она обрамляет ({ $why }); она остаётся как была и больше ни за чем не следует.
pipeline-frame-not-live = объект { $id } не входит в рамку, которая следует за тем, что обрамляет
pipeline-frame-size-follows = рамка S{ $id } берёт размер от того, что обрамляет: измените вместо этого её отступ
pipeline-library-converted = Библиотека обновлена: значения материалов теперь в режимах резания инструментов (старые файлы сохранены как .bak).

pipeline-name-profile = Обработка контура { $number }
pipeline-name-pocket = Выборка кармана { $number }
pipeline-name-vcarve = V-гравировка { $number }
pipeline-name-path = Вдоль линии { $number }
pipeline-name-chamfer = Фаска { $number }
pipeline-name-flute = Каннелюра { $number }
pipeline-name-pattern = Узор { $number }
pipeline-name-prism = Призма { $number }
pipeline-name-moulding = Профиль { $number }
pipeline-name-holes = Отверстия { $number }
pipeline-name-surface = Торцевание { $number }
pipeline-name-relief = Рельеф { $number }
pipeline-name-inlay-pocket = Карман инкрустации
pipeline-name-inlay-plug = Вставка инкрустации
pipeline-name-sign-letters = Буквы
pipeline-name-sign-carving = Резьба
pipeline-name-sign-background = Фон
pipeline-name-sign-borders = Бордюры
pipeline-name-sign-edge = Фаска по краю
pipeline-name-sign-cut-out = Вырезка
pipeline-name-sign = Вывеска
pipeline-sign-raised-imported = выпуклую вывеску вокруг объектов изображения или DXF пока сделать нельзя: её карману фона они нужны в группе вывески, а та принимает только начерченные объекты и тексты
pipeline-sign-round-oval = слова по кругу — для круглой рамки и новых слов: выберите овальную рамку
pipeline-sign-size = размер вывески должен быть больше 0 в обе стороны, получено { $width } × { $height }
pipeline-sign-size-small = текст не помещается на вывеску { $width } × { $height } даже высотой 1 мм: увеличьте её или уберите рамки или поля
pipeline-sign-round-size = тексту по кругу нужна круглая рамка: задайте одинаковые ширину и высоту
pipeline-sign-single-line-style = однолинейный шрифт гравируется по своим штрихам: выберите стиль «гравировка» или контурный шрифт для рельефной вывески или инкрустации
pipeline-sign-engrave-depth = глубина гравировки должна быть больше 0, получено { $got }
pipeline-sign-list-empty = в списке нет вывесок: одна вывеска на строку
pipeline-sign-list-long = в списке { $count } вывесок; не более { $most } за раз
pipeline-sign-list-gap = зазор между вывесками должен быть 0 или больше, получено { $got }
pipeline-sign-list-inlay = список вывесок гравируется или делается рельефным; вывески с инкрустацией делаются по одной, каждая вставка в своей заготовке
pipeline-sign-list-board = { $count } вывескам нужна заготовка { $width } × { $height }: подгоните заготовку вокруг вывесок или увеличьте её
pipeline-sign-list-layer-letters = { $name } буквы
pipeline-sign-list-layer-borders = { $name } рамки
pipeline-sign-list-layer-outline = { $name } контур
pipeline-sign-words = вывеске нужны слова
pipeline-sign-vbit = инструмент { $tool } — не V-фреза с заданным углом: буквы и канавки вывески режутся ею
pipeline-sign-end-mill = инструмент { $tool } — не концевая фреза: вывеска вырезается ею
pipeline-sign-border-width = бордюрам вывески нужна ширина канавки больше 0, получено { $got }
pipeline-sign-raised-border = выпуклой вывеске нужен бордюр: фон выбирается внутри самого внутреннего
pipeline-sign-relief = глубина фона должна быть больше 0, получено { $got }
pipeline-sign-edge = ширина фаски по краю должна быть больше 0, получено { $got }
pipeline-sign-board = толщина доски должна быть больше 0, а её отступ — 0 или больше
pipeline-sign-groove-wide = канавка шириной { $width } шире, чем может прорезать V-фреза { $tool }
pipeline-sign-edge-wide = фаска шириной { $width } больше, чем может прорезать V-фреза { $tool }: не более { $widest }
pipeline-setup-inlay-plug = Заготовка вставки
pipeline-inlay-vbit = инкрустация гравируется V-фрезой: инструмент { $tool } должен быть V-фрезой с углом
pipeline-name-holes-of = { $name } (отверстия)
pipeline-name-outline-of = { $name } (внешний контур)
pipeline-new-by-shapes = { $holes } и { $outline } выбирают свои фигуры по одной: фигуры, добавленные в чертёж позже, ими не обрабатываются
pipeline-style-tool-missing = стиль «{ $style }» режет инструментом «{ $tool }», которого нет в вашей библиотеке: выберите для стиля другой инструмент
pipeline-style-tool-unknown = стиль указывает инструмент { $tool }, которого нет ни в вашей библиотеке, ни среди его собственных инструментов

pipeline-no-model = в проекте нет модели { $id }
pipeline-model-unreadable = модель не читается
pipeline-model-unreadable-data = файл модели { $id } не читается из проекта: { $error }
pipeline-model-no-width = у модели { $id } нет ширины при этой оси вверх: выберите другую ось
pipeline-model-nothing-kept = от модели { $id } ничего не остаётся выше уровня среза: сохраните больше
pipeline-model-no-outline = контур модели не удаётся построить
pipeline-model-read-binary = Модель { $id }: { $count } треугольников (двоичный STL), { $x } × { $y } × { $z }, прочитано в { $units }
pipeline-model-read-picture = Модель { $id }: изображение { $width } × { $height } пикселей, прочитано как карта глубины (белое — верх)
pipeline-model-read-inflated = Модель { $id }: изображение { $width } × { $height } пикселей, его формы надуты
pipeline-model-not-picture = настройки карты глубины относятся к изображению, а этот файл — STL
pipeline-model-read-text = Модель { $id }: { $count } треугольников (текстовый STL), { $x } × { $y } × { $z }, прочитано в { $units }
pipeline-model-dropped = пропущено { $count } треугольников без площади
pipeline-model-open = у поверхности { $count } открытых рёбер: инструмент проваливается в каждый разрыв до дна рельефа
pipeline-model-large = модель занимает { $bytes } байт и хранится в проекте: проект становится настолько же больше
pipeline-model-placed = Модель { $id } на заготовке: { $x } × { $y }, глубина { $z }; контур из { $outlines } фигур

# Relief… (docs/specs/relief-wizard.md §6)
pipeline-relief-ball = инструмент { $tool } — не сферическая фреза и не концевая фреза с радиусом угла: рельеф чистовой обработкой делают одной из них
pipeline-relief-needs-end-mill = для фона или вырезки нужна концевая фреза: укажите её или фрезу для черновой обработки
pipeline-relief-end-mill = инструмент { $tool } — не концевая фреза: фон или вырезку режут ею
pipeline-relief-margin = поле фона должно быть больше 0, а радиус углов не меньше 0, получено { $margin }
pipeline-relief-sink = начальная глубина рельефа под поверхностью заготовки должна быть 0 или больше, получено { $got }
pipeline-relief-nothing = не из чего сделать рельеф
# Layer rules (docs/specs/fewer-clicks.md §4).
pipeline-rule-added = стиль «{ $style }» на слое { $layer }: { $operations }
pipeline-rule-skipped = слой { $layer } пропущен для стиля «{ $style }»: его уже обрабатывает операция
pipeline-rule-failed = стиль «{ $style }» не применён к слою { $layer }: { $reason }
pipeline-rule-unmatched = ни одно правило слоёв не подходит к слоям { $layers }
pipeline-rule-none = ни у одного стиля нет правила слоёв: сначала задайте стилю шаблон слоя
pipeline-pieces-zero-off = фрагмент { $piece }: ноль детали лежит вне его заготовки, поэтому его ноль — левый нижний угол заготовки
pipeline-pieces-empty = у фрагмента { $piece } нечего обрабатывать
pipeline-pieces-no-such = фрагмента { $piece } нет
pipeline-pieces-split = { $label } разрезается по шву фрагмента { $piece }: фреза там врезается в проход
pipeline-pieces-board-larger = фрагменту { $piece } нужна заготовка { $x } × { $y }, больше заготовок { $board_x } × { $board_y }
pipeline-pieces-none = установ не обрабатывается фрагментами

# Nesting (docs/specs/nesting.md)
pipeline-nest-pieces = Установ, режущийся фрагментами, нельзя раскроить: фрагменты не принимают экземпляры
pipeline-nest-two-sided = Двусторонний установ пока нельзя раскроить: детали обратной стороны расставлены по лицевой и остались бы на месте
pipeline-nest-no-parts = В установе нет включённой детали для раскроя
pipeline-nest-needs-board = Заготовка следует за чертежом; для раскроя нужна заготовка постоянного размера: укажите размер (--board 1220x610)
pipeline-nest-no-room = На заготовке не осталось места для раскроя: отступ { $margin } ничего не оставляет
pipeline-nest-count = { $part } режется хотя бы раз: вместо этого выключите деталь
pipeline-nest-not-verified = Раскрой не прошёл проверки — это ошибка раскроя, ничего не изменено: { $reason }
pipeline-nest-surface-travel = Торцевание заготовки доходит до { $reach } по { $axis }, дальше хода станка { $travel }: уменьшите заготовку или отключите торцевание
pipeline-nest-board-fails = Заготовка не проходит проверки ещё до размещения деталей, поэтому раскрой не выполнен: { $reason }
pipeline-nest-done = Размещено { $placed } из { $count }, на { $width } × { $height } заготовки { $board_width } × { $board_height } ({ $share } %)
pipeline-nest-no-better = Лучший раскрой не найден; заготовка осталась как была.
pipeline-nest-unplaced = { $part }, экземпляр { $instance } больше пустой заготовки: выключен
pipeline-nest-all-summary = Все установы разложены заново: размещено { $placed }, заготовок использовано: { $boards }
pipeline-nest-all-unchanged = Все установы разложены заново: лучшей раскладки не найдено; заготовки остались как были.
pipeline-nest-all-board = { $board }: размещено { $count }
pipeline-nest-all-board-made = { $board }, новая заготовка: размещено { $count }
pipeline-nest-all-empty = { $board } теперь пуста: на ней ничего не вырезается
pipeline-nest-all-none = ни один установ нельзя разложить: каждый — обратная сторона, имеет её, режется частями или следует чертежу
pipeline-nest-overflow = Ещё { $count } на { $board }
pipeline-nest-overflow-made = Ещё { $count } на { $board }, новой заготовке как первая
pipeline-nest-board-fixed = Заготовка следовала за чертежом; теперь она { $width } × { $height }, угол в начале координат чертежа
pipeline-nest-travel = Заготовка { $board } по { $axis }, ход станка { $travel }: используется только эта часть

# A part's stock picks its board (docs/specs/parts-and-setups.md §4).
pipeline-stock-thickness = { $thickness }
pipeline-stock-material = { $material }
pipeline-stock-both = { $thickness } { $material }
pipeline-stock-any = любая заготовка
pipeline-part-stock-moved = { $part } вырезается из { $stock }: { $board }
pipeline-part-stock-made = Создан { $board } ({ $stock }) для { $part }
pipeline-part-stock-nowhere = Детали { $id } некуда переносить: она не требует материала или уже на нужной заготовке
pipeline-part-wrong-stock = { $part } нужно вырезать из { $wants }, но эта заготовка — { $board }
pipeline-mirror-line = для оси отражения нужны две разные точки
pipeline-mirror-joined = { $count ->
    [one] { $count } половина соединена
    [few] { $count } половины соединены
   *[other] { $count } половин соединены
} со своим отражением в замкнутую фигуру
pipeline-layer-empty = слою нужно имя
pipeline-points-already = У S{ $id } уже есть точки для правки: выделите её и перетаскивайте их или используйте её форму

# Splines' end directions (docs/specs/spline-polyline-join-tangents.md §4)
pipeline-along-not-open-spline = S{ $id } — не разомкнутый сплайн: направление можно задать только концам разомкнутого сплайна
pipeline-along-nothing = В { $end ->
    [start] первой
   *[end] последней
} точке S{ $id } не кончается ничего, чему можно следовать: линия, дуга, полилиния или сплайн должны кончаться ровно там
pipeline-along-several = В { $end ->
    [start] первой
   *[end] последней
} точке S{ $id } кончается фигур: { $count }; какой следовать — догадка; введите угол
