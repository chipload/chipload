# Messages of the app services (crates/chipload-pipeline): problems found with the
# post-processor a project uses, planning notes, the time estimate, chip loads and the
# drawing's facts. A length or feed argument brings its own unit ("12.5 mm",
# "1200 mm/min").

# $post is the post-processor's name, $units the G-code units the machine is set to, as
# written in the project file ("inch"). "units" is a key of the post's config file.
pipeline-post-units = 后处理器 { $post } 只输出 mm 的 G 代码（其配置的 units 中没有列出“{ $units }”）

## Planning notes

pipeline-drawing-outside-stock = 图纸超出毛坯范围
# $count is how many times the part is cut. $x0 and $y0 are numbers without their unit; $x1, $y1
# and $stock_y bring it; $stock_x is a number without it.
pipeline-copies-beyond-stock = { $count } 个实例切削范围 X{ $x0 } 至 { $x1 }、Y{ $y0 } 至 { $y1 }，超出毛坯（{ $stock_x } × { $stock_y }）；请检查毛坯或部件实例。
# As pipeline-copies-beyond-stock, for one part of several; $part is its name.
pipeline-part-copies-beyond-stock = 部件 { $part }：{ $count } 个实例切削范围 X{ $x0 } 至 { $x1 }、Y{ $y0 } 至 { $y1 }，超出毛坯（{ $stock_x } × { $stock_y }）；请检查毛坯或部件实例。
# $label is an operation's label, $layer a layer's name, $sources where the layer's shapes
# come from (DXF and picture names, joined with pipeline-and).
pipeline-layer-clash = { $label }：图层“{ $layer }”同时存在于 { $sources } 中；它会加工所有来源。请限定其中一个（在浏览器中该 DXF 下选择该图层）
# Names joined: "a.dxf and b.dxf".
pipeline-and = { $list } 和 { $last }
# Where shapes come from: a DXF's or picture's name, or one without a name.
pipeline-source-named = { $name }
pipeline-source-dxf = DXF { $id }
pipeline-source-image = 图像 { $id }
pipeline-source-drawn = 绘制图形

## The time estimate (after planning and generating)

# A duration: "45 s", "12 min 30 s", "1 h 05 min". $minutes after hours has two digits.
pipeline-duration-seconds = { $seconds } 秒
pipeline-duration-minutes = { $minutes } 分 { $seconds } 秒
pipeline-duration-hours = { $hours } 时 { $minutes } 分
# The durations are pipeline-duration-… texts; $changes is the number of tool changes.
pipeline-estimate = 预计时间：{ $total }（切削 { $cutting }，快移 { $rapids }，主轴 { $spindle }）{ $changes ->
    [0] {""}
   *[other] ，外加 { $changes } 次换刀
}
# The lines under it start with spaces, written {"  "}: keep them, they indent the line.
# $name is the part's name.
pipeline-estimate-part = {"  "}部件 { $number }（{ $name }）：{ $time }
pipeline-estimate-part-counted = {"  "}部件 { $number }（{ $name }）：{ $time }；{ $counts }
# $label is an operation's label.
pipeline-estimate-operation = {"  "}{ $label }：{ $time }
# An operation under its part: indented deeper.
pipeline-estimate-part-operation = {"    "}{ $label }：{ $time }
# One G-code file of a project written one file per tool.
pipeline-estimate-file = {"  "}文件 { $number }：{ $time }
# The lengths and lifts of an operation or the whole job (docs/specs/operation-statistics.md):
# $cutting, $plunging and $rapids are distances ("12.4 m"), $lifts how many times the tool
# goes up at rapid.
pipeline-counts = 切削 { $cutting }，下刀 { $plunging }，快移 { $rapids }，抬刀 { $lifts } 次
# $counts is a pipeline-counts text.
pipeline-estimate-counts = {"  "}合计：{ $counts }。
pipeline-estimate-operation-counted = {"  "}{ $label }：{ $time }；{ $counts }
pipeline-estimate-part-operation-counted = {"    "}{ $label }：{ $time }；{ $counts }
# $rate is a feed ("5000 mm/min").
pipeline-estimate-rapids-assumed = {"  "}按编程进给计算（快移按 { $rate } 估算：设置机床最大进给可获得更准确的估计）；加减速和拐角会使实际时间更长。
pipeline-estimate-rapids = {"  "}按编程进给计算（快移按机床最大进给 { $rate }）；加减速和拐角会使实际时间更长。

## Chip load

pipeline-chip-load-title = 每齿进给（按切削进给）：
# $label is an operation's label, $load a pipeline-chip-load… text.
pipeline-chip-load-line = {"  "}{ $label }：{ $load }
# $load brings its unit ("0.042 mm/tooth").
pipeline-chip-load = { $load }
pipeline-chip-load-no-flutes = 设置刀具刃数后才能显示每齿进给
pipeline-chip-load-no-rpm = 设置刀具主轴转速后才能显示每齿进给
pipeline-chip-load-no-tool = 无刀具
# The hover text next to an operation's chip load. Tool diameters $small_tool (a number)
# and $large_tool (with its unit); chip loads $wood_low, $aluminium_low and
# $aluminium_high (numbers) and $wood_high (with its unit).
pipeline-chip-load-hint = 每齿进给：每条切削刃切下的切屑厚度 = 进给 /（转速 × 刃数）。太薄刀具摩擦发热；太厚可能崩刃。取决于材料、刀具和机床；粗略参考，木材和塑料用 { $small_tool }–{ $large_tool } 刀具常取 { $wood_low }–{ $wood_high }，铝材取 { $aluminium_low }–{ $aluminium_high }。请核对刀具厂商数据。

## The drawing's facts (after importing)

# $units is "mm" or "inch", as the DXF gives them or the user chose them.
pipeline-report-units = 单位：{ $units }（来自{ $from ->
    [dxf] DXF
    [svg] SVG
   *[user] 用户选择
}）
# Numbers without their unit, except $height, which brings it.
pipeline-report-extents = 范围：X { $x0 } .. { $x1 }，Y { $y0 } .. { $y1 }（{ $width } × { $height }）
# $items lists DXF entity types with their counts ("LINE 4, ARC 2").
pipeline-report-imported = 导入：{ $items }
pipeline-report-flattened = 展平：{ $items }
pipeline-report-ignored = 忽略：{ $items }
pipeline-report-no-issues = 问题：无
pipeline-report-issues = 问题（{ $count } 个）：
# One issue of the import (a dxf-… text), indented.
pipeline-report-issue = {"  "}[{ $severity ->
    [warning] 警告
   *[error] 错误
}] { $issue }
pipeline-report-issue-on = { $issue }（轮廓 { $contour }）
pipeline-report-contours = 轮廓（{ $count } 条）：
# A row of the contour table, in a fixed-width font: $id, $state and $layers are padded
# with spaces to line up. The coordinates are numbers without their unit.
pipeline-report-contour = {"  "}#{ $id } { $state } 图层 { $layers } X { $x0 } .. { $x1 }  Y { $y0 } .. { $y1 }
# A contour's state in the table: keep it short.
pipeline-report-contour-state = { $state ->
    [open] 开放
    [invalid] 无效
    [hole] 孔
   *[outer] 外轮廓
}

