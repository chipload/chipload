# Messages of the lettering (crates/chipload-text): why a text can't be turned into
# letters. Font names are never translated.

# $fonts is the built-in fonts' names, separated by commas.
text-error-unknown-font = 没有名为“{ $font }”的内置字体；可用字体：{ $fonts }
text-error-empty = 文字为空：请输入要加工的内容
text-error-too-long = 文字太长：{ $count } 个字符，最多 { $most } 个
# $zero is the length 0 with its unit; $got the height asked for, without its unit.
text-error-height = 高度必须大于 { $zero }，当前为 { $got }
# Spacings are factors, without a unit.
text-error-line-spacing = 行距必须大于 0，当前为 { $got }
text-error-spacing = 字距必须是数字，当前为 { $got }
text-error-bad-font = 字体“{ $font }”无法读取
text-error-no-letters = 无内容可加工：该字体没有此文字对应的字形
text-error-no-arabic = { $font } 没有阿拉伯文字形：请选择 Noto Naskh Arabic 或 Noto Kufi Arabic
