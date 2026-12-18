# The menu bar and its menus (crates/chipload-gui/src/app/menu.rs).

menu-language = 语言
menu-language-system = 跟随系统
menu-language-review = { $language }（待校对）
# File menu.
menu-new-project = 新建…
menu-open = 打开…
menu-open-recent = 最近打开
# Empties the list of recent projects.
menu-clear-list = 清空列表
menu-import-dxf = 导入 DXF、SVG 或 STL…
menu-import-image = 导入图片…
menu-import-image-hover = 把图片描摹成图形，用于 V 型雕刻
menu-open-path = 按路径打开…
menu-import-image-path = 从路径导入图片…
menu-several-dxfs = 有多个图纸文件：在浏览器中右键其一进行更新
menu-add-dxf = 添加 DXF 或 SVG 到项目…
menu-add-dxf-hover = 把一个 DXF 或 SVG 加入本项目，与现有内容并存：独立放置和更新
menu-add-dxf-path = 从路径添加 DXF 或 SVG…
menu-save = 保存
menu-save-as = 另存为…
menu-save-path = 保存到路径…
menu-export = 导出 G 代码
menu-export-as = 导出 G 代码为…
menu-export-all = 导出所有装夹…
menu-export-all-hover = 一次导出所有装夹的 G 代码和工艺单，命名为 -S1、-S2…；只有所有装夹都能规划时才写入任何文件
menu-export-path = 导出 G 代码到路径…
menu-export-dxf = 导出图纸为 DXF…
menu-export-dxf-hover = 画布显示的图形按图层导出，供激光切割机、CAD 软件或报价使用
menu-construction = 构造线
menu-construction-hover = 构造几何：显示为虚线并参与吸附，但永不加工。用于绘制时参照的辅助线和辅助圆
menu-toggle-construction = 构造几何开或关
menu-quit = 退出

# Edit: undo, and the selected drawn shapes.
menu-undo = 撤销
menu-redo = 重做
menu-only-drawn = 仅限绘制的图形；导入的图形只能随其文件更改
menu-copy = 复制
menu-paste = 粘贴
menu-mirror-left-right = 左右镜像
menu-mirror-up-down = 上下镜像
menu-mirror-hover = 绕所选绘制图形包围框的中心翻转
menu-delete-shapes = 删除
menu-delete-shapes-hover = 删除所选内容：绘制图形，或整段文字、整张图片、整个 DXF；从导入图纸中单独选出的图形只能随其文件更改
# A selector: the selection written as JSON, for scripts.
menu-copy-selector = 复制为选择器

# Job menu.
menu-cancel-generation = 取消生成
menu-generate = 生成

