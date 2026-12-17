# Help > Keyboard shortcuts (crates/chipload-gui/src/app/shortcuts.rs).

shortcuts-window = 键盘快捷键

# The window's group headings: menus (File, Edit, View, Help), the Generate button, and
# what is done on the canvas or while drawing a shape.
shortcuts-group-file = 文件
shortcuts-group-edit = 编辑
shortcuts-group-generate = 生成
shortcuts-group-view = 视图
shortcuts-group-help = 帮助
shortcuts-group-canvas = 画布
shortcuts-group-drawing = 绘制

# What each keyboard shortcut does.
shortcuts-copy-selector = 把所选内容复制为选择器（JSON）
shortcuts-save-as = 另存为
shortcuts-redo = 重做
shortcuts-copy = 复制选中的绘制图形
shortcuts-cut = 剪切选中的绘制图形（复制后删除）
shortcuts-paste = 粘贴（在画布上时粘贴到光标处）
shortcuts-new = 新建项目
shortcuts-open = 打开项目
shortcuts-import = 从 DXF 或 SVG 新建项目
shortcuts-save = 保存
shortcuts-export = 导出 G 代码：首次询问位置，之后写入同一文件
shortcuts-export-as = 导出 G 代码为…（每次都询问）
shortcuts-quick-menu = 快捷菜单：为所选内容添加工序或套用样式
shortcuts-compass = 对所选内容使用罗盘：移动、旋转、复制与阵列
shortcuts-quit = 退出
shortcuts-undo = 撤销
shortcuts-move-up = 工序上移
shortcuts-move-down = 工序下移
shortcuts-generate = 生成刀路和 G 代码
shortcuts-fit = 视图适配
shortcuts-top-view = 俯视图
shortcuts-grid = 显示或隐藏网格
shortcuts-snap = 吸附开或关
shortcuts-simulate = 仿真或编辑
shortcuts-measure = 测量：点击两点得出距离和角度
shortcuts-panels = 隐藏全部面板以获得最大画布，或恢复面板
shortcuts-this-list = 本列表

# Mouse actions and keys that aren't menu shortcuts: the keys column (key names as on the
# keyboard), then what they do.
shortcuts-click = 点击
shortcuts-click-select = 选中一条轮廓
shortcuts-ctrl-click = Ctrl+点击
shortcuts-ctrl-click-what = 把轮廓加入选择，或从选择中移除
shortcuts-right-click = 右键点击
shortcuts-right-click-what = 选中轮廓或其图层；重置被移动的环形起点
shortcuts-scroll = 滚轮
shortcuts-scroll-what = 以光标为中心缩放
shortcuts-drag = 拖动框选
shortcuts-drag-what = 框选：从左到右选中完全在框内的，从右到左选中被框触及的；Shift 追加，Ctrl 增减
shortcuts-pan-drag = 右键或中键拖动，Space+拖动
shortcuts-pan-drag-what = 平移视图
shortcuts-delete = Delete
shortcuts-delete-what = 删除所选：画布上的绘制图形、文字、图片或 DXF；浏览器中的工序、残料精修、刀具或库条目
shortcuts-escape = Esc
shortcuts-escape-clear = 取消选择
# A ring: a profile's closed path; its start can be dragged on the canvas.
shortcuts-drag-start = 拖动环形刀路起点
shortcuts-drag-start-what = 移动环形刀路的起点位置
shortcuts-drop = 拖入文件
shortcuts-drop-what = 打开 .chipload 项目，或从 .dxf/.svg 新建项目
shortcuts-click-point = 放置一个点（吸附到端点、圆心和线段中点）
shortcuts-alt = Alt
shortcuts-alt-what = 按住：不吸附
shortcuts-enter = 回车、双击
shortcuts-enter-what = 结束折线绘制；没有选择工具时，用上一次的工具继续绘制
shortcuts-backspace = Backspace
shortcuts-backspace-what = 撤回上一个点
shortcuts-escape-stop = 停止绘制
shortcuts-drag-handle = 拖动手柄
shortcuts-drag-handle-what = 移动点、圆心或角点；旋转矩形
shortcuts-drag-middle = 拖动折线的一条边
shortcuts-drag-middle-what = 移动该线段
shortcuts-ctrl-drag-middle = Ctrl+拖动折线的一条边
shortcuts-ctrl-drag-middle-what = 在该处插入一个点
shortcuts-shift-drag-middle = Shift+拖动折线的一条边
shortcuts-shift-drag-middle-what = 把该线段弯成圆弧
shortcuts-draw-polyline = 绘制折线
shortcuts-draw-circle = 绘制圆
shortcuts-draw-rectangle = 绘制矩形
shortcuts-draw-ellipse = 绘制椭圆
shortcuts-type-value = 输入数字
shortcuts-type-value-what = 精确定点：x,y  @dx,dy  长度  长度<角度
shortcuts-shift = Shift
shortcuts-shift-what = 按住：直线以 15° 步进
shortcuts-drag-shape = 拖动绘制的图形
shortcuts-drag-shape-what = 移动它（选中的图形随之移动）；有吸附，Shift 限制为 15° 步进
shortcuts-orbit-drag = 在 3D 视图中拖动
shortcuts-orbit-drag-what = 环绕旋转；Shift+拖动平移
shortcuts-draw-arc = 绘制圆弧
shortcuts-draw-slot = 绘制槽
shortcuts-draw-polygon = 绘制多边形
shortcuts-offset = 偏移所选图形
shortcuts-trim = 修剪绘制图形
shortcuts-construction = 构造线：用于之后绘制的图形，或所选图形
shortcuts-group = 组合所选
shortcuts-ungroup = 取消组合
shortcuts-draw-spline = 绘制样条曲线
shortcuts-mirror = 沿一条线镜像
