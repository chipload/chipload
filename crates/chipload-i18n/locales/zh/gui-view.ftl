# The canvas's legend: what each kind of line on the canvas means
# (crates/chipload-gui/src/view/).

# A closed contour that is not inside another one.
view-legend-outline = 外轮廓
# A closed contour inside another one.
view-legend-hole = 孔（内轮廓）
view-legend-open = 开放轮廓（不加工）
view-legend-selected = 已选中
# The contours the selected operation cuts.
view-legend-operation = 该工序的轮廓
# The material block the part is cut from.
view-legend-stock = 毛坯
# A part's instances, drawn faded where they are cut.
view-legend-instances = 实例
view-legend-mirrored = 镜像部件，按加工状态显示
view-legend-rim = 边框：外轮廓填充，平坦，斜坡顶面
view-legend-cutting = 切削移动
# A rapid move: the tool travels fast above the material.
view-legend-rapid = 快移，位于毛坯上方
view-legend-plunge = 刀具下刀处
# A small bridge left uncut that holds the part in the stock.
view-legend-tab = 夹持位
# Where a closed toolpath ring starts; the user can drag it.
view-legend-ring-start = 环形刀路起点（拖动可移动）
view-legend-corner = 拐角（点击可单独设置）