# View menu.
menu-fit-view = 视图适配
menu-top-view = 俯视图
menu-measure = 测量
menu-measure-hover = 点击两点得出距离、ΔX、ΔY 和角度
menu-3d-view = 3D 视图
menu-z-scale = 3D 中的 Z 比例
menu-reverse-orbit = 反转 3D 左右环绕方向
menu-reverse-orbit-hover = 左右拖动改为绕模型移动视角（Chipload 之前的行为），而不是用鼠标转动模型
menu-sim-detail = 仿真精细度
menu-sim-detail-normal = 普通
menu-sim-detail-fine = 精细
menu-sim-detail-hover = 精细：单元更小，最多 1600 万个，因此仿真最多需要约十倍的时间。在 3D 中放大即可看到细节。
menu-show-grid = 显示网格
menu-show-grid-hover = 吸附网格线，每十格一条加粗线
menu-show-rulers = 显示标尺
menu-show-rulers-hover = 俯视图下沿画布顶部和左侧的标尺：显示图纸坐标并标记光标位置
menu-show-turn-axis = 显示翻转轴
menu-show-turn-axis-hover = 双面板材翻转所绕的轴，以虚线横跨板材显示
menu-show-legend = 显示图例
menu-fold-panels = 隐藏面板
menu-open-panels = 显示面板
menu-panels-hover = 最大画布：隐藏所有面板，再次操作恢复原状
menu-panels = 面板
menu-reset-layout = 重置布局
menu-reset-layout-hover = 面板恢复初始位置：浏览器在左，属性和图形在右，报告在下
menu-auto-update = 自动更新刀路
menu-auto-update-hover = 每次更改半秒后自动生成
menu-show-toolpath = 显示刀路
menu-show-toolpath-hover = 隐藏刀路以查看图纸或仿真毛坯
menu-show-drawing = 显示图纸
menu-show-drawing-hover = 隐藏图纸以只查看毛坯或刀路
menu-show-images = 显示图像
menu-show-images-hover = 已描摹为图形的图片，淡显在毛坯上方
# The stock: the material being cut, as the simulation shows it.
menu-simulate = 仿真
menu-simulation-hint = 显示程序加工后的毛坯：每次移动都按刀具形状切削（越深越暗；红色表示低于毛坯）。仅为显示效果。
# The unit's name, as a choice next to "mm".
menu-units-inch = inch
# Draw menu.
menu-draw-circle = 圆
menu-draw-rectangle = 矩形
menu-draw-ellipse = 椭圆
menu-draw-polyline = 折线
menu-draw-text = 文字
menu-draw-text-hover = 输入文字，然后点击其起点
menu-draw-frame = 边框…
menu-draw-frame-hover = 为标牌加边框：环绕所选内容，或按指定尺寸，带边框线
menu-frame-selection = 在所选内容外加边框…
menu-frame-selection-hover = 在所选图形外画一个仅用于绘制的边框：不含工序。“向导 > 标牌”可生成完整标牌
menu-wizard-sign = 新建标牌…
menu-wizard-sign-hover = 一步生成完整标牌：文字、随文字变化的边框，以及所有加工工序
menu-wizard-two-sided = 双面…
menu-wizard-two-sided-hover = 一步为板材生成带定位销的背面，或修改已有的背面
menu-wizard-relief = 浮雕…

# Help menu.
menu-user-guide = 用户指南
menu-shortcuts = 键盘快捷键
menu-about = 关于与许可

# The status bar under the canvas. What the toolpath is of, with several parts:
menu-status-part-of = 部件 { $part } / 共 { $count }
menu-status-all-parts = 所有部件
# $time: how long the program runs, e.g. "12 min 30 s".
menu-status-cycle = 加工时间 { $time }
menu-status-time-hover = 预计加工时间（详情见报告）
menu-status-active-part = 当前部件：{ $name }
menu-status-active-part-hover = 新工序加入当前部件（浏览器中右键某部件可设为当前）
menu-status-units-hover = 长度按此单位显示（视图 > 单位）
# $step: the grid's step with its unit, e.g. "10 mm".
menu-status-grid = 网格 { $step }
menu-status-grid-hover = 网格步距：绘制时的点击吸附到网格（按 G 隐藏）
menu-status-post-hover = 后处理器（机床）
# Pieces in all, from every part that is cut.
menu-status-pieces = 共 { $count } 件
menu-status-copies = 加工 { $count } 次
# The cursor in program coordinates (from the work zero), after the drawing's X and Y.
menu-status-work = （工件 X { $x }  Y { $y }）
# $target: what the cursor snapped to, e.g. "end of #4".
menu-snapped-to = — 吸附到 { $target }
menu-generating = 生成中…
# $snapped: empty, or "— snapped to …" with a space before it.
menu-dragging = 拖动至 ({ $x }, { $y }){ $snapped }（Alt：不吸附；Shift：15° 步进；在线段上按 Ctrl 插入点，Shift 弯成圆弧）
menu-dragging-instance = 移动实例（Shift：15° 步进；Esc 还原）
# The status bar's hint: items parted by " · "; what is in [brackets] is shown as a
# key cap (keys or a mouse action), so keep the brackets round the keys.
menu-status-hint = [Space+拖动] 移动视图 · [点击] 整体选中图纸、图片、文字或组合 · [双击] 选中单条轮廓 · [Ctrl+点击] 增减选择 · [Esc] 取消
menu-status-simulate-hint = 仿真：[拖动] 平移（3D 为环绕）· 点击工序编号可打开 · [F6] 返回编辑
menu-join-ends = 连接端点…
menu-join-ends-hover = 把端点几乎相接的开放绘制折线和样条曲线连接成一条：作用于所选图形，未选时作用于全部
menu-join-ends-disabled-hover = 没有绘制图形。DXF 的图形需先分解才能连接（在浏览器中右键它）。
menu-draw-arc = 圆弧
menu-draw-slot = 槽
menu-draw-polygon = 多边形
menu-polygon-sides = 边数
menu-polygon-star = 星形
menu-polygon-star-hover = 绘制星形：每两个角点之间有一个内凹角；此时“边数”为角点数
menu-polygon-inner = 内径比例
menu-polygon-inner-hover = 内凹角点到中心的距离占半径的比例：0.382 为经典五角星，0.5 偏胖，0.2 偏瘦
menu-modify-offset = 偏移
menu-modify-fillet = 圆角
menu-modify-chamfer = 倒角
menu-modify-trim = 修剪
menu-modify-extend = 延伸
menu-modify-break = 打断
menu-modify-union = 并集
menu-modify-subtract = 差集
menu-modify-intersect = 交集
menu-modify-array = 阵列
menu-modify-polar-array = 环形阵列

