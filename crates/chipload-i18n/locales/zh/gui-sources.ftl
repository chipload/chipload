# The Browser's Drawing folder: the project's DXFs with their layers, its pictures, texts
# and drawn shapes (crates/chipload-gui/src/app/sources.rs).

# The folder's name: everything that is drawn, a noun.
sources-drawing = 图纸
sources-drawing-hover = 图纸文件、图片、文字和绘制的图形；右键可添加
sources-add-dxf = 添加 DXF 或 SVG…
sources-add-dxf-hover = 另一个部件：一个可独立放置和更新的 DXF 或 SVG
# "File > Import DXF" names a menu item.
sources-add-dxf-disabled-hover = 用“文件 > 导入 DXF 或 SVG”从一个图纸文件开始项目
sources-import-image = 导入图片…
sources-import-image-hover = 把图片描摹成图形，用于 V 型雕刻
sources-add-text = 添加文字
sources-add-text-hover = 输入文字，然后点击其起点
sources-no-shapes = 还没有图形。
# The name of drawing files (DXF, SVG) in the file dialog's filter.
sources-dxf-filter = 图纸文件 (DXF, SVG)

# Rows of the folder. $file: the picture's file name; $text: what the text says.
sources-image-title = { $file }（图像 { $id }）
sources-text-title = { $text }（文字 { $id }）
# Rows for the shapes drawn in the app, by kind.
sources-rectangles = 矩形
sources-circles = 圆
sources-polylines = 折线
sources-other-paths = 其他路径

sources-dxf-hover = 点击选中整个文件：由它生成的工序会跟随其更新。位置和比例显示在“属性”中；右键查看更多
sources-image-hover = 点击选中整张图片：由它生成的工序会跟随其重新描摹。尺寸和位置显示在“属性”中；双击打开描摹设置
sources-text-hover = 点击选中整段文字：由它生成的工序会跟随其更改。内容、字体、字号和位置在“属性”中
sources-drawn-hover = 点击选中这些图形；Ctrl+点击可追加选择
sources-layer-hover = 点击选中此文件的该图层：由它生成的工序只加工该文件的这一图层

# Right-click menu items, verbs.
sources-select = 选中
sources-show = 显示
sources-hide = 隐藏
sources-show-only-layer = 只显示此图层
sources-show-all-layers = 显示所有图层
sources-show-only-layer-hover = 只显示该名称的图层，覆盖所有 DXF、图片、文字和绘制的图形类型（在眼睛图标上 Alt+点击）。再操作一次恢复全部显示。被隐藏的图形仍会被加工。
sources-place = 放置…
sources-place-hover = 在其属性中移动、旋转或缩放此图纸文件
sources-update-from-dxf = 从 DXF 或 SVG 更新…
sources-update-from-path = 从路径更新…
sources-remove-dxf-hover = 移除此图纸文件及其图形
sources-trace-settings = 描摹设置…
sources-trace-settings-hover = 阈值、平滑、轮廓或中心线；尺寸和位置在其属性中
sources-remove-image-hover = 移除该图片及其图形
sources-remove-text-hover = 移除该文字及其字形

# Followed by the project's problems, one per line.
sources-project-incomplete = 项目尚未完整：
# Followed by the error on its own line.
sources-remove-dxf-failed = 无法移除图纸文件：
sources-explode = 分解为图形…
sources-explode-hover = 把此文件的图形转为可编辑的绘制图形；与原文件的关联解除
sources-explode-image-hover = 把描摹出的图形转为可编辑的绘制图形；图片移除
sources-explode-text-hover = 把字形转为可编辑的绘制图形；文字内容将无法再编辑
sources-explode-failed = 无法分解图纸文件：
sources-join-failed = 无法连接图形：
sources-drawn-layer-hover = 点击选中这些图形；眼睛图标可隐藏它们
sources-shape-hover = 点击选中；Ctrl+点击可追加或移除；右键可重命名、复制或删除
sources-rename = 重命名…
sources-copy-shape = 复制
sources-delete-shape = 删除
sources-polygons = 多边形
sources-splines = 样条曲线
sources-ellipses = 椭圆

sources-contour-row = #{ $id }  { $state }
sources-contour-state = { $state ->
    [hole] 孔
    [open] 开放
    [invalid] 无效
    [construction] 构造线
   *[outer] 外轮廓
}
sources-contour-size = { $width } × { $height }
sources-contour-hover = 单击只选中此轮廓并在画布上显示；Ctrl+点击可追加或移除，与画布上相同
sources-select-layer = 选择图层