## The G-code checker's findings (check-… texts), placed in the program

# A finding on a line of the program; $message is the finding.
pipeline-check-line = 第 { $line } 行：{ $message }
# A finding in one of several G-code files: $file is the file's number.
pipeline-check-file = 文件 { $file }：{ $message }
# A finding on a line of one of several G-code files.
pipeline-check-file-line = 文件 { $file }，第 { $line } 行：{ $message }

## Errors: a change or run the project refuses

# The independent checker refused the program; each finding follows on its own line.
pipeline-error-check-failed = G 代码校验未通过：
# One more finding (a pipeline-check-… text) on a line of its own, indented, after $list.
pipeline-error-check-finding =
    { $list }
    {"  "}{ $finding }
# Words of the command line or another library, kept as they are.
pipeline-text = { $text }

## Reports of changes to the drawing

# $x0 and $y0 are lengths without their unit, $x1 and $y1 with it; $width and $length the
# stock's size, the first without its unit.
pipeline-stock-fit = 图纸（X{ $x0 } 至 { $x1 }，Y{ $y0 } 至 { $y1 }）超出毛坯（{ $width } × { $length }）；请检查装夹的毛坯。

## Placing a DXF: moving, turning and scaling it

# $count is how many DXFs the project has, $dxfs their numbers and names ("1 part-a, 2 part-b").
pipeline-place-which-dxf = 项目有 { $count } 个 DXF（{ $dxfs }）：请指明要放置哪一个
pipeline-no-dxf = 没有 DXF { $id }
pipeline-place-nothing-imported = 项目中没有可移动的导入图纸
# What is placed, when the project has a single DXF (otherwise it is the DXF's name).
pipeline-place-the-drawing = 导入图纸
# $dx and $dy are numbers as typed, without a unit.
pipeline-place-cannot-move = 无法按 ({ $dx }, { $dy }) 移动图纸
pipeline-place-already-there = 图纸已在原处；未移动。
# $what is pipeline-place-the-drawing or a DXF's name; $degrees without its unit.
pipeline-place-turned = 已将 { $what } 旋转 { $degrees }°（{ $direction ->
    [ccw] 逆时针
   *[cw] 顺时针
}）
pipeline-place-reset = { $what } 已回到 DXF 中的原始位置
# $factor is a scale factor ("2", "0.5").
pipeline-place-scaled = { $what } 已缩放 ×{ $factor }
# $scaled is pipeline-place-scaled; $width is a length without its unit, $height with it.
pipeline-place-scaled-size = { $scaled }（现为 { $width } × { $height }）
# $dx is a length without its unit, $dy with it.
pipeline-place-moved = { $what } 已移动 X{ $dx } Y{ $dy }
# $done is one of the texts above; $placement a pipeline-placement text.
pipeline-place-done = { $done }；现在为 { $placement }。
pipeline-place-moved-starts = 随之移动了 { $count } 个起刀点。
pipeline-place-moved-corners = 随之移动了 { $count } 个单独设置的拐角。
pipeline-place-moved-tabs = 随之移动了 { $count } 个手工放置的连接桥。
pipeline-place-drawn-stay = 在 Chipload 中绘制的图形保持原位。
pipeline-place-other-dxfs-stay = 其他 DXF 保持原位。
pipeline-place-work-zero-stays = 工件零点保持在 X{ $x }，Y{ $y }；请确认它仍在需要的位置。
pipeline-place-margin = 边距必须不小于 0，当前为 { $got }
pipeline-place-stock-follows = 毛坯居中于图纸并随之联动，因此对齐图纸不会有效果：请先把毛坯位置设为“图纸原点”
pipeline-cut-outline = 加工轮廓：{ $width } × { $length }（X { $x0 } … { $x1 }，Y { $y0 } … { $y1 }，含刀具）：容纳本任务的最小毛坯。
# $got is a number as typed, in degrees, without a unit.
pipeline-place-rotation = 旋转必须是度数，当前为 { $got }
pipeline-place-scale = 缩放必须是大于 0 的数，当前为 { $got }
# Scale factors: the result, and the smallest and largest allowed.
pipeline-place-scale-range = 这将把图纸缩放为相对 DXF 的 ×{ $factor }；必须在 ×{ $min } 到 ×{ $max } 之间
# $what is "width" or "height"; $got a length without its unit.
pipeline-place-size = { $what ->
    [height] 高度
   *[width] 宽度
}必须大于 0，当前为 { $got }
pipeline-place-no-size = 导入图纸没有{ $what ->
    [height] 高度
   *[width] 宽度
}可缩放
# How a DXF is placed: "scaled ×2, turned 90°, moved X12.000 Y-3.500 from the DXF".
pipeline-placement-as-dxf = 与 DXF 相同
pipeline-placement-from-dxf = 相对 DXF：{ $parts }
pipeline-placement-and = { $list }，{ $last }
pipeline-placement-scaled = 缩放 ×{ $factor }
pipeline-placement-turned = 旋转 { $degrees }°
# $dx and $dy are lengths without their unit.
pipeline-placement-moved = 平移 X{ $dx } Y{ $dy }
# After scaling: $within and $off are lengths, $factor the scale factor.
pipeline-scale-curves = { $count } 个来自样条或椭圆的图形在原尺寸下按 { $within } 精度拟合；缩放 ×{ $factor } 后可能偏离曲线最多 { $off }。请从 DXF 更新以在新尺寸下重新拟合。
pipeline-scale-contours = 闭合轮廓从 { $was } 条变为 { $now } 条：按新尺寸在 { $within } 内连接了缺口。请检查导入报告和工序的选择。
# --units is an option of the command line.
pipeline-scale-units = 如果 DXF 的单位有误，请在更新时用（--units）设置，项目会记录下来。

## Adding, updating and removing a DXF

# $file is the DXF's file, $id its number, $name its name in the project.
pipeline-dxf-added = 已添加 { $file } 为 { $kind } { $id }“{ $name }”：{ $count } 个图形。
# $operations are operation numbers ("2, 5"); $name a DXF's name.
pipeline-dxf-pinned = { $count } 个工序（{ $operations }）继续只加工 { $name }：新 DXF 也带有它们的图层。
pipeline-dxf-removed = 已移除 { $kind } { $id }“{ $name }”及其 { $count } 个图形。
# $label is an operation's label; $shapes shape numbers ("S3, S4").
pipeline-dxf-shapes-gone = { $label }：图形 { $shapes } 已不存在；请重新选择其几何图形
pipeline-dxf-gone = { $label }：其 DXF 已移除；请重新选择其几何图形
pipeline-dxf-updated = 已从 { $file } 更新：{ $unchanged } 条未变，{ $changed } 条已改，{ $added } 条新增，{ $removed } 条移除。
# $placement is a pipeline-placement text.
pipeline-dxf-placed-as-before = 放置与之前相同：{ $placement }。
pipeline-dxf-geometry-changed = { $label }：几何已变化（图形 { $shapes }）；请检查其刀路
pipeline-dxf-layer-updated = { $label }：图层 { $layer } 现在使用更新后的图纸；请检查其刀路

