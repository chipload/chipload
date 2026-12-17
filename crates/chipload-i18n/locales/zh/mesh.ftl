# Messages of the STL reader (crates/chipload-mesh): why a 3D model can't be read.

# $bytes is the file's size in bytes.
mesh-error-too-large = 模型大小为 { $bytes } 字节；最多支持 300 MB
mesh-error-too-many-triangles = 模型有 { $count } 个三角面；最多支持 500 万个：请先简化模型
# $expected is the size a binary STL with its triangle count would have, $found the file's size, both in bytes.
mesh-error-not-stl = 不是 STL 文件：按此三角面数，二进制 STL 应为 { $expected } 字节，而文件是 { $found } 字节，且无法按文本读取
mesh-error-not-a-number = 模型中存在不是数字的坐标
# $line is a line number in the text STL file.
mesh-error-text = 文本 STL 在第 { $line } 行处中断
mesh-error-empty = 模型没有任何有面积的三角面
