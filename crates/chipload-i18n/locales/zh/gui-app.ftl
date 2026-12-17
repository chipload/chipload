# The main window: opening, importing, saving and exporting, parts, rest passes, the
# selection (crates/chipload-gui/src/app/mod.rs).

# The heading of the right-hand panel.
app-properties = 属性

app-start-hint = 导入 DXF 或 SVG（Ctrl+I）开始一个项目，或打开已有项目（Ctrl+O）。

app-cannot-open = 无法打开 { $file }：
app-project = 项目：{ $file }
app-old-schema = 此文件的格式版本为 { $version }；保存后将写入版本 { $current }。

app-new-project = 已新建项目。
# $what: a machine or tool from the user's library, e.g. machine "Router".
app-started-with = 起始配置：{ $what }。
app-new-project-next = 从“绘制”菜单绘制图形，或用“添加 DXF/SVG”导入图纸。请检查装夹下的板材、“机床”下的机床设置和“刀具”下的刀具。
app-units-missing = { $file } 未声明使用的单位；请选择 mm 或 inch。
app-px-missing = { $file } 只给出像素尺寸；请选择其像素密度。
app-cannot-import = 无法导入 { $file }：
app-new-project-from = 已从 { $file } 新建项目（{ $shapes } 个图形）。
app-import-next = 选中轮廓，然后新建轮廓或新建挖槽。请检查装夹下的板材、“机床”下的机床设置和“刀具”下的刀具。

# Followed by the list of problems.
app-project-incomplete = 项目尚未完整：
app-lost-geometry = 部分工序丢失了几何图形：请重新选择
app-could-not-update-drawing = 无法更新图纸：
app-could-not-add = 无法添加 { $file }：
app-could-not-move-drawing = 无法移动图纸：

# The distance between a grid's cells; $dy and $gap carry their unit.
app-pitch-set = 间距 { $dx } × { $dy }（间隙 { $gap }）
app-pitch-needs-plan = 无法按间隙设置间距：需要先规划部件。
app-instance-needs-plan = 无法放置新实例：需要先规划部件。

app-deleted-part = { $count ->
    [0] 已删除部件 { $name }（Ctrl+Z 可恢复）
   *[other] 已删除部件 { $name } 及其 { $count } 个工序（Ctrl+Z 可恢复）
}
app-part-needed = 项目至少需要一个部件
app-board-surface-stays = 整板表面铣工序属于其装夹，且始终排在首位

# A rest pass clears what a larger tool left in a pocket.
app-could-not-add-rest-pass = 无法添加残料精修：{ $error }
app-could-not-add-floor-pass = 无法添加槽底精修：{ $error }
app-setup-refused = 无法更改装夹：{ $error }
app-dowels-placed = 已重新放置定位销孔，避开两面的切削区域。若工件零点在第一个销上，零点已随之移动。
app-setup-has-operations = 此装夹中含有带工序的部件：请先把它们移到其他装夹，或删除。
app-exported-setup = 只导出了装夹“{ $name }”：请切换到其他装夹并分别导出。
app-floor-no-endmill = 项目或你的刀具库中没有立铣刀
app-rest-with-corners = 此挖槽带有狗骨或 T 形让位角，残料精修目前无法与其同时使用。这些让位角已经达到了残料精修的效果。
# $tool: a tool number such as T3.
app-rest-tool-missing = 刀具 { $tool } 不在项目中：请先给挖槽指定刀具。
app-rest-no-smaller = 项目或你的刀具库中没有比 { $tool }（{ $diameter }）更小的立铣刀。请先在“刀具”下添加一把，再右键挖槽。
app-now-rest-pass = 工序 { $op } 现在是工序 { $parent } 的残料精修；它在本组挖槽加工完成后执行