## Pictures and texts

# $number is an operation's number.
pipeline-left-out-found = 工序 { $number }：其 { $count } 个被排除的图形已重新找到。
pipeline-left-out-lost = 工序 { $number }：{ $count } 个被排除的图形未重新找到：请重新选择要排除的图形。
pipeline-points-already = S{ $id } 已有可编辑顶点：选中它拖动顶点，或在其表单中编辑
pipeline-no-image = 没有图像 { $id }
# $error is the PNG writer's own words.
pipeline-image-png-failed = 写入图片：{ $error }
# drawing.images is a place in the project file; $error the decoder's own words.
pipeline-image-unreadable = drawing.images：图像 { $id } 的图片无法读取：{ $error }
# $file is the picture's file; $width a length without its unit, $height with it;
# $threshold a grey level (0–255); $picked "yes" when the threshold was picked from the
# picture; $lines "yes" for centre lines, "no" for outlines.
pipeline-image-traced = 已描摹 { $file }（{ $width } × { $height }，阈值 { $threshold }{ $picked ->
    [yes] ，自动选取
   *[no] {""}
}）：{ $lines ->
    [yes] { $count } 条中心线
   *[no] { $count } 个图形
}，图层 { $layer }。
pipeline-image-background = { $file }（{ $width } × { $height }）：不描摹，作为绘图背景
pipeline-image-nothing-black = 没有黑色内容：请调整阈值，若图片浅底深字请反色。
# $narrow is a length without its unit, $wide with it.
pipeline-image-strokes = 笔画宽度 { $narrow } 至 { $wide }：请用沿路径加工它们。
pipeline-image-closed-lines = { $count } 条闭合线：轮廓或挖槽可绕其加工，如同普通轮廓。
pipeline-image-dots = { $count } 个过小、无法生成中心线的点被忽略。
# $area is the smallest piece's area in mm², without its unit.
pipeline-image-specks = { $count } 个小于 { $area } mm² 的斑点被丢弃。
pipeline-image-black-at-border = 黑色触及图片边缘并沿边闭合；若它是背景，请反色。
pipeline-image-without-arcs = { $count } 个图形保持为直线：其圆弧与另一图形过于接近。
pipeline-image-unsimplified = { $count } 个图形保持描摹原样：平滑会使它们自交。
pipeline-no-text = 没有文字 { $id }
pipeline-no-group = 没有组合 { $id }
pipeline-group-imported = 图形 { $shape } 属于 DXF 或图片，其图形保持在一起：只有绘制的图形和文字可以组合
pipeline-group-no-name = 组合需要名称
pipeline-ungroup-cut-texts = 工序 { $op } 加工的组合“{ $name }”中含有文字：请重新选择该工序的图形，或先把文字移出组合
# $text is the text's first line in quotes; $error why (a toolpath-error text).
pipeline-text-join-failed = { $text }：无法合并字形的重叠轮廓：{ $error }
pipeline-text-arc-long = { $text } 的第 { $line } 行长于其圆周（圆周 { $round }）：请加大半径或缩小文字
pipeline-text-arc-centre = { $text } 的第 { $line } 行会到达其圆心：请加大半径
pipeline-text-along-long = { $text } 的第 { $line } 行长 { $length }，超过其沿行的图形（该处 { $shape }）：请缩小文字，或沿图形移动它
pipeline-text-along-offset = { $text } 的第 { $line } 行距其沿行图形 { $offset }，图形弯曲较紧处留不下排布线：请减小偏移或行距
pipeline-text-along-tight = { $text } 的第 { $line } 行绕过比字高更紧的弯（半径 { $radius }）：其字形会内收并可能在该处重叠。
pipeline-text-along-stays = { $text } 的字形保持在原位；它无法沿其图形排布：{ $why }
pipeline-text-along-let-go = { $text } 沿行的图形 { $shape } 已消失：文字改为在原处直线排布。
pipeline-shape-followed = 图形 { $id } 有文字沿其排布（{ $texts }）：加 --straighten-texts 把它们改为在原处直线排布，之后移除该参数
pipeline-text-font-missing = 字体“{ $font }”不在这台电脑上。{ $text } 保留其字形并按原样加工；要修改内容或字号，请选择其他字体。
pipeline-text-no-font = 这台电脑上没有字体“{ $font }”。内置：{ $fonts }；`chipload text fonts` 也会列出本机字体。
pipeline-text-moved = 已移动 { $text }：其 { $count } 个字形保持原样（其字体不在这台电脑上）
# $text is the text's first line in quotes; $height its height; $width the box's width
# without its unit, $tall its height with it.
pipeline-text-wrote = 已写入 { $text }，字体 { $font }，字高 { $height }（{ $width } × { $tall }）：{ $count } 个图形，图层 { $layer }。
# $missing are the characters the font has no letter for.
pipeline-text-missing = { $font } 没有字符“{ $missing }”的字形：已忽略。
pipeline-text-missing-arabic = { $font } 没有阿拉伯文字形：“{ $missing }”已忽略。请选择 Noto Naskh Arabic 或 Noto Kufi Arabic。
pipeline-text-dropped = { $count } 个过小、无法加工的轮廓被忽略。

## Errors: operations and tools

