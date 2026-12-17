# Drawing, changing and deleting shapes (crates/chipload-gui/src/app/drawing.rs).
# Shapes are named S and their number: S3.

# The kind of a new shape when it isn't known; normally the kind is "rectangle", "circle", …
drawing-shape = 图形
# $kind: the kind of shape ("rectangle", "circle", …); $layer: the layer's name.
drawing-added = 已在图层 { $layer } 上添加 { $kind } S{ $id }
# The kind of shape just drawn, in "Added … S3 on layer …".
drawing-kind-circle = 圆
drawing-kind-rectangle = 矩形
drawing-kind-polyline = 折线
# Followed by the error on its own line.
drawing-add-failed = 无法添加图形：
# Shown under the shape form when its values can't be applied.
drawing-no-shape-selected = 未选中图形
drawing-no-project = 无项目

drawing-imported-not-deletable = 导入的图形不能在此删除；请修改原文件，然后使用“从 DXF/SVG 更新图纸”。
# $shapes: the deleted shapes, such as "S1, S4".
drawing-deleted-report = 已删除 { $count } 个图形：{ $shapes }。
drawing-deleted-status = 已删除 { $count } 个图形：{ $shapes }
drawing-imported-kept = 所选中包含的导入图形已保留（它们只能随原文件一起更新）。
drawing-kind-slot = 槽
drawing-kind-polygon = 多边形
drawing-kind-star = 星形
drawing-kind-spline = 样条曲线
drawing-kind-ellipse = 椭圆