app-generate-before-export = 导出 G 代码前请先生成（F5）。
app-planning-then-export = 正在规划所有部件，然后导出
app-planning-part-then-export = 正在规划部件 { $name }，然后导出
app-could-not-export = 无法导出 { $path }：
app-dxf-exported = 已写入 { $path }。
app-could-not-export-dxf = 图纸未导出：
app-sheet-failed = G 代码已导出，但无法写入工艺单 { $path }：
app-exported-n-files = 已导出 { $count } 个文件：换刀后请重新对 Z 零点，X 和 Y 零点保持不变。
app-sheet-for-operator = 供操作者查看的工艺单：{ $path }
app-exported-files = 已在 { $path } 旁导出 { $count } 个文件
app-exported-files-sheet = 已在 { $path } 旁导出 { $count } 个文件和工艺单 { $sheet }
app-exported = 已导出 { $path }
app-export-all-running = 正在规划并写入所有装夹…
app-exported-all = 已导出 { $setups } 个装夹、{ $count } 个文件，位于 { $path } 旁
app-export-all-failed = 无法导出所有装夹；未写入任何文件
app-export-all-stopped = 所有装夹的导出意外中止；可能未写入任何文件
app-exported-sheet = 已导出 { $path } 和工艺单 { $sheet }

app-cannot-save-yet = 项目尚无法保存：
app-could-not-save = 无法保存 { $path }：
app-saved = 已保存 { $path }

# What is selected on the canvas.
app-nothing-selected = 未选中任何对象。
# $count contours selected; $what says how (one of the texts below); $list their numbers.
app-selected = 已选中 { $count } 条（{ $what }）：{ $list }
app-selection-layer = 图层 { $layer }
app-selection-dxf = 图纸 { $id }
app-selection-image = 图像 { $id }
app-selection-model = 模型 { $id }
app-selection-text = 文字 { $id }
# $source: one of the three texts above.
app-selection-left-out = { $source }，{ $count } 个未选中
app-left-out-of-op = 已从{ $op }中排除；再次 Ctrl+点击可恢复
app-back-in-op = 已恢复到{ $op }
app-selection-contours = 轮廓
# Open contours (not closed) are not cut.
app-open-not-cut = 开放轮廓（不加工）：{ $list }

# File menu, for a project started without a drawing.
app-import-dxf-into-project = 导入 DXF 或 SVG 到项目…
app-import-dxf-into-project-path = 从路径导入 DXF 或 SVG 到项目…
# File menu, a new version of the project's drawing.
app-update-drawing-from-dxf = 从 DXF 或 SVG 更新图纸…
app-update-drawing-from-path = 从路径更新图纸…

# The Nest window (docs/specs/nesting.md §7)
nest-menu = 排样…
nest-menu-hover = 排样…：装夹中所有部件的所有实例尽可能紧密地排到其板材上，按间隙留距；先在对话框中预览
nest-again = 再次排样
nest-again-hover = 用上次排样时的间隙、边距和旋转方式重新排样本装夹，不弹对话框
nest-all = 重新排样所有装夹
nest-all-hover = 把所有板材作为一个整体池重新排样：先填满第一块，再填下一块；放不下的排到新板材上。空板材保留。
nest-all-disabled-hover = 需要至少两个可排样的装夹（有自身尺寸，非双面、非拼块）
nest-all-running = 正在重新排样所有装夹…
nest-title = 排样：{ $setup }
nest-title-one = 排样
nest-board-follows = 板材跟随图纸：排样会给出该尺寸，其角点位于图纸原点。
nest-board = 板材
nest-gap = 间隙
nest-gap-hover = 两个实例切削区域之间的最小距离：留出的板材连接带保持板材刚性和连接桥牢固
nest-margin = 边距
nest-margin-hover = 板材边缘预留的空间，用于螺丝或压夹
nest-goal = 目标
nest-goal-hover = 排样在尽量多放置的前提下，尽量缩小什么
nest-goal-compact = 紧凑
nest-goal-compact-hover = 围住部件的最小框：左下角一个块，其余板材呈 L 形环绕
nest-goal-low = 顶部留空
nest-goal-low-hover = 部件沿全宽尽量靠下：顶部留出一条空带
nest-goal-left = 右侧留空
nest-goal-left-hover = 部件沿全高尽量靠左：右侧留出一条空带
nest-part = 部件
nest-count = 次数
nest-count-hover = 该部件加工的次数：先增删实例，而不是增删部件本身
nest-turns = 旋转
nest-turns-none = 按原样
nest-turns-half = 180° 旋转
nest-turns-quarter = 90° 旋转
nest-turns-every-15 = 每 15°
nest-running = 排样中…
nest-stale = 设置已更改：点击“预览”查看排样结果
nest-apply = 应用
nest-preview = 预览
nest-stopped-unexpectedly = 排样意外中止