# `tool use` is a command of the command line: keep it as written.
pipeline-no-tool-use = 项目中没有刀具 { $tool }；请用 `tool use` 从库中复制一把
pipeline-no-tool = 项目中没有刀具 { $tool }
# $number is the operation's number as listed, $count how many the project has.
pipeline-no-operation = 没有工序 { $number }；项目共有 { $count } 个
pipeline-name-copy = { $name }（副本）
pipeline-op-move-same = 工序 { $number } 已在该位置
pipeline-op-board-surface = 整板表面铣属于其装夹，且始终排在首位
pipeline-tab-no-ring = 工序 { $number } 在 { $at } 一个刀具直径内没有轮廓；`chipload op tabs` 会列出其连接桥
pipeline-tab-none-there = 工序 { $number } 在 { $at } 一个刀具直径内没有连接桥；`chipload op tabs` 会列出其连接桥
pipeline-tab-no-tabs = 工序 { $number } 没有连接桥：只有带连接桥的轮廓工序才有
pipeline-corner-none-there = 工序 { $number } 在 { $at } 处没有拐角；`chipload op corners` 会列出其拐角
pipeline-corner-not-profile-or-pocket = 工序 { $number } 没有可设置的拐角：只有轮廓和挖槽有狗骨让位
pipeline-no-setup = 项目中没有装夹 { $id }
pipeline-setup-name-empty = 装夹需要名称
pipeline-last-setup = 项目至少需要一个装夹
pipeline-setup-not-a-back = 装夹 { $id } 不是另一个装夹的背面：请先给 --back-of
pipeline-back-text = { $label } 在背面雕刻文字 { $text }：它按正面（绘制处）阅读方向书写，因此在背面看是反的。要在背面正向阅读，请分解它（text explode）并镜像其图形（shape mirror）
pipeline-mirrored-text = 部件 { $part } 已镜像：其文字 { $text } 在板材上是反的，拼块翻面朝下后才是正向
pipeline-surface-over-pins = { $label } 在定位销上方铣背面，深 { $depth }：请把销钉至少敲到低于背面 { $depth }，否则刀具会撞上它们
pipeline-dowels-there = 正面已有销孔：工序 { $number }
pipeline-dowels-none = 正面没有可移除的销孔
pipeline-dowels-not-two = 销孔工序加工了 { $count } 个销孔圆，重新放置需要恰好两个：请移除后重新添加
pipeline-dowels-missing = { $back } 以定位销复位，而 { $front } 没有销孔：请添加销孔，或改用靠栅角复位
pipeline-dowels-no-shapes = 板材上没有图形，无法在其之外放置销孔
pipeline-dowels-tight = 翻转轴上切削区域与板材边缘之间只有 { $room }，而销孔需要 { $needed }：销孔仍会设在那里；若不合适，请移动销孔、加大板材或改小销钉
pipeline-dowels-broken = 销孔生成后又被切削到，销钉将固定不牢：请沿翻转轴把销孔移到切削区域之外
pipeline-name-dowels = 销孔
pipeline-setup-has-parts = 装夹 { $name } 有 { $count } 个部件；请先把它们移到其他装夹，或随装夹一起移除
pipeline-no-setup-cut = 没有开启且含可加工内容的装夹
pipeline-not-a-pocket = 工序 { $number } 不是挖槽；只有挖槽能做残料加工
# $reason is one of the pipeline-rest-… texts.
pipeline-operation-refused = 工序 { $number }：{ $reason }
pipeline-rest-dogbones = 它带有狗骨让位，而狗骨让位与残料加工目前不能同时使用；带让位角的拐角不需要残料
pipeline-rest-not-endmill = 刀具 { $tool } 不是立铣刀
pipeline-not-a-vcarve = 工序 { $number } 不是 V 型雕刻；只有 V 雕有槽底精修
pipeline-not-a-relief = 工序 { $number } 不是浮雕；只有浮雕有粗加工
pipeline-floor-not-endmill = 刀具 { $tool } 不是立铣刀；槽底精修用立铣刀
pipeline-rest-before-not-endmill = 其前面的刀具 { $tool } 不是立铣刀
pipeline-rest-not-smaller = 刀具 { $tool }（{ $diameter }）不小于其前面的刀具 { $before }（{ $before_diameter }）
# $dxfs lists the project's DXFs by number and name ("1 part-a, 2 part-b").
pipeline-update-which-dxf = 项目有 { $count } 个 DXF（{ $dxfs }）：请指明要更新哪一个
# `tool use` is a command of the command line: keep it as written.
pipeline-surface-no-endmill = 项目中没有立铣刀：表面铣需要一把（用 `tool use` 复制一把进来）
pipeline-setup-no-parts = 装夹中没有可放表面铣的部件：请先添加一个部件
# $type is the tool's type as written in the project file (drill, vbit).
pipeline-surface-not-endmill = 刀具 { $tool } 是{ $type }；表面铣需要立铣刀

## Errors: drawn shapes

pipeline-shape-not-drawable = 只能绘制圆、矩形和折线
# $kind is the shape's kind as written in the project file (circle, rectangle, polyline).
pipeline-shape-kind = 图形 { $id } 是{ $kind }；其类型不能更改
pipeline-no-shapes-given = 未指定图形
pipeline-shape-twice = 图形 { $id } 被指定了两次
pipeline-no-shape = 没有图形 { $id }
pipeline-shape-imported-copy = 图形 { $id } 来自 DXF 导入；只有绘制的图形可以复制或镜像
pipeline-shapes-no-extent = 图形没有任何范围
pipeline-shapes-no-item = 图形库中没有“{ $name }”
pipeline-shapes-file-empty = “{ $name }”没有任何图形
pipeline-shapes-nothing-to-save = 请选中要保存的图形或文字
pipeline-shapes-exists = 图形库中已有“{ $name }”
pipeline-shapes-flat = 图形没有可缩放的宽度或高度
pipeline-shapes-group-exists = 图形库中已有分组“{ $name }”
pipeline-shapes-no-group = 图形库中没有分组“{ $name }”
pipeline-shapes-group-not-empty = 分组“{ $name }”不是空的：请先移出或删除其中的内容
pipeline-shapes-file-error = { $path }：{ $error }
pipeline-shape-imported-transform = 图形 { $id } 不是绘制图形：只有绘制图形可以移动、旋转或缩放（请先分解其 DXF）
pipeline-reference-points = 两点太近，无法测量它们之间的长度
pipeline-reference-length = 新长度必须大于 0，当前为 { $got }
pipeline-stretch-size = 尺寸必须大于 0，当前为 { $got }
pipeline-stretch-flat = 图形在该方向上没有可拉伸的范围
pipeline-construction-imported = 图形 { $id } 不是绘制图形：只有绘制图形可作构造几何（请先分解其 DXF）
pipeline-construction-used = { $label } 指定了构造几何，而构造几何永不加工：改加工其他图形后才能运行。
pipeline-transform-not-numbers = 移动、旋转和中心必须是数字
pipeline-shapes-copy-imported = 只有绘制的图形可以复制，导入的不行
# "Update drawing from DXF" is the command in the app's File menu.
pipeline-shape-imported-change = 图形 { $id } 来自 DXF 导入，不能在此修改；请修改原文件，再用“从 DXF 更新图纸”

## Errors: parts and instances

pipeline-no-part = 项目中没有部件 { $id }
# $id is an instance's number in the part (2 on).
pipeline-no-instance = 部件“{ $part }”没有实例 { $id }
pipeline-part-name-empty = 部件名称不能为空
pipeline-part-name-taken = 另一个部件已命名为“{ $name }”
pipeline-last-part = 项目至少需要一个部件：这是最后一个
pipeline-part-has-operations = 部件 { $name } 有 { $count } 个工序：请先把它们移到其他部件，或随部件一起移除
pipeline-part-no-operation = 项目中没有工序 { $number }
pipeline-part-cuts-nothing = 该部件不加工任何内容
pipeline-copies-gap = 间隙必须不小于 0，当前为 { $got }

## Errors: the simulation

# $min is a length without its unit, $max and $got with it.
pipeline-simulate-cell-size = 单元尺寸必须在 { $min } 到 { $max } 之间，当前为 { $got }
# $cell is the size of one cell, a length.
pipeline-simulate-too-many-cells = { $cell } 的单元对这块毛坯会生成 { $cells } 个单元，超过 { $most }；请用更大的单元
pipeline-simulate-stock-too-large = 毛坯太大，无法按 { $cell } 单元仿真（超过 { $most } 个单元）
# $error is the PNG encoder's own words.
pipeline-simulate-png = PNG：{ $error }

