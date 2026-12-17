# File > Import image… and the window that traces a picture into shapes
# (crates/chipload-gui/src/app/images.rs).

# The name of picture files in the file dialog's filter.
images-pictures-filter = 图片
images-cannot-read = 无法读取 { $path }：{ $error }
# Followed by the error on its own line.
images-cannot-import = 无法导入 { $path }：
# Followed by the error on its own line.
images-trace-at-size-failed = 无法按该尺寸描摹图片：
images-tracing-failed = 描摹图片失败
# After a picture is traced into the project. "V-carve (ribbon)" is the ribbon's V-carve button.
images-traced-next = 图片已选中：用（工具栏的）V 型雕刻加工它。尺寸和位置在“属性”中设置。
images-traced = 已描摹 { $file }
images-removed = 已移除图像 { $id }

# Window titles. $file: the picture's file name.
images-import-title = 导入图片：{ $file }
# "Trace" is a verb here: trace this picture again.
images-trace-title = 描摹 { $file }
# The window's button, a verb.
images-import = 导入

# Under the preview. $zoom: such as "400%".
images-zoom-note = 缩放 { $zoom } · 拖动平移 · 双击适配
images-scroll-to-zoom = 滚轮缩放
images-show-lines = 显示描摹出的线条
images-show-lines-hover = 图片描摹出的轮廓或中心线，以蓝色显示；取消勾选可只看图片

# The settings.
images-threshold = 阈值
images-threshold-hover = 灰度低于该值的像素视为黑色（0 黑，255 白）。“自动”选取最能分开深浅两部分的值。
# Checkbox: pick the threshold automatically.
images-threshold-auto = 自动
images-invert = 反色
images-invert-check = 加工浅色部分
images-blur = 模糊
images-blur-hover = 在阈值判定前平滑毛糙的边缘和噪点。
images-smallest-piece = 最小碎块
images-smallest-piece-hover = 小于此值的黑色或白色斑点将被丢弃。
images-smoothing = 平滑
images-smoothing-hover = 描摹边缘允许偏离图片边缘多远而仍被拉直。
# What tracing makes, a noun.
images-trace = 描摹
images-trace-hover = 沿黑色部分描出轮廓（用于 V 型雕刻）；或描出黑色笔画的中心线（手写、线稿，用于沿路径加工）。
images-trace-outlines = 轮廓（V 型雕刻）
images-trace-centre-lines = 中心线（沿路径）
images-trace-none = 不描摹（作为绘图的背景底图）
images-background-summary = 不描摹：作为绘图的背景底图，不产生图形。
images-background-next = 标定尺寸：点击图片上两个已知距离的点，然后输入实际距离。按 Esc 保持当前宽度。
images-arcs = 圆弧
images-arcs-hover = 除直线外同时拟合圆弧：程序更短，轮廓、挖槽和沿路径的运动更平滑。
images-arcs-check = 拟合圆弧

# What the preview traced.
images-tracing = 描摹中…
images-found-shapes = { $count } 个图形
# $threshold: the grey value the automatic threshold picked, 1 to 254.
images-found-shapes-auto = { $count } 个图形（已选阈值 { $threshold }）
images-found-centre-lines = { $count } 条中心线
images-found-centre-lines-auto = { $count } 条中心线（已选阈值 { $threshold }）
# The narrowest and widest strokes; $wide carries the unit.
images-stroke-widths = 笔画宽度 { $narrow } 至 { $wide }
images-dots-left-out = 已忽略 { $count } 个点
# Traced pieces where no arcs were fitted.
images-kept-as-lines = { $count } 段保持为直线
images-specks-dropped = 已丢弃 { $count } 个小斑点
images-black-at-border = 黑色触及图片边缘：若它是背景，请反色。
