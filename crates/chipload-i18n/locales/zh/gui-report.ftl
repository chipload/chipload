# The report panel under the canvas: what the last action had to say, and the drawing's
# facts (crates/chipload-gui/src/app/report.rs).

# The panel's name, a noun.
report-heading = 报告
# The Report's fold under the time estimate after a generate: its notes and the drawing's facts, how many.
report-details = 详情（{ $count }）
# The heading of the drawing's facts. An issue is something the import repaired or ignored.
report-drawing-title = 图纸：{ $contours } 个轮廓，{ $issues ->
        [0] 无问题
       *[other] { $issues } 个问题
    }
report-select-operation-hover = 选中工序 { $number }
# A line of a list in the report, indented under its heading: $line is a message from
# the project (a problem). Only the two spaces in front are this text's.
report-indented = {"  "}{ $line }
report-select-tool-hover = 打开刀具 T{ $tool }
report-update-tools-hover = 用你的刀具库数值更新这些刀具，作为一步撤销操作
report-place-dowels = 重新放置定位销孔
report-place-dowels-hover = 将两个定位销圆移到当前位置，避开两面的切削区域，作为一步撤销操作。正面已加工后不可再用：其销孔已钻削
# The estimate as a table in the report (docs/specs/look-and-feel.md §6): a part's row,
# and a file's when the job is written one file per tool.
report-part = 部件 { $number } · { $name }
report-file = 文件 { $number }
report-select-instance-hover = 选中实例 #{ $number }
report-show-issue-hover = 在画布上显示
