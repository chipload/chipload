# Generating the toolpath and G-code, and the live preview
# (crates/chipload-gui/src/app/generation.rs).

generation-no-project = 请先导入 DXF/SVG 或打开一个项目。
generation-could-not-start = 无法开始生成：{ $error }
generation-cancelled = 已取消生成
# What went wrong when the planning stopped without an answer.
generation-worker-stopped = 计算进程停止，未返回结果

generation-check-failed = G 代码校验未通过。无法导出任何内容。
# Followed by the reason on the next line.
generation-failed = 生成失败：
generation-failed-unexpectedly = 生成意外失败：{ $error }
generation-please-report = 项目未被改动。请携带项目文件报告此问题。

# $post: the post-processor's name, e.g. GRBL.
generation-done = 已为 { $post } 生成 { $lines } 行。校验通过。
generation-done-files = 已为 { $post } 生成 { $files } 个文件（每个刀具组一个），共 { $lines } 行。校验通过。
# A warning from the G-code checker.
generation-check = 校验：{ $message }
# Where X, Y and Z zero are on the stock.
generation-work-zero = 工件零点：{ $zero }
# "All parts" is a switch on the bar above the canvas.
generation-one-part-shown = 当前显示：仅部件“{ $part }”单次放置，位于其绘制位置（选择装夹或项目可查看所有部件）。导出时会写入整个装夹。

generation-export-when-done = 刀路生成完成后立即导出
