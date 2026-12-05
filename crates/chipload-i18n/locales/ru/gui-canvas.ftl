canvas-reset-start = Сбросить начало
canvas-reset-start-disabled-hover = Начало этого витка выбрано Chipload
canvas-turn-axis = ⟲ Ось переворота
canvas-select-contour = Выделить №{ $id }
canvas-select-layer = Выделить слой { $layer }
canvas-select-similar = Выделить похожие
canvas-select-similar-hover = Окружности того же диаметра на любом слое или фигуры того же размера на этом слое. Ctrl: добавить к выделению
canvas-select-inside = Выделить внутренние
canvas-select-inside-hover = Замкнутые фигуры внутри этой: карманы и отверстия детали. Ctrl: добавить к выделению
canvas-text-along = Текст вдоль этой фигуры
canvas-text-along-hover = Поставить выбранные тексты вдоль выбранной фигуры, каждый на своём месте; буквы следуют за фигурой при её изменении
canvas-text-along-new = Новый текст вдоль этой фигуры
canvas-text-along-new-hover = Новый текст на середине выбранной фигуры; буквы следуют за ней при её изменении (также T при выбранной фигуре)
canvas-right-click-hint = Щёлкните контур правой кнопкой, чтобы выделить его слой.
canvas-start-moved-hover = Начало витка: перетащите вдоль него; правая кнопка — сброс
canvas-start-hover = Начало витка: перетащите вдоль него, чтобы переместить
canvas-tab-hover = Перемычка: перетащите вдоль витка; правая кнопка — удалить или распределить перемычки равномерно
canvas-tab-hover-placed = Перемычка установлена вручную: перетащите вдоль витка; правая кнопка — удалить или распределить перемычки равномерно
canvas-drop-refused = Не перемещено: { $reason }
canvas-tab-remove = Удалить перемычку
canvas-tab-even = Заново расставить перемычки витка
canvas-tab-add = Добавить перемычку здесь
canvas-corner-hover = Угол в { $at }, { $angle }°: { $gets }. Нажмите для индивидуальной настройки
canvas-corner-hover-own = Угол в { $at }, { $angle }°: { $gets }, индивидуальная настройка. Нажмите, чтобы изменить
canvas-corner-hover-unreached = Угол в { $at }, { $angle }°: { $gets }, но инструмент не достигает его, поэтому он остаётся скруглённым. Нажмите, чтобы выбрать
canvas-corner-as-operation = Как в операции ({ $gets })
canvas-corner-round = Скругление
canvas-corner-dogbone = Разгрузка dogbone
canvas-corner-tbone-longer = T-bone вдоль длинной стенки
canvas-corner-tbone-shorter = T-bone вдоль короткой стенки
canvas-corner-gets-round = скругление
canvas-corner-gets-dogbone = разгрузка dogbone
canvas-corner-gets-tbone-longer = T-bone вдоль длинной стенки
canvas-corner-gets-tbone-shorter = T-bone вдоль короткой стенки
canvas-plunges = { $operation }: { $count ->
    [one] врезание
    [few] врезания
   *[other] врезания
} { $numbers } из { $total }
canvas-rejected-toolpath = Отклонённая траектория
canvas-updating-toolpath = Обновление траектории…
canvas-toolpath-out-of-date = Траектория устарела
canvas-generate = Рассчитать
canvas-generate-hover = Проект изменён после расчёта (F5)
canvas-updating-simulation = Обновление симуляции…
canvas-legend = Обозначения
canvas-legend-hover = Что показано в рабочей области
canvas-show-toolpath = Показать траекторию
canvas-show-toolpath-hover = Скройте траекторию, чтобы увидеть чертёж или заготовку после симуляции

## Компас (docs/specs/compass.md).
compass-menu-item = Компас
compass-hover = Двигайте вдоль стрелки, поворачивайте кольцом, тащите центр на точку; правой кнопкой — копия или массив; пробел открепляет компас, чтобы его поставить
compass-select-first = Сначала выделите нарисованные фигуры, группу, картинку, текст, 3D-модель или весь чертёж, затем Q
compass-unlocked = Компас откреплён: перетащите его на место, пробел закрепит
compass-locked = Компас закреплён: перетаскивание двигает выделение
compass-typed-unreadable = Не удалось прочитать: введите длину, угол в градусах или ΔX и ΔY
compass-move-here = Переместить сюда
compass-turn-here = Повернуть сюда
compass-copy-here = Копировать сюда
compass-linear-array = Линейный массив…
compass-circular-array = Круговой массив…
compass-copies-drawn-only = Копировать можно только нарисованные фигуры
compass-status = Компас: тащите стрелку, кольцо или центр; правой кнопкой — копия; пробел открепляет; Q или Esc скрывает
compass-status-arrow = Тащите, чтобы двигать вдоль стрелки; двойной щелчок — ввести расстояние; правой кнопкой — копия или линейный массив; правый щелчок — переместить к точке
compass-status-ring = Тащите, чтобы поворачивать вокруг центра шагами по 15° (Alt: 0,1°); двойной щелчок — ввести угол; правой кнопкой — круговой массив
compass-status-centre = Тащите, чтобы двигать свободно, центр прилипает к точкам; двойной щелчок — ввести ΔX и ΔY; правый щелчок — переместить к точке
compass-status-place = Тащите, чтобы поставить компас на точку; пробел закрепит
compass-status-aim = Тащите, чтобы повернуть оси компаса или положить одну вдоль линии; пробел закрепит
compass-to-point = К точке
compass-to-point-hover = Затем щёлкните точку: выделение переместится туда (с привязкой, как при перетаскивании)
compass-to-centre = К центру
compass-to-centre-hover = Затем щёлкните фигуру: выделение переместится в её центр (центр окружности или дуги, иначе середину её рамки)
compass-no-centre-here = Здесь нет фигуры: щёлкните фигуру, чтобы переместиться в её центр (Esc — отмена)
compass-status-pick-point = Щёлкните точку, куда переместить выделение (Alt — без привязки; Esc — отмена)
compass-status-pick-point-axis = Щёлкните точку: выделение переместится к ней вдоль стрелки (Alt — без привязки; Esc — отмена)
compass-status-pick-centre = Щёлкните фигуру: выделение переместится в её центр (Esc — отмена)
compass-status-pick-centre-axis = Щёлкните фигуру: выделение переместится вдоль стрелки к её центру (Esc — отмена)
compass-value-distance = Расстояние
compass-value-angle = Угол
compass-value-delta = ΔX ΔY
# A part cut elsewhere than drawn: the label on the dashed box round its shapes
# (docs/specs/part-placement.md §4).
canvas-tab-drawing = Чертёж
canvas-tab-drawing-hover = Объекты всех деталей там, где они начерчены: чертите и изменяйте их здесь.
canvas-tab-setup-hover = Её заготовка и экземпляры на ней там, где они вырезаются: размещайте, поворачивайте и раскладывайте их здесь.
canvas-tab-add-hover = Добавить установ: ещё одна заготовка
canvas-tab-back = { $name } (обратная сторона)
