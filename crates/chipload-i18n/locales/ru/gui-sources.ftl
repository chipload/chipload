sources-drawing = Чертёж
sources-drawing-hover = Файлы чертежей, изображения, тексты и начерченные объекты; правая кнопка — добавить
sources-add-dxf = Добавить DXF или SVG…
sources-add-dxf-hover = Ещё одна деталь: DXF или SVG с независимыми размещением и обновлением
sources-add-dxf-disabled-hover = Файл > Импортировать DXF или SVG создаёт проект из чертежа
sources-import-image = Импортировать изображение…
sources-import-image-hover = Векторизовать изображение для V-гравировки
sources-add-text = Добавить текст
sources-add-text-hover = Введите текст, затем укажите его начало
sources-no-shapes = Геометрии пока нет.
sources-dxf-filter = Чертежи (DXF, SVG)
sources-image-title = { $file } (изображение { $id })
sources-text-title = { $text } (текст { $id })
sources-rectangles = Прямоугольники
sources-circles = Окружности
sources-polylines = Полилинии
sources-other-paths = Прочие линии
sources-dxf-hover = Щелчок выделяет весь файл: созданная по нему операция следует его обновлениям. Положение и масштаб — в свойствах; правая кнопка — дополнительные действия
sources-image-hover = Щелчок выделяет всё изображение: операция следует повторной векторизации. Размер и положение — в свойствах; двойной щелчок — настройки векторизации
sources-text-hover = Щелчок выделяет весь текст: операция следует его изменениям. Содержимое, шрифт, размер и положение — в свойствах
sources-drawn-hover = Щелчок выделяет эти объекты; Ctrl+щелчок добавляет их
sources-layer-hover = Щелчок выделяет слой этого файла: созданная по нему операция обрабатывает только этот слой данного файла
sources-select = Выделить
sources-show = Показать
sources-hide = Скрыть
sources-show-only-layer = Показать только этот слой
sources-show-all-layers = Показать все слои
sources-show-only-layer-hover = Показываются только слои с этим именем — во всех DXF, изображениях, текстах и видах нарисованных объектов (Alt+щелчок по глазу). Ещё раз — показываются все слои. Скрытые объекты всё равно обрабатываются.
sources-place = Разместить…
sources-place-hover = Перемещение, поворот и масштаб файла чертежа в его свойствах
sources-update-from-dxf = Обновить из DXF или SVG…
sources-update-from-path = Обновить по пути…
sources-remove-dxf-hover = Удалить файл чертежа и его геометрию
sources-trace-settings = Настройки векторизации…
sources-trace-settings-hover = Порог, сглаживание, границы или средние линии; размер и положение — в свойствах
sources-remove-image-hover = Удалить изображение и его геометрию
sources-remove-text-hover = Удалить текст и его буквы
sources-project-incomplete = Проект не готов:
sources-remove-dxf-failed = Не удалось удалить файл чертежа:
sources-explode = Разбить на объекты…
sources-explode-image-hover = Преобразовать векторизованную геометрию в редактируемые начерченные объекты; изображение будет удалено
sources-explode-text-hover = Преобразовать буквы в редактируемые начерченные объекты; изменить содержимое текста больше не получится
sources-explode-hover = Преобразовать геометрию файла в редактируемые начерченные объекты; связь с файлом будет удалена
sources-explode-failed = Не удалось разбить файл чертежа:
sources-join-failed = Не удалось соединить геометрию:
sources-drawn-layer-hover = Щелчок — выделить объекты; значок глаза — скрыть
sources-shape-hover = Щелчок — выделить; Ctrl+щелчок — добавить или убрать; правая кнопка — переименовать, копировать или удалить
sources-rename = Переименовать…
sources-copy-shape = Копировать
sources-delete-shape = Удалить
sources-polygons = Многоугольники
sources-splines = Сплайны
sources-ellipses = Эллипсы

sources-contour-row = №{ $id }  { $state }
sources-contour-state = { $state ->
    [hole] отверстие
    [open] разомкнут
    [invalid] ошибка
    [construction] вспомогательная
   *[outer] внешний
}
sources-contour-size = { $width } × { $height }
sources-contour-hover = Щелчок выбирает только этот контур и показывает его на холсте; Ctrl+щелчок добавляет или убирает его, как на холсте
sources-select-layer = Выбрать слой
