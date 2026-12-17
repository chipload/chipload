# Messages of the post-processors (crates/chipload-post): a config or template that can't
# be read, or a program it can't write. Names of posts, templates and the config's keys
# (schema_version, decimals, units, …) are written as in the config file and never
# translated; $name, $post and $template come in quotes. $error is the words of the
# library that failed (the TOML reader, the template engine, the file system).

## Reading a config

post-error-version = 后处理器配置的 schema_version { $found } 不受支持（本应用最高支持 { $current }）。请更新应用或检查文件。
post-error-cannot-read = 无法读取后处理器配置：{ $error }
post-error-cannot-read-file = 无法读取后处理器配置 { $path }：{ $error }
# $path is a config or template file.
post-error-cannot-read-path = 无法读取 { $path }：{ $error }
# $error is the TOML reader's words, or the problems below, joined by semicolons.
post-error-invalid = 后处理器配置无效：{ $error }
post-error-template-name = template 必须是纯文件名，当前为 { $got }
post-error-decimals = decimals 最多为 6，当前为 { $got }
post-error-inch-decimals = inch_decimals 最多为 6，当前为 { $got }
post-error-units-empty = units 必须至少列出 mm 和 inch 之一
# $got is a time in seconds, without its unit.
post-error-dwell = spindle_dwell_s 必须至少为 0，当前为 { $got }
post-error-template-unreadable = 模板 { $template } 无法读取：{ $error }
post-error-name = 后处理器名称 { $name } 无效
post-error-builtin-name = { $name } 是内置后处理器的名称；请重命名你的文件
post-error-unknown = 未知后处理器 { $name }
post-error-unknown-template = 未知模板 { $template }
post-error-syntax = 模板语法设置有误：{ $error }

## Writing a program

# $units is "mm" or "inch", $listed the same in quotes, as the config would list it.
# "{{ units_word }}" and G21 are written in the template that way.
post-error-units = 后处理器 { $post } 无法输出 { $units } 的 G 代码：其配置的 units 中未列出 { $listed }（其模板须写 { "{{ units_word }}" } 而不是 G21）
post-error-tool-changes = 后处理器 { $post } 无法在单个文件中写换刀；请改为每把刀具一个文件（tool changes: files）
post-error-arc-centre = 圆弧移动缺少圆心
post-error-arc-from = 圆弧起点位置未知
post-error-arc-to = 圆弧终点位置未知
post-error-feed-rate = 进给移动缺少进给速率
post-error-no-groups = 没有可渲染的刀具组
post-error-template-failed = 模板 { $template } 执行失败：{ $error }
