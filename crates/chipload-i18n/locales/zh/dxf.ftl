# Messages of the DXF import (crates/chipload-dxf): issues found in a drawing, listed in
# the drawing's facts under the report. Names from the DXF (entity types such as LINE or
# INSERT, layers, handles, block names) are never translated. A length argument brings
# its own unit ("0.010 mm").

## Reading the DXF

# $units is "mm" or "inch".
dxf-units-chosen = DXF 未声明单位；按所选的 { $units } 读取
# $max is the largest height found.
dxf-nonzero-z = { $count } 个实体带有非零 Z 值（最大 |Z| 为 { $max }）；Z 值已被忽略
# An issue found when the DXF was read, as the project file keeps it: its words, in
# English.
dxf-stored-issue = { $text }
# An issue of one of several DXFs, after the DXF's name.
dxf-source-issue = { $source }：{ $issue }
# $most is the deepest blocks may be nested.
dxf-block-depth = 块嵌套深度超过 { $most }
# An entity that is skipped: its type, its handle, and why ($reason, one of the
# dxf-skip-… and dxf-spline-… texts).
dxf-entity-skipped = { $kind }（{ $handle }）：{ $reason }
dxf-skip-coordinate = 某个坐标不是数字，或超出 { $most }
dxf-skip-fit-points = 只有拟合点；请带控制点重新导出
dxf-skip-not-flat = 不平行于 XY 平面
# $block is the block's name, in quotes.
dxf-skip-no-block = 块 { $block } 不存在
# $radius is in the drawing's units, without one.
dxf-skip-radius = 半径 { $radius } 不是正数
dxf-spline-degree = 阶数至少为 1
dxf-spline-few-points = { $count } 个控制点对 { $degree } 阶样条太少
dxf-spline-knots = 节点数 { $knots }，而 { $count } 个控制点的 { $degree } 阶样条应为 { $expected } 个
dxf-spline-knots-order = 节点未按升序排列
dxf-spline-weights = 权重数与控制点数不一致

## Joining the drawing into contours

# $type is the DXF entity type, $handle its handle.
dxf-zero-length = 已移除图层 { $layer } 上的零长度 { $type }（{ $handle }）
dxf-duplicate = 已移除图层 { $layer } 上的重复 { $type }（{ $handle }）
dxf-branch-point = 一个点上有超过两条线段相交
# $layers is the contour's layer names; $start and $end its ends ("(10.000, 5.000) mm").
dxf-open-contour = { $layers } 上的轮廓 { $contour} 未闭合：两端为 { $start } 和 { $end }
# A closed contour that can't be machined; $reason is one of the dxf-ring-… texts.
dxf-invalid-contour = 轮廓 { $contour }：{ $reason }
dxf-ring-few-points = 少于 3 个不重复的点
dxf-ring-self-intersecting = 自相交
# $x and $y are a point's coordinates, without their unit.
dxf-ring-folds = 自身回折：其边缘在 ({ $x }, { $y }) 附近相互距离小于 { $within }
dxf-ring-no-area = 未包围任何面积

## Why a DXF can't be imported

# $path is the file; $reason the operating system's or the DXF reader's own words, or one
# of the texts below.
dxf-error-unreadable = 无法读取 { $path }：{ $reason }
dxf-error-parser-crashed = DXF 解析器处理此文件时崩溃
# $scale is a factor without a unit.
dxf-error-scale = 无法按比例 { $scale } 导入
# $INSUNITS is the name of the DXF header variable: keep it as written.
dxf-error-units-missing = DXF 未声明单位（$INSUNITS=0）；请明确指定 mm 或 inch
# $code is the number the DXF gives its units.
dxf-error-units-unsupported = DXF 的 $INSUNITS={ $code } 不受支持（只支持 mm、inch 或无单位）。请以 mm 或 inch 重新导出图纸。
# $dxf and $expected are "mm" or "inch".
dxf-error-units-mismatch = DXF 声明为 { $dxf }，但预期为 { $expected }。请修改图纸或明确选择单位；单位永远不会被猜测。
