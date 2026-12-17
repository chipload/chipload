# The header: the top bar and the ribbon of grouped buttons (crates/chipload-gui/src/app/header.rs).

# Export's hover text. $count is the number of parts that are cut (always more than one),
# $part the name of the part the preview shows.
header-export-hover = 保存校验过的 G 代码
header-export-hover-parts = 保存所有被加工部件的校验过的 G 代码（共 { $count } 个部件）
header-export-hover-parts-shown = 保存所有被加工部件的校验过的 G 代码（共 { $count } 个部件）；预览只显示“{ $part }”
header-export-generating-hover = 生成完成后保存 G 代码
header-export-first-hover = 请先生成

# The top bar's icon buttons.
header-open-hover = 打开项目
header-save-hover = 保存项目
header-undo = 撤销
header-redo = 重做
# The colour theme button: what is set now, a click goes on to the next.
header-theme-system-hover = 配色主题：跟随系统。点击切换下一个。
header-theme-light-hover = 配色主题：浅色。点击切换下一个。
header-theme-dark-hover = 配色主题：深色。点击切换下一个。

# The tab with the open project's file name.
header-new-project = 新建项目
header-tab-unsaved-hover =
    { $path }
    有未保存的更改
header-tab-not-saved-hover = 尚未保存

# The ribbon's groups: their captions (shown in capitals) open the menu of the same name.
header-group-file = 文件
header-group-draw = 绘制
header-group-operation = 工序
# FILE: short words under icons.
header-new = 新建
header-new-hover = 新建项目或标牌、导入图纸，或打开项目：开始屏幕的全部选项
header-open = 打开
header-import = 导入
header-import-hover = 从 DXF 或 SVG 新建项目
header-save = 保存

# DRAW: short words under icons, and what each does.
header-circle = 圆
header-circle-hover = 绘制圆：先中心，再圆上一点
header-rectangle = 矩形
header-rectangle-hover = 绘制矩形：两个对角点
header-polyline = 折线
header-polyline-hover = 绘制折线：依次点击各点
header-text = 文字
header-text-hover = 写入文字：点击其起点，然后在“属性”中输入内容
header-sign = 标牌
header-sign-hover = 新建标牌…：文字、边框、样式和刀具在一个对话框中完成；标牌自动绘制，所有加工它的工序自动添加
header-two-sided = 双面
header-two-sided-hover = 双面…：为板材添加背面，配合定位销精确翻面对位，一个对话框完成
header-image = 图像
header-image-hover = 把图片描摹成图形，用于 V 型雕刻或沿路径
header-add-dxf = DXF/SVG
header-add-dxf-hover = 把一个 DXF 或 SVG 加入本项目，与现有内容并存：独立放置和更新
# "FILE > Import": the ribbon group FILE and its Import button.
header-add-dxf-first-hover = 请先用“文件 > 导入”导入 DXF 或 SVG
header-model = 3D 模型
header-model-hover = 一个 STL 模型，用于浮雕雕刻，加入本项目（或新建项目）
# OPERATION: "Follow" is the short word under the icon for a Follow path operation.
header-follow = 沿路径
# $operation is what the operation does (a hover text of its own).
header-needs-selection-hover = { $operation }。请先选中图形。
header-select-shapes-first = 请先选中图形
header-new-profile = 新建轮廓
header-new-pocket = 新建挖槽
header-new-vcarve = 新建 V 型雕刻
header-new-follow-path = 新建沿路径
header-new-chamfer = 新建倒角
header-new-holes = 新建钻孔
header-new-surface = 新建表面铣
header-new-relief = 新建浮雕

# LIBRARY
header-machines = 机床
header-relief = 浮雕
header-relief-hover = 一步生成 3D 模型浮雕：翻转、裁切、定尺寸、粗加工，含背景框或切除
header-tool-library = 刀具库

# VIEW
header-measure = 测量
header-measure-hover = 点击两点得出距离、ΔX、ΔY 和角度。显示内容由画布底栏控制。