## Post-processors

pipeline-post-no-settings = 没有设置文件夹，因此没有后处理器“{ $name }”
pipeline-post-no-folder = 没有后处理器“{ $name }”：它不是内置的，也没有 posts 文件夹
# Why a project's copy of a user post can't be compared with its file.
pipeline-post-no-posts-folder = 没有 posts 文件夹
# What a post-processor is, one line each (Settings, Library). $name, $extension,
# the paths and the units (mm, inch) and modes (files, program) are written as in its file.
pipeline-post-name = 名称：{ $name }
pipeline-post-controllers = 适用：{ $controllers }
pipeline-post-builtin = 内置
pipeline-post-yours = 自有
pipeline-post-settings = 设置：{ $path }
pipeline-post-template = 模板：{ $path }
pipeline-post-extension = 文件扩展名：{ $extension }
pipeline-post-decimals = 小数位：{ $mm }（mm），{ $inch }（inch）
pipeline-post-units-list = G 代码单位：{ $units }
pipeline-post-arcs = 圆弧：{ $arcs ->
    [arcs] G2/G3
   *[lines] 短直线段（G1）
}
pipeline-post-tool-changes = 多刀具：{ $modes }
# $seconds is a time in seconds, without its unit.
pipeline-post-dwell = 主轴延时：{ $seconds } 秒
pipeline-post-no-dwell = 主轴延时：无

## The tool library and machine profiles

# $error is why the library file couldn't be read (a job-library-error text).
pipeline-library-defaults = { $error }（使用内置默认值）
pipeline-library-no-profile = 没有名为“{ $name }”的机床档案
# What a new project started with. $how is "profile" (asked for) or "default".
pipeline-library-machine = 机床：{ $name }（{ $how ->
    [default] 默认档案
   *[profile] 档案
}）
pipeline-library-tool = 刀具 { $tool }：{ $name }（默认刀具）
pipeline-library-material = 材料：{ $name }（默认材料）
pipeline-library-thickness = 毛坯厚度：{ $thickness }（默认值）
pipeline-library-no-tool = 你的刀具库中没有名为“{ $name }”的刀具
# What a new project started with, as chosen in the new project dialog or on the command line.
pipeline-start-tool = 刀具 { $tool }：{ $name }
pipeline-start-no-tools = 无刀具：生成前请在“刀具”下添加一把
pipeline-start-material = 材料：{ $name }
pipeline-start-thickness = 毛坯厚度：{ $thickness }
pipeline-start-board-fit = 板材：围绕图纸适配，边距 { $margin }
pipeline-start-board-size = 板材：{ $x } × { $y }，居中于图纸
# $where is "top" or "bottom".
pipeline-start-z-zero = Z 零点：{ $where ->
    [bottom] 垫板（板材底面）
   *[top] 板材顶面
}
# $error is why the post can't be used (a post-error text).
pipeline-library-post-unusable = 后处理器“{ $name }”：{ $error }
pipeline-library-unknown-post = 机床“{ $name }”：本 Chipload 没有后处理器“{ $post }”；使用它的项目在其存在之前无法生成 G 代码
pipeline-material-chosen = 材料：{ $name }
pipeline-material-none = 不再选择材料 { $name }；进给保持不变
pipeline-material-op-set = 工序 { $op }（{ $name }）：进给来自 { $material }
# Choosing a project material set a tool's spindle speed from its row (docs/specs/cutting-data.md §6); $rpm is a number.
pipeline-material-tool-speed = 刀具 { $tool } 以 { $rpm } rpm 运行，按 { $material } 的参数
pipeline-material-op-kept = 工序 { $op }（{ $name }）：刀具 { $tool } 没有 { $material } 的参数；其进给保持不变
pipeline-material-tool-not-in-library = 刀具 { $tool } 不在你的刀具库中：请先保存到库（tool save），然后其参数才能存入材料

## Recovery copies

# $reason is the operating system's words, or the text below.
pipeline-recovery-io = 无法写入恢复副本 { $path }：{ $reason }
pipeline-recovery-locked = 已被锁定

## Dragging a picture's or text's box

pipeline-box-turn-centre = 旋转手柄位于中心
pipeline-box-no-size = 包围框没有尺寸
# $min is the smallest size, a length.
pipeline-box-too-small = 不能小于 { $min }
pipeline-box-no-corner = 包围框没有 { $corner } 角点

## G-code files

# One of several G-code files: $name is its file name, $operations the numbers of the
# operations it cuts ("1, 3").
pipeline-gcode-file = { $name }（刀具 { $tool }，工序 { $operations }）

## Explode a DXF, join close ends (docs/specs/explode-and-join.md)

