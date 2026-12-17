# Messages of the picture tracer (crates/chipload-image): why a picture can't be read or
# traced. A length argument brings its own unit ("1 mm").

## The picture

# $bytes is the file's size in bytes.
image-error-too-large = 图片为 { $bytes } 字节；最多支持 20 MB：请先缩小图片
image-error-too-many-pixels = 图片为 { $width } × { $height } 像素；最多支持 2000 万像素：请先缩小图片
image-error-format = 不是 PNG、JPEG 或 BMP 图片
image-error-heic = 这是 HEIC 照片，Chipload 无法读取：请先把深度图（或照片）存为 PNG；如果是实物，用 3D 扫描应用的 STL 效果更好
image-error-depth-setting = { $field } 必须在 { $low } 到 { $high } 之间，当前为 { $got }
image-error-depth-empty = 图片所有部分都是背景：请调低背景判定值
image-error-inflate-empty = 图片在此阈值下没有形状：请调整阈值，或将其反转
image-error-inflate-reach = 膨胀范围必须大于 0，当前为 { $got }
# $reason is the picture decoder's own words, or one of the two texts below.
image-error-decode = 图片无法读取：{ $reason }
image-error-no-pixels = 图片没有任何像素
image-error-decoder-failed = 解码器失败
# $zero is the length 0 with its unit.
image-error-width = 宽度必须大于 { $zero }
image-error-too-many-loops = 图片描摹出 { $loops } 个闭环，超过上限 { $most }：请加大模糊值、调高最小碎块值，或调整阈值

## Its settings

image-error-threshold = 阈值必须是 1 到 254，或选择自动
image-error-blur = 模糊值必须是 0 到 10 px
image-error-smallest-piece = 最小碎块必须是 0 到 100 mm²
# $min is a length without its unit, $max one with it: "0.01 to 1 mm".
image-error-smoothing = 平滑值必须在 { $min } 到 { $max } 之间