# Generate and Export at the ribbon's right end.
header-export = 导出
header-cancel = 取消
header-cancel-hover = 停止生成
header-generate = 生成
header-generate-hover = 规划刀路，写入并校验 G 代码
# Generate is greyed out: the project has no operations yet.
header-generate-no-operations = 还没有可生成的内容：请选中图形，然后添加工序（轮廓、挖槽等）
header-arc = 圆弧
header-arc-hover = 绘制圆弧：起点、终点，再一点经过其上
header-slot = 槽
header-slot-hover = 绘制槽：先两端圆心，再宽度
header-polygon = 多边形
header-polygon-hover = 绘制正多边形：中心，再一个角点（边数在状态栏设置）
header-group-modify = 修改
header-group-wizards = 向导
header-offset = 偏移
header-offset-hover = 在所选图形一定距离处生成新图形：移到一侧，点击或输入距离
header-fillet = 圆角
header-fillet-hover = 用圆弧把绘制图形的任一拐角倒圆：点击角点即可，无需先选中图形（光标靠近时角点会标记）；Shift+点击倒圆所有角点。负半径则绕拐角向内切出圆弧：内弧
header-chamfer = 倒角
header-chamfer-hover = 把绘制图形的任一拐角直线切平：点击角点即可，无需先选中图形（光标靠近时角点会标记）；Shift+点击处理所有角点。要绕拐角向内切出圆弧，请用负半径的圆角（内弧）
header-trim = 修剪
header-trim-hover = 去除光标下绘制图形被其他图形截断的部分：点击要去除的那段
header-extend = 延伸
header-extend-hover = 延长开放绘制图形的直线端点直至与下一图形相交：点击该端点附近
header-break = 打断
header-break-hover = 在点击处断开绘制图形：开放图形分为两段，闭合图形在该处开口
header-union = 并集
header-union-hover = 把选中的闭合图形合并为一个：包含它们覆盖的全部区域
header-subtract = 差集
header-subtract-hover = 从接下来点击的图形中减去选中的闭合图形
header-intersect = 交集
header-intersect-hover = 只保留选中闭合图形共同覆盖的区域
header-array = 阵列
header-array-hover = 按网格复制选中的绘制图形：列数、行数和间距在“所选内容”中设置
header-polar-array = 环形阵列
header-polar-array-hover = 绕你点击的中心复制选中的绘制图形：数量和角度在“所选内容”中设置
header-new-flute = 新建凹槽
header-new-pattern = 新建填充
header-new-prism = 新建棱字
header-new-moulding = 新建线脚
header-rectangle-centre-hover = 绘制矩形：先中心，再一个角点
header-ellipse = 椭圆
header-ellipse-hover = 绘制椭圆：其外接框的两个对角
header-ellipse-centre-hover = 绘制椭圆：先中心，再其外接框的一个角点
header-rectangle-aligned-hover = 绘制矩形：一条边的两个端点，再宽度
header-variants-hint = 点箭头或右键：该图形的其他绘制方式
header-circle-two-hover = 绘制圆：直径的两个端点
header-circle-three-hover = 绘制圆：圆上三点
header-arc-centre-hover = 绘制圆弧：圆心、起点，再终点
header-polygon-side-hover = 绘制正多边形：中心，再一条边的中点（按对边距）
header-polygon-edge-hover = 绘制正多边形：一条边的两个端点；多边形位于该边左侧
header-spline = 样条
header-spline-hover = 绘制样条曲线：点击平滑曲线经过的各点
header-mirror = 镜像
header-mirror-hover = 沿一条线镜像所选绘制图形：点击线上两点，或直接点击一条直线（如中心线）
header-scale = 缩放
header-scale-hover = 按长度缩放所选内容：点击两点，然后输入它们的距离应有的长度；或点击该距离上的第三个点。第一个点保持不动
header-slot-arc-hover = 绘制弧形槽：圆弧的圆心、中心线的起点和终点，再宽度