pipeline-dxf-exploded = 已把 { $kind } { $id }“{ $name }”分解为 { $count } 个绘制图形。项目不再关联该 { $kind } 文件。
# $shapes shape numbers ("S3, S4"); $tolerance a length.
pipeline-explode-split = 图形 { $shapes }（共 { $count } 个）由互不相连的片段组成：每个片段现在是一个独立图形。
pipeline-explode-circle-start = 圆 { $shapes }（共 { $count } 个）现在从其右侧点起、按逆时针起始（与绘制圆一致）：其切削可能在圆上其他位置起刀。
pipeline-explode-dropped = 图形 { $shapes }（共 { $count } 个）只含短于 { $tolerance } 的线段，已被丢弃。
pipeline-explode-twins = 图形 { $shapes }（共 { $count } 个）在其图层上与其他图形完全重叠地重复绘制，已被丢弃。
# $label is an operation's label.
pipeline-explode-selects = { $label } 现在选择图形 { $shapes }。
pipeline-explode-no-dxf = 项目中没有可分解的 DXF
pipeline-explode-which-dxf = 项目有 { $count } 个 DXF（{ $dxfs }）：请指明要分解哪一个
pipeline-image-exploded = 已把图片 { $id }“{ $name }”分解为 { $count } 个绘制图形。图片已从项目中移除：无法再次描摹。
pipeline-text-exploded = 已把文字 { $id } { $name } 分解为 { $count } 个绘制图形。其内容将无法再编辑。
pipeline-explode-no-image = 项目中没有可分解的图片
pipeline-explode-background = 图片 { $id } 是背景，未描摹：没有可分解的图形
pipeline-explode-which-image = 项目有 { $count } 张图片（{ $images }）：请指明要分解哪一张
pipeline-explode-no-text = 项目中没有可分解的文字
pipeline-explode-which-text = 项目有 { $count } 段文字（{ $texts }）：请指明要分解哪一段
pipeline-join-gap-range = 间隙必须在 { $least } 到 { $most } 之间，当前为 { $got }。
pipeline-join-imported = 图形 S{ $id } 来自 DXF：请先分解该 DXF。
pipeline-join-none = 没有连接任何端点（间隙 { $gap }）。
pipeline-joined = 已把 { $pieces } 个图形连接为 { $count } 个，其中 { $closed } 个闭合；最大闭合间隙 { $widest }。
pipeline-joined-touching = 已把 { $pieces } 个图形连接为 { $count } 个，其中 { $closed } 个闭合；其端点正好相接。
pipeline-join-open = { $count } 个端点保持开放。
# $at a point, $nearest a length.
pipeline-join-open-end = { $at } 处的端点：最近的另一端点相距 { $nearest }。
pipeline-join-open-alone = { $at } 处的端点：其图层上没有其他端点。
pipeline-join-branch = 三个及以上的端点在 { $at } 相交：该处不连接。
pipeline-join-converted = { $count } 条样条曲线 { $ids } 以其加工所用的直线和圆弧并入。
pipeline-join-curve-moved = 连接处附近曲线最多移动了 { $moved }：经过相同点的单条样条曲线在原交汇处是平滑的。Ctrl+Z 可撤销。
pipeline-edit-imported = S{ $id } 来自 DXF、图片或文字：请分解 DXF，或重新绘制该图形以修改它
pipeline-offset-distance = 偏移距离必须大于 0，当前为 { $got }
pipeline-offset-vanishes = S{ $id } 向内偏移 { $distance } 后没有剩余
pipeline-offset-side = S{ $id } 是{ $closed ->
    [closed] 闭合图形：请向外或向内偏移
   *[open] 开放图形：请向左或向右偏移
}
pipeline-offset-failed = S{ $id } 无法偏移：{ $why }
pipeline-new-shapes-cut = { $count ->
    [one] 新图形
   *[other] { $count } 个新图形
}位于图层 { $layer } 上，{ $ops ->
    [one] 工序 { $operations } 会加工它
   *[other] 工序 { $operations } 会加工它们
}。
pipeline-corner-none = S{ $id } 没有可倒圆或切角的拐角
pipeline-corner-not = S{ $id } 的拐角 { $corner } 不是两条直边的夹角
pipeline-corner-straight = S{ $id } 在 { $corner } 处直行：那里没有拐角
pipeline-corner-too-large = 该值对 S{ $id } 的边太大：最大 { $most }
pipeline-cove-too-large = 该内弧对 S{ $id } 的边来说太大：最深 { $most }
pipeline-cove-beside-arc = S{ $id } 的拐角 { $corner } 紧邻圆弧：内弧需要两条直边
pipeline-corner-size = 半径或距离必须大于 0
pipeline-between-same = 请选择两个不同的图形进行连接
pipeline-between-kind = S{ $id } 不是开放的绘制折线、直线或圆弧：只有这些图形才能用圆角或倒角连接到另一图形
pipeline-between-cove = 内弧（负半径）只能做在单个图形的拐角上：两个图形之间请给 0 或更大的半径
pipeline-between-none = 在保留部分上，{ $radius } 的圆角放不进 S{ $a } 和 S{ $b } 之间
pipeline-between-too-large = 在保留部分上，{ $radius } 的圆角放不进 S{ $a } 和 S{ $b } 之间：最大 { $most }
pipeline-between-chamfer-large = { $distance } 的倒角需要的 S{ $a } 或 S{ $b } 部分超出保留部分
pipeline-between-parallel = S{ $a } 和 S{ $b } 在所选处平行：它们之间没有夹角
pipeline-between-middle = 圆角需要 S{ $id } 的中间边更长；只有端边可延伸
pipeline-between-turn = S{ $id } 的圆弧需要增长整整一圈
pipeline-between-chamfer-arc = 图形之间的倒角连接两条直线，而 S{ $id } 上所选的是圆弧
pipeline-between-keep = 请给两次 --keep：分别靠近每个图形上要保留的部分
pipeline-trim-nothing-crosses = 该处没有图形与 S{ $id } 相交（闭合图形需要两处相交）：请改用删除
pipeline-trim-everything = 在该处修剪 S{ $id } 会使其什么都不剩：请改用删除
pipeline-extend-not-straight = 只有 S{ $id } 的直线端点可以延伸
pipeline-extend-nothing-ahead = S{ $id } 该端点前方没有图形
pipeline-extend-closed = S{ $id } 是闭合图形：没有可延伸的端点
pipeline-break-at-end = 该处是 S{ $id } 的端点：没有可打断的内容
pipeline-segment-not-polyline = S{ $id } 不是折线：请先转换（右键，转换为折线）
pipeline-segment-none = S{ $id } 没有第 { $segment } 段（共 { $count } 段）
pipeline-segment-only = S{ $id } 只有一段：请改为删除整个图形
pipeline-segment-new-piece = S{ $new } 是 S{ $id } 分出的新的一条：请把它加入引用 S{ $id } 的操作，使其也被切削
pipeline-combine-two = 组合至少需要两个图形
pipeline-combine-open = S{ $id } 是开放图形：只有闭合图形可以组合
pipeline-combine-empty = { $op ->
    [subtract] S{ $id } 没有剩余：其他图形覆盖了它的全部
   *[other] 图形之间没有公共部分：什么都不剩
}
pipeline-combine-failed = 图形无法组合：{ $why }
pipeline-array-count = 阵列含原件在内须有 2 到 { $most } 个图形，当前为 { $got }
pipeline-array-spacing = 副本会互相重叠：当列数或行数大于 1 时，请给出非 0 的间距
pipeline-array-angle = 角度必须大于 0 且不超过 360 度，当前为 { $got }
pipeline-align-two = 对齐至少需要两个图形，或对齐到毛坯
pipeline-distribute-three = 均布至少需要三个图形
pipeline-shape-gone = S{ $id } 已消失：{ $ops ->
    [one] 工序 { $operations } 使用了它；请重新选择其几何图形
   *[other] 工序 { $operations } 使用了它；请重新选择它们的几何图形
}。

## DXF export (docs/specs/dxf-export.md)

pipeline-export-nothing = 没有可导出的内容：那里没有显示任何图形
pipeline-export-no-layer = 图纸没有图层 { $layer }
# $why is in English.
pipeline-export-unverified = DXF 未写入：S{ $id } 回读结果不一致（{ $why }）
pipeline-export-summary = { $count } 个实体，{ $layers } 个图层，单位 { $units ->
    [inch] inch
   *[mm] mm
}。
pipeline-export-renamed = 图层 { $from } 在 DXF 中为 { $to }：DXF 图层名不能包含其中某些字符。