## The menu bar in the top bar (docs/specs/menu-bar.md)
menu-bar-file = 文件
menu-bar-edit = 编辑
menu-bar-view = 视图
menu-bar-draw = 绘制
menu-bar-modify = 修改
menu-bar-operation = 工序
menu-bar-wizards = 向导
menu-bar-library = 库
menu-bar-help = 帮助
menu-preferences = 首选项…
menu-preferences-hover = 在浏览器中“库”下方的首选项：单位、语言、配色主题、工艺单、自动更新
menu-draw-spline = 样条
menu-modify-mirror = 沿一条线镜像
menu-modify-scale = 按长度缩放
menu-snap = 吸附到网格和图形
edit-menu-make-points = 转换为折线
edit-menu-make-points-hover = 轮廓相同的折线，顶点可逐个编辑；图形编号不变，其工序仍加工它
edit-menu-points-made = S{ $id } 已变为折线：在画布上拖动其顶点，或在它的表单中编辑
edit-menu-points-not-made = 无法转换为折线
menu-polyline-radius = 圆角半径
menu-polyline-radius-hover = 正在绘制的折线的每个角都按此半径倒圆（0：尖角）；边太短的角取能容纳的最大半径
menu-polyline-line = 直线
menu-polyline-line-hover = 之后的各边为直线
menu-polyline-arc = 圆弧
menu-polyline-arc-hover = 之后的各边为圆弧，每段与前一段平滑相接；点击处为该段终点

# The canvas's right-click menu on a selection (docs/specs/editing-shortcuts.md).
edit-menu-cut = 剪切
edit-menu-paste-here-hover = 把复制的图形居中粘贴到此处
edit-menu-layer = 图层
edit-menu-new-layer = 新建图层…
edit-menu-new-layer-hover = 输入名称并按回车：选中的绘制图形移到该图层
edit-menu-layer-moved = { $count ->
    [0] 该图形已在图层“{ $layer }”上。
   *[other] { $count } 个图形已在图层“{ $layer }”上。
}
edit-menu-layer-refused = 无法更改图层
edit-menu-properties = 属性
edit-menu-properties-hover = 在“属性”面板中显示所选内容
edit-menu-delete-points = { $count ->
    [0] 删除点
   *[other] 删除 { $count } 个点
}
edit-menu-start-here = 从此处起刀
edit-menu-start-here-hover = 加工此轮廓的每个工序都从该点开始
edit-menu-start-here-disabled-hover = 没有带起点的工序加工此轮廓
edit-menu-delete-segment = 删除线段
edit-menu-delete-segment-hover = 去掉这一段：在端部则折线变短，在中间则分成两条，闭合折线在此处断开
edit-menu-delete-segment-disabled-hover = 右键点击折线的一段。矩形、多边形、圆、椭圆或样条曲线需先“转换为折线”
edit-menu-segment-deleted = 已删除 S{ $id } 的一段
edit-menu-segment-split = S{ $id } 现分为两条：S{ $new } 是新的一条
edit-menu-points-least = 此图形至少需要 { $least } 个点：删除后点数将不足
edit-menu-points-deleted = { $count ->
    [0] 已删除该点。
   *[other] 已删除 { $count } 个点。
}
edit-menu-points-refused = 无法删除这些点
edit-menu-started-here = 起刀点已设为该点。
