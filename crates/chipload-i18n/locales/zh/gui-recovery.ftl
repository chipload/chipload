# Recovery copies of unsaved work, and the window that offers them at start
# (crates/chipload-gui/src/app/recovery.rs).

recovery-copies-off = 恢复副本功能已关闭：{ $error }
# Followed by the reason on the next line.
recovery-cannot-open = 无法打开恢复副本：
recovery-recovered = 已恢复未保存的工作：{ $title }。请保存以保留它。

recovery-title = 恢复未保存的工作
recovery-intro = Chipload 在未保存以下更改的情况下关闭了：
# A copy of a project that was never saved to a file.
recovery-untitled = 未命名（从未保存）

# When the unsaved changes in a copy were made.
recovery-changes-unknown = 更改时间未知
recovery-changes-moments = 不到 1 分钟前的更改
recovery-changes-minutes = { $count } 分钟前的更改
recovery-changes-hours = { $count } 小时前的更改
recovery-changes-days = { $count } 天前的更改

recovery-saved-since = 本副本生成后，项目文件已被保存过。
recovery-cannot-be-opened = 无法打开：{ $problem }

# A button: open the copy.
recovery-open = 打开
recovery-open-hover = 作为未保存项目打开；保存后才会保留
recovery-open-dirty = 请先保存或关闭当前项目
recovery-open-unreadable = 此副本无法读取
# A button: decide about the copy another time.
recovery-later = 稍后
recovery-later-hover = 保留它，下次再询问