# Frames (docs/specs/shape-library.md §3)
pipeline-frame-borders = 边框线最多 { $most } 条，当前为 { $got }
pipeline-frame-gap = 边框线间距必须大于 0，当前为 { $got }
pipeline-frame-margin = 边距必须不小于 0，当前为 { $got }
pipeline-frame-nothing = 没有可加边框的内容：那些图形都不在图纸中
pipeline-frame-size = 边框的宽和高都必须大于 0
pipeline-frame-r = 此边框的角部尺寸最大 { $largest }
pipeline-frame-no-fit = 这种边框放不进那些图形外围
pipeline-frame-borders-fit = { $count } 条间距 { $gap } 的边框线放不进此边框
pipeline-frame-border-width = 边框凹槽宽度必须不小于 0，当前为 { $got }
pipeline-frame-double-width = 双线边框需要凹槽宽度：其两条线相距两倍该值
pipeline-frame-border-corners = 只有矩形边框的边框线才能单独设置角部
# Frames that follow what they go round (docs/specs/sign-maker.md §4). $id is the frame's
# outline shape; "let go" means it stays as it is and follows nothing from then on.
pipeline-frame-edited = 边框 S{ $id } 被手工修改，不再跟随其环绕对象。
pipeline-frame-lost = 边框 S{ $id } 失去了其图形 S{ $shape }，不再跟随其环绕对象。
pipeline-frame-follows-nothing = 边框 S{ $id } 原来环绕的对象已消失；它保持原位，不再跟随任何内容。
pipeline-frame-follows-not = 边框 S{ $id } 无法围绕其环绕对象重绘（{ $why }）；它保持原样，不再跟随任何内容。
pipeline-frame-not-live = 图形 { $id } 不属于跟随环绕对象的边框
pipeline-frame-size-follows = 边框 S{ $id } 的尺寸取自其环绕对象：请改为修改其边距
pipeline-library-converted = 你的库已更新：材料的参数现已存入刀具的切削数据（旧文件保留为 .bak）。

# Names of new operations, numbered per kind; the user can rename them. A profile cuts
# along a contour, a pocket clears the area inside it, a V-carve cuts with a V-shaped bit,
# a follow path runs the tool along the line itself, holes are drilled or bored, a
# surface faces the whole stock flat (crates/chipload-pipeline/src/new_ops.rs).
pipeline-name-profile = 轮廓 { $number }
pipeline-name-pocket = 挖槽 { $number }
pipeline-name-vcarve = V 型雕刻 { $number }
pipeline-name-path = 沿路径 { $number }
pipeline-name-chamfer = 倒角 { $number }
pipeline-name-flute = 凹槽 { $number }
pipeline-name-pattern = 填充 { $number }
pipeline-name-prism = 棱字 { $number }
pipeline-name-moulding = 线脚 { $number }
pipeline-name-holes = 钻孔 { $number }
pipeline-name-surface = 表面铣 { $number }
pipeline-name-relief = 浮雕 { $number }
pipeline-name-inlay-pocket = 镶嵌挖槽
pipeline-name-inlay-plug = 镶嵌镶件
# New sign… (docs/specs/sign-maker.md §3): the operations' names, and why a sign can't be made.
pipeline-name-sign-letters = 字形
pipeline-name-sign-carving = 雕刻
pipeline-name-sign-background = 背景
pipeline-name-sign-borders = 边框
pipeline-name-sign-edge = 边缘倒角
pipeline-name-sign-cut-out = 切除
pipeline-name-sign = 标牌
pipeline-sign-raised-imported = 围绕图片或 DXF 图形的阳刻标牌尚不能生成：其背景挖槽需要它们在标牌组合中，而组合只接受绘制图形和文字
pipeline-sign-round-oval = 环排文字配圆形边框，需用新文字：请选择椭圆边框
pipeline-sign-size = 标牌尺寸必须双向大于 0，当前为 { $width } × { $height }
pipeline-sign-size-small = 文字放不进 { $width } × { $height } 的标牌，连 1 mm 字高都放不下：请加大尺寸，或去掉边框线或边距
pipeline-sign-round-size = 环排文字需要圆形边框：请让宽高相等
pipeline-sign-single-line-style = 单线字体沿笔画雕刻：请选阴刻样式，或为阳刻/镶嵌标牌选择轮廓字体
pipeline-sign-engrave-depth = 雕刻深度必须大于 0，当前为 { $got }
pipeline-sign-list-empty = 名单中没有标牌：每行一个标牌
pipeline-sign-list-long = 名单有 { $count } 块标牌；一次最多 { $most } 块
pipeline-sign-list-gap = 标牌间距必须不小于 0，当前为 { $got }
pipeline-sign-list-inlay = 批量标牌只支持阴刻或阳刻；镶嵌标牌逐个生成，每个镶件用一块独立板材
pipeline-sign-list-board = { $count } 块标牌需要 { $width } × { $height } 的板材：请围绕标牌适配板材，或加大板材
pipeline-sign-list-layer-letters = { $name } 字形
pipeline-sign-list-layer-borders = { $name } 边框
pipeline-sign-list-layer-outline = { $name } 轮廓
pipeline-sign-words = 标牌需要文字内容
pipeline-sign-vbit = 刀具 { $tool } 不是带角度的 V 刀：标牌的字形和凹槽用 V 刀加工
pipeline-sign-end-mill = 刀具 { $tool } 不是立铣刀：标牌切除用立铣刀
pipeline-sign-border-width = 标牌的边框需要凹槽宽度且大于 0，当前为 { $got }
pipeline-sign-raised-border = 阳刻标牌需要边框：背景在最内边框之内铣低
pipeline-sign-relief = 背景深度必须大于 0，当前为 { $got }
pipeline-sign-edge = 边缘倒角宽度必须大于 0，当前为 { $got }
pipeline-sign-board = 板材厚度必须大于 0，边距不小于 0
pipeline-sign-groove-wide = 宽 { $width } 的凹槽超出 V 刀 { $tool } 的加工能力
pipeline-sign-edge-wide = 宽 { $width } 的倒角超出 V 刀 { $tool } 的加工能力：最大 { $widest }
pipeline-setup-inlay-plug = 镶嵌镶件板材
pipeline-inlay-vbit = 镶嵌是 V 雕：刀具 { $tool } 必须是带角度的 V 刀
# A selection of outlines with their holes gets two profiles: the holes cut inside, then
# the outlines outside. $name is the numbered name above.
pipeline-name-holes-of = { $name }（孔）
pipeline-name-outline-of = { $name }（外轮廓）
# The two profiles name their shapes rather than following a layer or a whole drawing.
pipeline-new-by-shapes = { $holes } 和 { $outline } 逐个指定其图形：之后加入图纸的图形不会被它们加工
# A style names a library tool the library no longer has (an import from another computer).
pipeline-style-tool-missing = 样式“{ $style }”用“{ $tool }”加工，而它不在你的库中：请为该样式选择其他刀具
pipeline-style-tool-unknown = 该样式指定的刀具 { $tool } 既不在你的库中，也不在其自身刀具中

## 3D models (docs/specs/stl-relief.md)
pipeline-no-model = 项目中没有模型 { $id }
pipeline-model-unreadable = 模型无法读取
# $error is the base64 decoder's own words.
pipeline-model-unreadable-data = 模型 { $id } 的文件无法从项目中读取：{ $error }
pipeline-model-no-width = 模型 { $id } 在此朝上轴下没有宽度：请选择其他朝上轴
pipeline-model-nothing-kept = 模型 { $id } 在其切削基准面之上没有保留任何部分：请增大保留量
pipeline-model-no-outline = 模型的轮廓无法绘制
# $units is mm or inch: the unit the file was read in. $x, $y, $z are its size.
pipeline-model-read-binary = 模型 { $id }：{ $count } 个三角面（二进制 STL），{ $x } × { $y } × { $z }，按 { $units } 读取
pipeline-model-read-picture = 模型 { $id }：{ $width } × { $height } 像素的图片，按深度图读取（白色为高处）
pipeline-model-read-inflated = 模型 { $id }：{ $width } × { $height } 像素的图片，其图形已膨胀
pipeline-model-not-picture = 深度图设置用于图片，而此文件是 STL
pipeline-model-read-text = 模型 { $id }：{ $count } 个三角面（文本 STL），{ $x } × { $y } × { $z }，按 { $units } 读取
pipeline-model-dropped = { $count } 个无面积的三角面被忽略
pipeline-model-open = 表面有 { $count } 条开放边：刀具会从任何缺口落至浮雕槽底
# $bytes is the file's size.
pipeline-model-large = 模型为 { $bytes } 字节，且保存在项目中：项目文件也会变大
# $x, $y are its width and height on the board, $z the relief's depth.
pipeline-model-placed = 模型 { $id } 已放到板材上：{ $x } × { $y }，深 { $z }；其轮廓{ $outlines ->
    [one] 为 1 个图形
   *[other] 为 { $outlines } 个图形
}

# Relief… (docs/specs/relief-wizard.md §6)
pipeline-relief-ball = 刀具 { $tool } 不是球头刀或带圆角半径的立铣刀：浮雕精修需要其中之一
pipeline-relief-needs-end-mill = 背景框或切除需要立铣刀：请指定一把，或用粗加工立铣刀
pipeline-relief-end-mill = 刀具 { $tool } 不是立铣刀：背景框或切除用它加工
pipeline-relief-margin = 背景框的边距必须大于 0，其圆角半径不小于 0，当前为 { $margin }
pipeline-relief-sink = 浮雕起始深度（低于板材表面）必须不小于 0，当前为 { $got }
pipeline-relief-nothing = 没有可生成浮雕的内容
# Layer rules (docs/specs/fewer-clicks.md §4).
pipeline-rule-added = 样式“{ $style }”用于图层 { $layer }：{ $operations }
pipeline-rule-skipped = 图层 { $layer } 对样式“{ $style }”跳过：已有工序加工它
pipeline-rule-failed = 样式“{ $style }”未能用于图层 { $layer }：{ $reason }
pipeline-rule-unmatched = 没有图层规则匹配图层 { $layers }
pipeline-rule-none = 没有样式设置图层规则：请先给某个样式设置图层模式
pipeline-pieces-zero-off = 拼块 { $piece }：工件零点不在其板材上，其零点取板材左下角
pipeline-pieces-empty = 拼块 { $piece } 没有可加工的内容
pipeline-pieces-no-such = 没有拼块 { $piece }
pipeline-pieces-split = { $label } 在拼块 { $piece } 的一条接缝处被分割：刀具会在该切缝处垂直下刀
pipeline-pieces-board-larger = 拼块 { $piece } 需要 { $x } × { $y } 的板材，大于现有的 { $board_x } × { $board_y }
pipeline-pieces-none = 此装夹不是拼块加工
pipeline-nest-pieces = 拼块装夹不能排样：其拼块不接受实例
pipeline-nest-two-sided = 双面装夹尚不能排样：背面的部件由正面放置，排样会被落下
pipeline-nest-no-parts = 装夹没有开启的部件可排样
pipeline-nest-needs-board = 板材跟随图纸；排样需要固定尺寸的板材：请给出尺寸（--board 1220x610）
pipeline-nest-no-room = 板材上没有排样空间：边距 { $margin } 后什么都不剩
pipeline-nest-count = { $part } 至少加工一次：请改为停用部件
pipeline-nest-not-verified = 排样未通过校验（排样本身的缺陷），未做任何更改：{ $reason }
pipeline-nest-surface-travel = 板面加工沿 { $axis } 达到 { $reach }，超出机床行程 { $travel }：请缩小板材，或停用表面铣
pipeline-nest-board-fails = 放置任何部件之前板材未通过校验，因此没有排样：{ $reason }
pipeline-nest-done = { $count } 个中已放置 { $placed }，占用板材 { $width } × { $height } / { $board_width } × { $board_height }（{ $share } %）
pipeline-nest-no-better = 未找到更好的排样；板材保持原状。
pipeline-nest-unplaced = { $part } 实例 { $instance } 大于空板材：已停用
pipeline-nest-all-summary = 所有装夹重新排样完成：已放置 { $placed }，用板：{ $boards }
pipeline-nest-all-unchanged = 所有装夹重新排样完成：未找到更好的排样；板材保持原状。
pipeline-nest-all-board = { $board }：已放置 { $count } 个
pipeline-nest-all-board-made = { $board }，新板材：已放置 { $count } 个
pipeline-nest-all-empty = { $board } 现在为空：其上没有要加工的内容
pipeline-nest-all-none = 没有可排样的装夹：每个都是背面、有背面、拼块加工或跟随图纸
pipeline-nest-overflow = { $board } 上还有 { $count } 个
pipeline-nest-overflow-made = { $board }（与第一块相同的新板材）上还有 { $count } 个
pipeline-nest-board-fixed = 板材原跟随图纸；现在为 { $width } × { $height }，角点在图纸原点
pipeline-nest-travel = 板材沿 { $axis } 为 { $board }，机床行程 { $travel }：只使用该范围内部分

# A part's stock picks its board (docs/specs/parts-and-setups.md §4).
pipeline-stock-thickness = { $thickness }
pipeline-stock-material = { $material }
pipeline-stock-both = { $thickness } { $material }
pipeline-stock-any = 任意毛坯
pipeline-part-stock-moved = { $part } 从 { $stock } 切出：{ $board }
pipeline-part-stock-made = 已为 { $part } 新建 { $board }（{ $stock }）
pipeline-part-stock-nowhere = 部件 { $id } 没有符合其毛坯的装夹可去：它无要求，或已在匹配的装夹上
pipeline-part-wrong-stock = { $part } 应从 { $wants } 切出，而这块板材是 { $board }
pipeline-mirror-line = 镜像线需要两个不同的点
pipeline-mirror-joined = { $count } 个半边已与其镜像合并为闭合图形
pipeline-layer-empty = 图层需要名称

# Splines' end directions (docs/specs/spline-polyline-join-tangents.md §4)
pipeline-along-not-open-spline = S{ $id } 不是开放样条曲线：只有开放样条曲线的端点才能设定方向
pipeline-along-nothing = S{ $id } 的{ $end ->
    [start] 首
   *[end] 末
}点处没有可沿循的图形：必须有直线、圆弧、折线或样条曲线恰好在该处结束
pipeline-along-several = 有 { $count } 个图形在 S{ $id } 的{ $end ->
    [start] 首
   *[end] 末
}点处结束：沿循哪一个只能靠猜；请改为输入角度
